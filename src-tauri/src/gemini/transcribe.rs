//! Gemini Transcribe Live 1: same-language subtitles over the same `BidiGenerateContent`
//! socket the translate client uses, with the same 16 kHz PCM frame and the same API key.
//!
//! Unlike Live Translate, the transcript *is* the audience caption, so it goes in the
//! accumulator's `text`, where Live Translate puts its translation, and reaches the export
//! through the ordinary caption path — the arrangement Mistral already uses.

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use tokio_tungstenite::tungstenite::handshake::client::Request;

use super::protocol::{
    ACTIVITY_END, ACTIVITY_START, AUDIO_FRAME, AUDIO_STREAM_END, ServerMessage,
    TranscribeSetupMessage,
};
use super::{AUDIO_PAUSED_AFTER, gemini_keepalive, gemini_request};
use crate::realtime::{
    CaptionUpdate, Keepalive, MessageOutcome, RealtimeProtocol, TurnAccumulator, parse_or_log,
};
use crate::types::Origin;
use crate::whisper::reconcile::unspaced;
use crate::whisper::vad::Vad;

pub const DEFAULT_TRANSCRIBE_MODEL: &str = "gemini-transcribe-live-1";

/// Safety net, not the normal path: the server finalizes a segment when the speaker pauses,
/// and this only fires if an interim hypothesis is left stranded with no final behind it.
/// Deliberately longer than Mistral's 900 ms so it never races the server's own
/// finalization and splits one utterance across two transcript lines.
const FINALIZE_AFTER: Duration = Duration::from_secs(3);

/// Gemini Transcribe's input sample rate, in Hz.
const SAMPLE_RATE_HZ: u64 = 16_000;
/// Rolling context fed to Silero (1.25 s = 40 frames of 512 samples) so its LSTM hidden state
/// is warm despite `whisper.cpp` resetting it on every call.
const VAD_WINDOW_SAMPLES: usize = 20_000;
/// Minimum context before running Silero (100 ms).
const VAD_MIN_WINDOW_SAMPLES: usize = 1_600;
/// Trailing 32 ms Silero frames checked for current speech (~96 ms, matching a 100 ms chunk).
const VAD_TAIL_FRAMES: usize = 3;
/// Silero's default speech probability threshold.
const VAD_THRESHOLD: f32 = 0.5;
/// Minimum speech accumulated before a client pause cut (`audioStreamEnd: true`): avoids
/// chopping brief interjections; server VAD still finalizes short isolated utterances.
const MIN_SPEECH_BEFORE_CUT: Duration = Duration::from_millis(1_500);
/// Continuous Silero silence that marks a real clause or sentence pause (verified live on
/// `gemini-transcribe-live-1` on 11 December 2026: 9/9 sentences finalized in 0.1–0.34 s with
/// zero words lost).
const PAUSE_TO_CUT: Duration = Duration::from_millis(400);
/// After this much continuous speech without a 400 ms pause, cut on the first 200 ms micro-pause
/// so the cut still lands in silence ahead of any server-side forced cut.
const LONG_SPEECH_BEFORE_SHORT_CUT: Duration = Duration::from_millis(7_000);
const SHORT_PAUSE_TO_CUT: Duration = Duration::from_millis(200);

/// Speech classifier backing Hybrid VAD: the bundled Silero model in production (`Arc<Vad>`),
/// or a deterministic stub in unit tests.
trait SpeechGate: Send {
    /// Whether the trailing audio of `window` (16 kHz mono f32) contains speech; `None` if the
    /// detector could not run.
    fn is_speech(&self, window: &[f32]) -> Option<bool>;
}

impl SpeechGate for Arc<Vad> {
    fn is_speech(&self, window: &[f32]) -> Option<bool> {
        let probs = self.probabilities(window)?;
        let tail = probs.len().saturating_sub(VAD_TAIL_FRAMES);
        Some(probs[tail..].iter().any(|&p| p >= VAD_THRESHOLD))
    }
}

/// Client-side half of Google's Hybrid VAD (`docs/gemini-live-api.md`, issue #281).
///
/// Server-side automatic VAD stays enabled to detect speech starts with prefix padding. This
/// detector watches the 16 kHz PCM stream with Silero and asks the client to send
/// `{"realtimeInput":{"audioStreamEnd":true}}` once a real pause follows speech, so segments
/// finalize at natural sentence boundaries rather than running into long multi-sentence blocks
/// or server-forced mid-word cuts.
struct HybridVad {
    gate: Box<dyn SpeechGate>,
    ring: Vec<f32>,
    speech: Duration,
    quiet: Duration,
}

impl HybridVad {
    fn new(gate: Box<dyn SpeechGate>) -> Self {
        Self {
            gate,
            ring: Vec::with_capacity(VAD_WINDOW_SAMPLES + 1_600),
            speech: Duration::ZERO,
            quiet: Duration::ZERO,
        }
    }

    /// Inspect one 16 kHz mono PCM16 LE chunk; returns `true` when `audioStreamEnd` should
    /// follow it.
    fn push(&mut self, pcm_le: &[u8]) -> bool {
        let (pairs, _) = pcm_le.as_chunks::<2>();
        if pairs.is_empty() {
            return false;
        }
        let chunk_dur = Duration::from_micros(pairs.len() as u64 * 1_000_000 / SAMPLE_RATE_HZ);
        self.ring.extend(
            pairs
                .iter()
                .map(|&pair| f32::from(i16::from_le_bytes(pair)) / 32_768.0),
        );
        if self.ring.len() > VAD_WINDOW_SAMPLES {
            let excess = self.ring.len() - VAD_WINDOW_SAMPLES;
            self.ring.drain(..excess);
        }
        if self.ring.len() < VAD_MIN_WINDOW_SAMPLES {
            return false;
        }
        match self.gate.is_speech(&self.ring) {
            Some(true) => {
                self.speech += chunk_dur;
                self.quiet = Duration::ZERO;
            }
            Some(false) => {
                if !self.speech.is_zero() {
                    self.quiet += chunk_dur;
                }
            }
            None => return false,
        }
        let normal_pause = self.speech >= MIN_SPEECH_BEFORE_CUT && self.quiet >= PAUSE_TO_CUT;
        let long_pause =
            self.speech >= LONG_SPEECH_BEFORE_SHORT_CUT && self.quiet >= SHORT_PAUSE_TO_CUT;
        if normal_pause || long_pause {
            self.on_segment_closed();
            true
        } else {
            false
        }
    }

    /// Windows event-driven WASAPI loopback stops delivering chunks when remote audio stops.
    /// If any speech was sent since the last cut and no chunk arrived for `PAUSE_TO_CUT`, flush
    /// the buffered turn now.
    fn on_audio_idle(&mut self) -> bool {
        if !self.speech.is_zero() {
            self.on_segment_closed();
            true
        } else {
            false
        }
    }

    /// The server (or a client cut) just closed the current segment: zero speech/quiet counters
    /// while keeping the rolling context warm for the next utterance.
    fn on_segment_closed(&mut self) {
        self.speech = Duration::ZERO;
        self.quiet = Duration::ZERO;
    }

    /// Fresh connection (after Pause/Resume, handover, or reconnect): clear rolling audio too.
    fn reset(&mut self) {
        self.ring.clear();
        self.on_segment_closed();
    }
}

#[derive(Clone)]
pub struct GeminiTranscribeConfig {
    pub api_key: String,
    pub model: String,
    pub host: String,
    /// The chosen spoken language as `languageCodes` (see [`language_codes`]); empty for
    /// automatic detection.
    pub language_codes: &'static [&'static str],
    /// The session's names and terms, sent as `customVocabulary`.
    pub custom_vocabulary: Vec<String>,
    /// Bundled Silero VAD for Hybrid VAD pause cuts; `None` falls back to server-side VAD only.
    pub vad: Option<Arc<Vad>>,
    pub origin: Origin,
}

/// Transcribe Live's `languageCodes` for a spoken language from the app's list
/// (`src/lib/whisperLanguages.json`, which names languages the way Whisper does), or `None`
/// for a language Google's table does not list.
///
/// Google's table names locales (`fr-FR`, `cmn-Hans-CN`), not languages, so a language listed
/// under several regions gets all of them, and nothing outside the table is sent. Two codes
/// differ from Whisper's: Javanese is `jw` there and `jv-ID` here, and Tagalog is sent as
/// Filipino. Norwegian is Bokmål; Nynorsk has no row. Arabic has one row, Egyptian.
pub fn language_codes(spoken: &str) -> Option<&'static [&'static str]> {
    Some(match spoken {
        "af" => &["af-ZA"],
        "am" => &["am-ET"],
        "ar" => &["ar-EG"],
        "as" => &["as-IN"],
        "az" => &["az-AZ"],
        "be" => &["be-BY"],
        "bg" => &["bg-BG"],
        "bn" => &["bn-BD", "bn-IN"],
        "bs" => &["bs-BA"],
        "ca" => &["ca-ES"],
        "cs" => &["cs-CZ"],
        "da" => &["da-DK"],
        "de" => &["de-DE"],
        "el" => &["el-GR"],
        "en" => &["en-US", "en-GB", "en-IN"],
        "es" => &["es-419", "es-US"],
        "et" => &["et-EE"],
        "fa" => &["fa-IR"],
        "fi" => &["fi-FI"],
        "fr" => &["fr-FR"],
        "gl" => &["gl-ES"],
        "gu" => &["gu-IN"],
        "ha" => &["ha-NG"],
        "he" => &["he-IL"],
        "hi" => &["hi-IN"],
        "hr" => &["hr-HR"],
        "hu" => &["hu-HU"],
        "hy" => &["hy-AM"],
        "id" => &["id-ID"],
        "is" => &["is-IS"],
        "it" => &["it-IT"],
        "ja" => &["ja-JP"],
        "jw" => &["jv-ID"],
        "ka" => &["ka-GE"],
        "kk" => &["kk-KZ"],
        "km" => &["km-KH"],
        "kn" => &["kn-IN"],
        "ko" => &["ko-KR"],
        "ln" => &["ln-CD"],
        "lt" => &["lt-LT"],
        "lv" => &["lv-LV"],
        "mk" => &["mk-MK"],
        "ml" => &["ml-IN"],
        "mn" => &["mn-MN"],
        "mr" => &["mr-IN"],
        "ms" => &["ms-MY"],
        "mt" => &["mt-MT"],
        "my" => &["my-MM"],
        "ne" => &["ne-NP"],
        "nl" => &["nl-NL"],
        "no" => &["nb-NO"],
        "pa" => &["pa-IN", "pa-Guru-IN"],
        "pl" => &["pl-PL"],
        "pt" => &["pt-BR", "pt-PT"],
        "ro" => &["ro-RO"],
        "ru" => &["ru-RU"],
        "sd" => &["sd-Arab-IN"],
        "sk" => &["sk-SK"],
        "sl" => &["sl-SI"],
        "sr" => &["sr-RS"],
        "sv" => &["sv-SE"],
        "sw" => &["sw-KE"],
        "te" => &["te-IN"],
        "tg" => &["tg-TJ"],
        "th" => &["th-TH"],
        "tl" => &["fil-PH"],
        "tr" => &["tr-TR"],
        "uk" => &["uk-UA"],
        "uz" => &["uz-UZ"],
        "vi" => &["vi-VN"],
        "zh" => &["cmn-Hans-CN"],
        _ => return None,
    })
}

/// Refuse a spoken language Transcribe Live cannot be told about, rather than quietly fall
/// back to automatic detection the operator did not choose.
pub fn validate_spoken_language(spoken: Option<&str>) -> Result<()> {
    if let Some(code) = spoken {
        anyhow::ensure!(
            language_codes(code).is_some(),
            "Gemini Transcribe does not support spoken language {code}"
        );
    }
    Ok(())
}

impl GeminiTranscribeConfig {
    pub fn into_client(self) -> GeminiTranscribeClient {
        let hybrid_vad = self.vad.clone().map(|vad| HybridVad::new(Box::new(vad)));
        GeminiTranscribeClient {
            config: self,
            captioned: String::new(),
            ended: false,
            hybrid_vad,
        }
    }

    #[cfg(test)]
    fn into_client_with_gate(self, gate: Box<dyn SpeechGate>) -> GeminiTranscribeClient {
        GeminiTranscribeClient {
            config: self,
            captioned: String::new(),
            ended: false,
            hybrid_vad: Some(HybridVad::new(gate)),
        }
    }
}

/// The client: its configuration, and what it knows of the speech segment under way.
pub struct GeminiTranscribeClient {
    config: GeminiTranscribeConfig,
    /// What the segment under way has said in lines that are closed. A line closes without a final
    /// when the segment ends without one (`ACTIVITY_END`), and when the runner has seen nothing
    /// new for `FINALIZE_AFTER`. The server says all of a segment each time, so whatever it still
    /// says of this one is captioned from there on (`after_captioned`).
    captioned: String,
    /// Whether that segment has ended: an interim then belongs to the next, and a final is this
    /// one's whatever it says.
    ended: bool,
    /// Client-side Silero pause detector for Hybrid VAD (`audioStreamEnd: true` at real pauses).
    hybrid_vad: Option<HybridVad>,
}

impl GeminiTranscribeClient {
    /// Nothing of the segment under way is in a closed line: a new one, or a new connection.
    fn next_segment(&mut self) {
        self.captioned.clear();
        self.ended = false;
    }

    /// Take what is in closed lines off the text the server now has for the segment.
    fn leave_out_captioned(&mut self, said: &mut String) {
        match after_captioned(&self.captioned, said) {
            // Those lines are remembered as the server words them now, to compare with next time.
            Some(at) => {
                let rest = said.split_off(at);
                self.captioned = std::mem::replace(said, rest);
            }
            None if self.ended => said.clear(),
            // Another segment, though nothing said that it had begun.
            None => self.captioned.clear(),
        }
    }
}

impl RealtimeProtocol for GeminiTranscribeClient {
    const NAME: &'static str = "Gemini Transcribe";
    const AUDIO_FRAME: (&'static str, &'static str) = AUDIO_FRAME;

    fn origin(&self) -> Origin {
        self.config.origin
    }

    fn connect_request(&self) -> Result<Request> {
        gemini_request(Self::NAME, &self.config.host, &self.config.api_key)
    }

    fn setup_json(&self) -> Result<Option<String>> {
        Ok(Some(serde_json::to_string(
            &TranscribeSetupMessage::live_transcribe(
                &self.config.model,
                self.config.language_codes,
                &self.config.custom_vocabulary,
            ),
        )?))
    }

    fn after_audio(&mut self, pcm_le: &[u8]) -> Option<String> {
        self.hybrid_vad
            .as_mut()
            .and_then(|vad| vad.push(pcm_le).then(|| AUDIO_STREAM_END.to_string()))
    }

    fn keepalive(&self) -> Option<Keepalive> {
        Some(gemini_keepalive())
    }

    /// When Windows event-driven WASAPI loopback stops delivering chunks after remote speech,
    /// `after_audio` sees no quiet chunks. Flush once `PAUSE_TO_CUT` passes with speech open, or,
    /// without Silero to say whether any is, after the pause Google's guide names.
    fn audio_idle_after(&self) -> Option<Duration> {
        Some(if self.hybrid_vad.is_some() {
            PAUSE_TO_CUT
        } else {
            AUDIO_PAUSED_AFTER
        })
    }

    fn on_audio_idle(&mut self) -> Result<Vec<String>> {
        let speech_open = self
            .hybrid_vad
            .as_mut()
            .is_none_or(HybridVad::on_audio_idle);
        Ok(if speech_open {
            vec![AUDIO_STREAM_END.to_string()]
        } else {
            Vec::new()
        })
    }

    fn wait_for_setup_complete(&self) -> bool {
        true
    }

    fn closing_json(&mut self) -> Result<Vec<String>> {
        if let Some(vad) = &mut self.hybrid_vad {
            vad.reset();
        }
        Ok(vec![AUDIO_STREAM_END.to_string()])
    }

    /// The authoritative final that follows `audioStreamEnd` is the flush it asked for. Waiting
    /// on past it held every Pause and Stop for the runner's whole safety timeout.
    fn drain_complete(&self, outcome: &MessageOutcome) -> bool {
        outcome.caption == CaptionUpdate::Final
    }

    fn handle_message(&mut self, text: &str, acc: &mut TurnAccumulator) -> MessageOutcome {
        let Some(msg) = parse_or_log::<ServerMessage>(Self::NAME, text) else {
            return MessageOutcome::default();
        };

        if msg.setup_complete.is_some() {
            self.next_segment();
            if let Some(vad) = &mut self.hybrid_vad {
                vad.reset();
            }
        }
        if let Some(outcome) = msg.control(self, "Gemini Transcribe error") {
            return outcome;
        }

        // A segment the server ends without a final would otherwise keep its interim text
        // pending until the next segment's first interim replaced it, and lose it: on
        // 23 November 2026 a segment of the English rehearsal recording ended that way. Its
        // last interim text becomes its caption instead.
        if let Some(activity) = &msg.voice_activity {
            match activity.kind.as_str() {
                ACTIVITY_START => self.next_segment(),
                ACTIVITY_END => {
                    if let Some(vad) = &mut self.hybrid_vad {
                        vad.on_segment_closed();
                    }
                    self.ended = true;
                    if !acc.is_empty() {
                        self.before_finalize(acc);
                        return MessageOutcome::activity(CaptionUpdate::Final);
                    }
                }
                _ => {}
            }
        }

        let Some(mut content) = msg.server_content else {
            return MessageOutcome::default();
        };
        if content.interim_input_transcription.is_some() && self.ended {
            self.next_segment();
        }
        let is_final = content.input_transcription.is_some();
        let said = content
            .input_transcription
            .as_mut()
            .or(content.interim_input_transcription.as_mut());
        let nothing_new = match said {
            Some(said) if !self.captioned.is_empty() => {
                self.leave_out_captioned(&mut said.text);
                said.text.is_empty() && acc.is_empty()
            }
            _ => false,
        };
        if is_final {
            if let Some(vad) = self.hybrid_vad.as_mut().filter(|_| !self.ended) {
                vad.on_segment_closed();
            }
            self.next_segment();
        }
        if nothing_new {
            return MessageOutcome::default();
        }

        // Empty finalized captions retract speculative text in both windows and the pending
        // transcript. Never archive an interim the server finalized as nothing.
        match apply_transcription(&content, acc) {
            Some(true) => MessageOutcome::activity(CaptionUpdate::Final),
            Some(false) => MessageOutcome::activity(CaptionUpdate::Interim),
            None => MessageOutcome::default(),
        }
    }

    fn finalize_after(&self) -> Option<Duration> {
        Some(FINALIZE_AFTER)
    }

    /// The line closes before the server is done with its segment: see `captioned`.
    fn before_finalize(&mut self, acc: &mut TurnAccumulator) {
        self.captioned.push_str(&acc.text);
    }
}

/// Normalize a BCP 47 locale returned by Gemini Transcribe (`"fr-FR"`, `"cmn-Hans-CN"`,
/// `"ar-EG"`, `"nb-NO"`) to the primary language subtag used by the interface (`"fr"`, `"zh"`,
/// `"ar"`, `"no"`).
pub(crate) fn normalize_detected_language(raw: &str) -> Option<String> {
    let primary = raw.trim().split(['-', '_']).next()?.to_ascii_lowercase();
    if primary.is_empty() || !primary.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    Some(match primary.as_str() {
        "cmn" | "yue" => "zh".to_string(),
        "nb" => "no".to_string(),
        "fil" => "tl".to_string(),
        _ => primary,
    })
}

/// Final text wins even when a frame also carries an interim hypothesis. Both are the segment
/// under way, so each replaces the caption text rather than extending it; but a final that
/// leaves out the opening words its last interim had keeps them (`keep_dropped_opening`).
fn apply_transcription(
    content: &super::protocol::ServerContent,
    acc: &mut TurnAccumulator,
) -> Option<bool> {
    if let Some(final_text) = &content.input_transcription {
        acc.text = space_sentences(&keep_dropped_opening(&acc.text, &final_text.text));
        if let Some(code) = final_text
            .language_code
            .as_deref()
            .and_then(normalize_detected_language)
        {
            acc.detected_language = Some(code);
        }
        return Some(true);
    }
    if content.generation_complete.unwrap_or(false) || content.turn_complete.unwrap_or(false) {
        if acc.is_empty() {
            return None;
        }
        acc.text.clear();
        acc.source.clear();
        return Some(true);
    }
    if let Some(interim) = &content.interim_input_transcription {
        acc.text = space_sentences(&interim.text);
        if let Some(code) = interim
            .language_code
            .as_deref()
            .and_then(normalize_detected_language)
        {
            acc.detected_language = Some(code);
        }
        return Some(false);
    }
    None
}

/// Where a segment's `text` goes on after `captioned`, the part of it that is in closed lines, as a
/// byte offset. Compared without case, spacing or punctuation. The last words of an interim are the
/// ones that change, so it goes on from the start of the word in which the two part. `None` when
/// less than half of `captioned` is there: another segment's text, or this one's worded anew.
fn after_captioned(captioned: &str, text: &str) -> Option<usize> {
    fn letters(text: &str) -> impl Iterator<Item = char> {
        text.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
    }
    let mut said = letters(captioned);
    let (mut shared, mut word, mut in_word) = (0, 0, false);
    let mut rest = text.len();
    for (at, c) in text.char_indices() {
        if c.is_whitespace() {
            in_word = false;
            continue;
        }
        if !in_word || unspaced(c) {
            (word, in_word) = (at, true);
        }
        if !c.is_alphanumeric() {
            continue;
        }
        if !c.to_lowercase().all(|c| said.next() == Some(c)) {
            rest = word;
            break;
        }
        shared += 1;
    }
    (2 * shared >= letters(captioned).count()).then_some(rest)
}

/// Fewer words than this in a final, and it is taken as it is: a short final that matches the
/// end of its interim is as likely a correction as a cut.
const MIN_FINAL_WORDS_TO_EXTEND: usize = 3;

/// The final for a segment, with the opening words of its last interim put back when the final
/// is exactly that interim's end. On 24 November 2026, in continuous speech, a segment's
/// interim read "sentence becomes clear. Use this recording to check the overlay before the
/// room fills up." and its final only "Use this recording to check the overlay before the room
/// fills up.": the first three words, already on screen, were heard and then dropped.
/// Words compare without case or punctuation; anything else and the final wins as it is.
fn keep_dropped_opening(interim: &str, final_text: &str) -> String {
    fn bare(word: &str) -> String {
        word.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    }
    let shown: Vec<&str> = interim.split_whitespace().collect();
    let finished: Vec<&str> = final_text.split_whitespace().collect();
    let cut = shown.len().saturating_sub(finished.len());
    if finished.len() < MIN_FINAL_WORDS_TO_EXTEND
        || cut == 0
        || !shown[cut..]
            .iter()
            .zip(&finished)
            .all(|(a, b)| bare(a) == bare(b))
    {
        return final_text.to_string();
    }
    format!("{} {}", shown[..cut].join(" "), final_text.trim())
}

/// A space after a sentence's end that Transcribe Live ran into the next sentence
/// ("as it is spoken.Captions appear", 24 November 2026). Only after a word of two or more
/// lower-case letters and before a capital, so "U.S.Army", "e.g.X" and "3.5" stay as they are.
fn space_sentences(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 4);
    let mut lower_run = 0usize;
    for (i, &c) in chars.iter().enumerate() {
        out.push(c);
        if matches!(c, '.' | '!' | '?')
            && lower_run >= 2
            && chars.get(i + 1).is_some_and(|next| next.is_uppercase())
        {
            out.push(' ');
        }
        lower_run = if c.is_lowercase() { lower_run + 1 } else { 0 };
    }
    out
}

#[cfg(test)]
mod client_tests {
    use super::*;
    use crate::realtime::{MessageControl, Signal};
    fn content(raw: &str) -> super::super::protocol::ServerContent {
        serde_json::from_str::<ServerMessage>(raw)
            .unwrap()
            .server_content
            .unwrap()
    }
    #[test]
    fn a_final_replaces_the_interim_even_in_the_same_frame() {
        let mut acc = TurnAccumulator::new(
            crate::timing::SessionClock::start(),
            0,
            crate::realtime::TurnCounter::default(),
        );
        let frame = content(
            r#"{"serverContent":{"interimInputTranscription":{"text":"Um, I, I mean hello"},"inputTranscription":{"text":"Hello."}}}"#,
        );
        assert_eq!(apply_transcription(&frame, &mut acc), Some(true));
        assert_eq!(acc.text, "Hello.");
    }
    #[test]
    fn an_empty_final_and_a_bare_close_retract_the_interim() {
        for raw in [
            r#"{"serverContent":{"inputTranscription":{"text":""}}}"#,
            r#"{"serverContent":{"generationComplete":true}}"#,
        ] {
            let mut acc = TurnAccumulator::new(
                crate::timing::SessionClock::start(),
                0,
                crate::realtime::TurnCounter::default(),
            );
            acc.text = "Um, uh".into();
            assert_eq!(apply_transcription(&content(raw), &mut acc), Some(true));
            assert!(acc.is_empty());
        }
    }

    #[test]
    fn interims_revise_the_segment_and_a_final_closes_it() {
        use crate::realtime::test_support::{Emitted, Harness};
        let mut h = Harness::new(
            GeminiTranscribeConfig {
                api_key: String::new(),
                model: DEFAULT_TRANSCRIBE_MODEL.to_string(),
                host: crate::gemini::DEFAULT_HOST.to_string(),
                language_codes: &[],
                custom_vocabulary: Vec::new(),
                vad: None,
                origin: Origin::Microphone,
            }
            .into_client(),
        );
        assert_eq!(
            h.send(r#"{"setupComplete":{}}"#).signal,
            Signal::SetupComplete
        );
        h.send(r#"{"serverContent":{"interimInputTranscription":{"text":"Hel"}}}"#);
        h.send(r#"{"serverContent":{"interimInputTranscription":{"text":"Hello there"}}}"#);
        let last = h.send(r#"{"serverContent":{"inputTranscription":{"text":"Hello there."}}}"#);
        assert_eq!(last.signal, Signal::TranscriptActivity);
        // A segment close with nothing pending is not a caption.
        h.send(r#"{"serverContent":{"generationComplete":true}}"#);
        assert_eq!(
            h.captions,
            [
                Emitted::interim(0, "Hel", ""),
                Emitted::interim(0, "Hello there", ""),
                Emitted::final_(0, "Hello there.", ""),
            ]
        );
        assert!(matches!(
            h.send(r#"{"goAway":{}}"#).control,
            MessageControl::Handover { .. }
        ));
    }

    /// The same endpoint and key as Live Translate; only the setup message tells them apart.
    #[test]
    fn the_handshake_matches_live_translate() {
        use crate::realtime::test_support::handshake;
        let mut config = GeminiTranscribeConfig {
            api_key: "gemini-test".to_string(),
            model: DEFAULT_TRANSCRIBE_MODEL.to_string(),
            host: crate::gemini::DEFAULT_HOST.to_string(),
            language_codes: &[],
            custom_vocabulary: Vec::new(),
            vad: None,
            origin: Origin::Microphone,
        };
        let translate = crate::gemini::GeminiConfig {
            api_key: config.api_key.clone(),
            model: crate::gemini::DEFAULT_TRANSLATE_MODEL.to_string(),
            host: config.host.clone(),
            target_language_code: "fr".to_string(),
            glossary: Vec::new(),
            origin: Origin::Microphone,
        };
        assert_eq!(
            handshake(config.clone().into_client().connect_request().unwrap()),
            handshake(translate.into_client().connect_request().unwrap())
        );

        // The operator reads this as the reconnecting status's detail.
        config.host = "not a host".to_string();
        let error = config.into_client().connect_request().unwrap_err();
        assert_eq!(
            error.to_string(),
            "failed to build Gemini Transcribe request"
        );
    }

    /// What `live_probe::the_french_recording_under_a_right_and_a_wrong_hint` found on
    /// 23 November 2026: the server took this setup, and under an English hint still wrote the
    /// French recording in French, word for word as under the French one. The text is as
    /// recorded; the frame around it is the shape `live_probe` captured.
    const FRENCH_UNDER_AN_ENGLISH_HINT: &str = "Ceci est un enregistrement de répétition pour le système de sous-titre en direct. Une oratrice s'adresse à un public et chaque phrase est transcrite puis affichée à l'écran. Les sous-titres apparaissent juste après les mots, puis sont corrigés lorsque la phrase devient claire. Utilisez cet enregistrement pour régler l'affichage avant l'arrivée du public.";

    #[test]
    fn a_spoken_language_hint_is_sent_as_the_server_accepted_it() {
        use crate::realtime::test_support::{Emitted, Harness};
        let config = |spoken| GeminiTranscribeConfig {
            api_key: String::new(),
            model: DEFAULT_TRANSCRIBE_MODEL.to_string(),
            host: crate::gemini::DEFAULT_HOST.to_string(),
            language_codes: language_codes(spoken).unwrap(),
            custom_vocabulary: Vec::new(),
            vad: None,
            origin: Origin::Microphone,
        };
        assert_eq!(
            config("fr").into_client().setup_json().unwrap().unwrap(),
            r#"{"setup":{"model":"models/gemini-transcribe-live-1","generationConfig":{"responseModalities":["TEXT"]},"inputAudioTranscription":{"languageCodes":["fr-FR"],"mode":"VERBATIM"}}}"#
        );
        let mut h = Harness::new(config("en").into_client());
        assert!(
            config("en")
                .into_client()
                .setup_json()
                .unwrap()
                .unwrap()
                .contains(r#""languageCodes":["en-US","en-GB","en-IN"]"#)
        );
        assert_eq!(
            h.send(r#"{"setupComplete":{}}"#).signal,
            Signal::SetupComplete
        );
        let frame = serde_json::json!({
            "serverContent": { "inputTranscription": { "text": FRENCH_UNDER_AN_ENGLISH_HINT } }
        });
        h.send(&frame.to_string());
        assert_eq!(
            h.captions,
            [Emitted::final_(0, FRENCH_UNDER_AN_ENGLISH_HINT, "")]
        );
    }

    /// The "Supported languages" table of Google's Live transcription guide, checked 11 December
    /// 2026: 83 distinct BCP-47 codes (the earlier duplicate `en-IN` row was removed).
    const GOOGLE_TABLE: [&str; 83] = [
        "af-ZA",
        "am-ET",
        "ar-EG",
        "hy-AM",
        "as-IN",
        "az-AZ",
        "be-BY",
        "bn-BD",
        "bn-IN",
        "bs-BA",
        "bg-BG",
        "rup-BG",
        "my-MM",
        "yue-Hant-HK",
        "ca-ES",
        "ceb",
        "km-KH",
        "hr-HR",
        "cs-CZ",
        "da-DK",
        "nl-NL",
        "en-GB",
        "en-IN",
        "en-US",
        "et-EE",
        "fa-IR",
        "fil-PH",
        "fi-FI",
        "fr-FR",
        "gl-ES",
        "ka-GE",
        "de-DE",
        "el-GR",
        "gu-IN",
        "ha-NG",
        "he-IL",
        "hi-IN",
        "hu-HU",
        "is-IS",
        "id-ID",
        "it-IT",
        "ja-JP",
        "jv-ID",
        "kea-CV",
        "kn-IN",
        "kk-KZ",
        "ko-KR",
        "ky-KG",
        "lv-LV",
        "ln-CD",
        "lt-LT",
        "mk-MK",
        "ms-MY",
        "ml-IN",
        "mt-MT",
        "cmn-Hans-CN",
        "mr-IN",
        "mn-MN",
        "ne-NP",
        "nb-NO",
        "or-IN",
        "pl-PL",
        "pt-BR",
        "pt-PT",
        "pa-IN",
        "pa-Guru-IN",
        "ro-RO",
        "ru-RU",
        "sr-RS",
        "sd-Arab-IN",
        "sk-SK",
        "sl-SI",
        "es-419",
        "es-US",
        "sw-KE",
        "sv-SE",
        "tg-TJ",
        "te-IN",
        "th-TH",
        "tr-TR",
        "uk-UA",
        "uz-UZ",
        "vi-VN",
    ];

    /// Only codes from Google's table are sent, each table row reachable from the app's
    /// spoken-language list is offered, and every language the mapping knows is one the list
    /// holds.
    #[test]
    fn spoken_languages_map_onto_googles_table() {
        let catalogue: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../../src/lib/whisperLanguages.json")).unwrap();
        let spoken: Vec<&str> = catalogue
            .iter()
            .filter_map(|l| l["code"].as_str())
            .collect();
        let mut sent = std::collections::BTreeSet::new();
        for code in &spoken {
            for &gemini in language_codes(code).unwrap_or_default() {
                assert!(GOOGLE_TABLE.contains(&gemini), "{code} -> {gemini}");
                sent.insert(gemini);
            }
        }
        let mut mapped: Vec<&str> = spoken
            .iter()
            .copied()
            .filter(|c| language_codes(c).is_some())
            .collect();
        assert_eq!(mapped.len(), 71);
        // The interface offers exactly these (`src/lib/geminiTranscribeLanguages.json`).
        let mut offered: Vec<String> = serde_json::from_str(include_str!(
            "../../../src/lib/geminiTranscribeLanguages.json"
        ))
        .unwrap();
        mapped.sort_unstable();
        offered.sort_unstable();
        assert_eq!(offered, mapped);
        // The table's rows Whisper's list has no language for.
        let unreachable: Vec<_> = GOOGLE_TABLE
            .iter()
            .filter(|code| !sent.contains(*code))
            .collect();
        assert_eq!(
            unreachable,
            [
                &"rup-BG",
                &"yue-Hant-HK",
                &"ceb",
                &"kea-CV",
                &"ky-KG",
                &"or-IN"
            ]
        );
        assert!(language_codes("yo").is_none() && language_codes("nn").is_none());
        assert!(validate_spoken_language(Some("yo")).is_err());
        assert!(
            validate_spoken_language(Some("fr")).is_ok() && validate_spoken_language(None).is_ok()
        );
    }

    #[test]
    fn detected_language_codes_normalize_and_stay_with_their_turn() {
        assert_eq!(normalize_detected_language("fr-FR").as_deref(), Some("fr"));
        assert_eq!(
            normalize_detected_language("cmn-Hans-CN").as_deref(),
            Some("zh")
        );
        assert_eq!(normalize_detected_language("ar-EG").as_deref(), Some("ar"));
        assert_eq!(normalize_detected_language("nb-NO").as_deref(), Some("no"));
        assert_eq!(normalize_detected_language("fil-PH").as_deref(), Some("tl"));
        assert_eq!(normalize_detected_language(""), None);

        let mut proto = client();
        let mut acc = TurnAccumulator::new(
            crate::timing::SessionClock::start(),
            0,
            crate::realtime::TurnCounter::default(),
        );
        let outcome = proto.handle_message(
            r#"{"serverContent":{"inputTranscription":{"text":"مرحبا","languageCode":"ar-EG"}}}"#,
            &mut acc,
        );
        assert_eq!(outcome.caption, CaptionUpdate::Final);
        assert_eq!(acc.detected_language.as_deref(), Some("ar"));
        acc.next_turn();
        assert_eq!(acc.detected_language, None);
    }

    fn client() -> GeminiTranscribeClient {
        GeminiTranscribeConfig {
            api_key: String::new(),
            model: DEFAULT_TRANSCRIBE_MODEL.to_string(),
            host: crate::gemini::DEFAULT_HOST.to_string(),
            language_codes: &[],
            custom_vocabulary: Vec::new(),
            vad: None,
            origin: Origin::Microphone,
        }
        .into_client()
    }

    fn final_frame(text: &str) -> String {
        serde_json::json!({ "serverContent": { "inputTranscription": { "text": text } } })
            .to_string()
    }

    fn interim_frame(text: &str) -> String {
        serde_json::json!({ "serverContent": { "interimInputTranscription": { "text": text } } })
            .to_string()
    }

    const START: &str = r#"{"serverContent":{},"voiceActivity":{"type":"ACTIVITY_START"}}"#;
    const END: &str = r#"{"serverContent":{},"voiceActivity":{"type":"ACTIVITY_END"}}"#;
    const CLOSE: &str = r#"{"serverContent":{"generationComplete":true}}"#;

    // The segments of `live_probe::verbatim_finals_across_three_passages` on 23 November 2026,
    // as the server sent them: the French recording, the English one in three segments, and
    // the French one again. The second English segment ended with no final; its last interim
    // text is `STRANDED`.
    const FRENCH_FIRST: &str = "Ceci est un enregistrement de répétition pour le système de sous-titres en direct. Une oratrice s'adresse à un public et chaque phrase est transcrite puis affichée à l'écran. Les sous-titres apparaissent juste après les mots puis sont corrigés lorsque la phrase devient claire. Utilisez cet enregistrement pour régler l'affichage avant l'arrivée du public.";
    const ENGLISH_OPENING: &str = "This is a rehearsal recording for the live caption system.";
    const STRANDED: &str = "speaker is presenting to an audience and every sentence is transcribed and shown on screen as it is spoken. Captions appear a";
    const ENGLISH_END: &str = "and are corrected once the sentence becomes clear. Use this recording to check the overlay before the room fills up.";
    const FRENCH_AGAIN: &str = "Ceci est un enregistrement de répétition pour le système de sous-titres en direct. Une oratrice s'adresse à un public et chaque phrase est transcrite puis affichée à l'écran. Les sous-titres apparaissent juste après les mots, puis sont corrigés lorsque la phrase devient claire. Utilisez cet enregistrement pour régler l'affichage avant l'arrivée du public.";

    /// The recorded VERBATIM session, frame order as recorded; only the last interim before
    /// each final was kept, and the interim before a final is that final's text. Each final
    /// is its own segment, so the repeated French passage is captioned whole although it opens
    /// with the same words as the first one; and the stranded segment keeps its interim text
    /// as its caption instead of losing it to the next segment's.
    #[test]
    fn verbatim_segments_are_captioned_one_by_one_and_none_is_lost() {
        use crate::realtime::test_support::{Emitted, Harness};
        let mut h = Harness::new(client());
        h.send(r#"{"setupComplete":{}}"#);
        for (interim, final_text) in [
            (FRENCH_FIRST, Some(FRENCH_FIRST)),
            (ENGLISH_OPENING, Some(ENGLISH_OPENING)),
            (STRANDED, None),
            (ENGLISH_END, Some(ENGLISH_END)),
            (FRENCH_AGAIN, Some(FRENCH_AGAIN)),
        ] {
            h.send(START);
            h.send(&interim_frame(interim));
            if let Some(text) = final_text {
                h.send(&final_frame(text));
                h.send(CLOSE);
            }
            h.send(END);
        }
        assert_eq!(
            h.captions,
            [
                Emitted::interim(0, FRENCH_FIRST, ""),
                Emitted::final_(0, FRENCH_FIRST, ""),
                Emitted::interim(1, ENGLISH_OPENING, ""),
                Emitted::final_(1, ENGLISH_OPENING, ""),
                Emitted::interim(2, STRANDED, ""),
                // No final came: the segment's end makes its interim text the caption.
                Emitted::final_(2, STRANDED, ""),
                Emitted::interim(3, ENGLISH_END, ""),
                Emitted::final_(3, ENGLISH_END, ""),
                Emitted::interim(4, FRENCH_AGAIN, ""),
                Emitted::final_(4, FRENCH_AGAIN, ""),
            ]
        );
    }

    /// Finals are segments, not a growing text: a segment that opens with the previous one's
    /// first word keeps it.
    #[test]
    fn a_segment_sharing_its_first_word_with_the_last_keeps_it() {
        use crate::realtime::test_support::{Emitted, Harness};
        let mut h = Harness::new(client());
        for text in ["The budget.", "The plan."] {
            h.send(START);
            h.send(&final_frame(text));
            h.send(CLOSE);
            h.send(END);
        }
        assert_eq!(
            h.captions,
            [
                Emitted::final_(0, "The budget.", ""),
                Emitted::final_(1, "The plan.", "")
            ]
        );
    }

    /// A final that arrives after its segment was closed on `ACTIVITY_END` is not shown again;
    /// the next segment's final, after the next `ACTIVITY_START` or interim, is.
    #[test]
    fn a_late_final_for_a_stranded_segment_is_not_captioned_twice() {
        use crate::realtime::test_support::{Emitted, Harness};
        let mut h = Harness::new(client());
        h.send(START);
        h.send(&interim_frame(STRANDED));
        h.send(END);
        let late = h.send(&final_frame("A speaker is presenting to an audience."));
        assert_eq!(late.caption, CaptionUpdate::None);
        h.send(CLOSE);
        h.send(START);
        h.send(&final_frame(ENGLISH_END));
        // Without an ACTIVITY_START, the next segment's interim opens it as well.
        h.send(END);
        h.send(&interim_frame("Ceci est"));
        h.send(&final_frame("Ceci est un enregistrement."));
        assert_eq!(
            h.captions,
            [
                Emitted::interim(0, STRANDED, ""),
                Emitted::final_(0, STRANDED, ""),
                Emitted::final_(1, ENGLISH_END, ""),
                Emitted::interim(2, "Ceci est", ""),
                Emitted::final_(2, "Ceci est un enregistrement.", ""),
            ]
        );
        // A segment's end with nothing pending is not a caption.
        assert_eq!(h.send(END).caption, CaptionUpdate::None);
    }

    /// The runner closes a line when nothing has come for three seconds, and the server may still
    /// have more to say of that segment. It says all of it each time, so what the line had must not
    /// come again with the rest.
    #[test]
    fn a_segment_closed_in_the_middle_is_not_captioned_twice() {
        use crate::realtime::test_support::Harness;
        #[derive(Debug)]
        enum Step {
            Start,
            Interim(&'static str),
            /// Three seconds without a frame.
            Stall,
            End,
            Final(&'static str),
        }
        use Step::{End, Final, Interim, Stall, Start};
        let cases: [(&[Step], &[&str]); 6] = [
            // Only the final was late.
            (
                &[
                    Start,
                    Interim("We will meet on Friday"),
                    Stall,
                    Final("We will meet on Friday."),
                    End,
                ],
                &["We will meet on Friday"],
            ),
            // The speaker went on, and stopped as long again. The first line ends on a word that was
            // only half heard.
            (
                &[
                    Start,
                    Interim("We will meet on Fri"),
                    Stall,
                    Interim("We will meet on Friday, and then"),
                    Stall,
                    Interim("We will meet on Friday, and then decide who"),
                    Final("We will meet on Friday, and then decide who goes."),
                    End,
                ],
                &[
                    "We will meet on Fri",
                    "Friday, and then",
                    "decide who goes.",
                ],
            ),
            // No interim came for the last words, and the end of the segment came before its final.
            (
                &[Start, Interim("Yes"), Stall, End, Final("Yes, on Friday.")],
                &["Yes", "on Friday."],
            ),
            // No spaces between words.
            (
                &[
                    Interim("金曜日に会いま"),
                    Stall,
                    Final("金曜日に会います。そして決めます。"),
                ],
                &["金曜日に会いま", "す。そして決めます。"],
            ),
            // The next segment is another, though it begins with the same words, and so is one that
            // does not, when nothing says that it has begun.
            (
                &[
                    Start,
                    Interim("Yes"),
                    Stall,
                    End,
                    Start,
                    Interim("Yes, on"),
                    Final("Yes, on Friday."),
                ],
                &["Yes", "Yes, on Friday."],
            ),
            (
                &[
                    Start,
                    Interim("The budget"),
                    Stall,
                    Interim("The plan is"),
                    Final("The plan is this."),
                ],
                &["The budget", "The plan is this."],
            ),
        ];
        for (steps, expected) in cases {
            let mut h = Harness::new(client());
            for step in steps {
                match step {
                    Start => h.send(START),
                    Interim(text) => h.send(&interim_frame(text)),
                    End => h.send(END),
                    Final(text) => h.send(&final_frame(text)),
                    Stall => {
                        h.finalize_idle();
                        continue;
                    }
                };
            }
            let finals = h.captions.iter().filter(|caption| caption.final_);
            let lines: Vec<_> = finals.map(|caption| caption.text.as_str()).collect();
            assert_eq!(lines, expected, "{steps:?}");
        }
    }

    /// The last segment of `live_probe::every_frame_of_continuous_speech` on 24 November 2026:
    /// its final left out the three words its interim opened with, and they stay.
    #[test]
    fn a_final_that_drops_its_interims_opening_words_keeps_them() {
        use crate::realtime::test_support::{Emitted, Harness};
        const INTERIM: &str = "sentence becomes clear. Use this recording to check the overlay before the room fills up.";
        const FINAL: &str = "Use this recording to check the overlay before the room fills up.";
        let mut h = Harness::new(client());
        h.send(START);
        h.send(&interim_frame(INTERIM));
        h.send(&final_frame(FINAL));
        h.send(CLOSE);
        h.send(END);
        assert_eq!(
            h.captions,
            [
                Emitted::interim(0, INTERIM, ""),
                Emitted::final_(0, INTERIM, ""),
            ]
        );
    }

    #[test]
    fn a_final_that_is_not_its_interims_end_wins_as_it_is() {
        // Longer than the interim: the usual case.
        assert_eq!(
            keep_dropped_opening("and every sentence", "and every sentence is"),
            "and every sentence is"
        );
        // Words the interim did not end with.
        assert_eq!(
            keep_dropped_opening("Captions appear a moment after", "Captions appear later."),
            "Captions appear later."
        );
        // Punctuation and case aside, the same words.
        assert_eq!(
            keep_dropped_opening(
                "so captions appear a moment after the words.",
                "Captions appear, a moment after the words."
            ),
            "so Captions appear, a moment after the words."
        );
        // Too short to tell a cut from a correction.
        assert_eq!(
            keep_dropped_opening("I I think so", "think so."),
            "think so."
        );
        // An empty final still retracts.
        assert_eq!(keep_dropped_opening("Um, uh", ""), "");
    }

    #[test]
    fn a_sentence_run_into_the_next_gets_its_space() {
        assert_eq!(
            space_sentences("as it is spoken.Captions appear"),
            "as it is spoken. Captions appear"
        );
        assert_eq!(
            space_sentences("Really?Yes.Fine!Go"),
            "Really? Yes. Fine! Go"
        );
        assert_eq!(
            space_sentences("Fin de phrase.\u{c9}tape"),
            "Fin de phrase. \u{c9}tape"
        );
        for unchanged in [
            "The U.S.Army",
            "e.g.Gemini",
            "gemini-3.5 Transcribe",
            "spoken. Captions",
            "fills up This is",
        ] {
            assert_eq!(space_sentences(unchanged), unchanged);
        }
        // Through the client: an interim and its final both get the space.
        let mut acc = TurnAccumulator::new(
            crate::timing::SessionClock::start(),
            0,
            crate::realtime::TurnCounter::default(),
        );
        let interim = content(
            r#"{"serverContent":{"interimInputTranscription":{"text":"as it is spoken.Captions appear"}}}"#,
        );
        assert_eq!(apply_transcription(&interim, &mut acc), Some(false));
        assert_eq!(acc.text, "as it is spoken. Captions appear");
        let last = content(
            r#"{"serverContent":{"inputTranscription":{"text":"as it is spoken.Captions appear."}}}"#,
        );
        assert_eq!(apply_transcription(&last, &mut acc), Some(true));
        assert_eq!(acc.text, "as it is spoken. Captions appear.");
    }

    #[test]
    fn the_close_drain_ends_on_the_final_after_the_stream_end() {
        use crate::realtime::test_support::Harness;
        let mut h = Harness::new(
            GeminiTranscribeConfig {
                api_key: String::new(),
                model: DEFAULT_TRANSCRIBE_MODEL.to_string(),
                host: crate::gemini::DEFAULT_HOST.to_string(),
                language_codes: &[],
                custom_vocabulary: Vec::new(),
                vad: None,
                origin: Origin::Microphone,
            }
            .into_client(),
        );
        let interim =
            h.send(r#"{"serverContent":{"interimInputTranscription":{"text":"And fin"}}}"#);
        assert!(!h.proto.drain_complete(&interim));
        let last = h.send(r#"{"serverContent":{"inputTranscription":{"text":"And finally."}}}"#);
        assert!(h.proto.drain_complete(&last));
    }

    /// Deterministic fake gate for Hybrid VAD tests: looks at the trailing 100 ms RMS of the
    /// rolling window, so tests pass loud chunks for speech and zero chunks for pauses without
    /// loading Silero.
    struct EnergyGate;

    impl SpeechGate for EnergyGate {
        fn is_speech(&self, window: &[f32]) -> Option<bool> {
            let tail = &window[window.len().saturating_sub(1_600)..];
            Some(tail.iter().any(|&s| s.abs() > 0.05))
        }
    }

    fn pcm_chunk(sample: i16) -> Vec<u8> {
        let mut out = Vec::with_capacity(3_200);
        let bytes = sample.to_le_bytes();
        for _ in 0..1_600 {
            out.extend_from_slice(&bytes);
        }
        out
    }

    fn hybrid_client() -> GeminiTranscribeClient {
        GeminiTranscribeConfig {
            api_key: String::new(),
            model: DEFAULT_TRANSCRIBE_MODEL.to_string(),
            host: crate::gemini::DEFAULT_HOST.to_string(),
            language_codes: &[],
            custom_vocabulary: Vec::new(),
            vad: None,
            origin: Origin::Microphone,
        }
        .into_client_with_gate(Box::new(EnergyGate))
    }

    #[test]
    fn hybrid_vad_cuts_at_a_real_pause_and_ignores_quiet_keepalives() {
        let mut c = hybrid_client();
        let speech = pcm_chunk(10_000);
        let silence = pcm_chunk(0);

        // Pure silence (or keepalive frames in a quiet room) never emits audioStreamEnd.
        for _ in 0..10 {
            assert_eq!(c.after_audio(&silence), None);
        }
        // Brief speech (< 1.5 s) followed by silence does not trigger a client cut.
        for _ in 0..10 {
            assert_eq!(c.after_audio(&speech), None);
        }
        for _ in 0..5 {
            assert_eq!(c.after_audio(&silence), None);
        }
        // Once speech reaches 1.5 s (5 more chunks = 1.5 s total) and pauses for 400 ms, cut.
        for _ in 0..5 {
            assert_eq!(c.after_audio(&speech), None);
        }
        for _ in 0..3 {
            assert_eq!(c.after_audio(&silence), None);
        }
        assert_eq!(c.after_audio(&silence).as_deref(), Some(AUDIO_STREAM_END));
        // Further silence after the cut does not re-fire.
        for _ in 0..6 {
            assert_eq!(c.after_audio(&silence), None);
        }
    }

    #[test]
    fn hybrid_vad_tightens_to_short_pause_after_long_continuous_speech() {
        let mut c = hybrid_client();
        let speech = pcm_chunk(10_000);
        let silence = pcm_chunk(0);

        // 7.0 s of continuous speech (70 chunks of 100 ms).
        for _ in 0..70 {
            assert_eq!(c.after_audio(&speech), None);
        }
        // A 200 ms micro-pause now triggers the cut ahead of any server forced cut.
        assert_eq!(c.after_audio(&silence), None);
        assert_eq!(c.after_audio(&silence).as_deref(), Some(AUDIO_STREAM_END));
    }

    #[test]
    fn hybrid_vad_resets_across_server_close_pause_stop_handover_and_reconnect() {
        use crate::realtime::test_support::Harness;
        let mut h = Harness::new(hybrid_client());
        let speech = pcm_chunk(10_000);
        let silence = pcm_chunk(0);

        // 1) Server finalizes the segment first: subsequent silence must not double-cut.
        for _ in 0..20 {
            assert_eq!(h.proto.after_audio(&speech), None);
        }
        h.send(&final_frame("Already finalized."));
        for _ in 0..6 {
            assert_eq!(h.proto.after_audio(&silence), None);
        }

        // 2) Server ACTIVITY_END resets too.
        for _ in 0..20 {
            assert_eq!(h.proto.after_audio(&speech), None);
        }
        h.send(END);
        for _ in 0..6 {
            assert_eq!(h.proto.after_audio(&silence), None);
        }

        // 3) Pause / Stop / handover close flushes and clears state; setupComplete on the
        //    next connection starts fresh so prior speech never carries over.
        for _ in 0..20 {
            assert_eq!(h.proto.after_audio(&speech), None);
        }
        assert_eq!(h.proto.closing_json().unwrap(), [AUDIO_STREAM_END]);
        for _ in 0..6 {
            assert_eq!(h.proto.after_audio(&silence), None);
        }
        for _ in 0..20 {
            assert_eq!(h.proto.after_audio(&speech), None);
        }
        h.send(r#"{"setupComplete":{}}"#);
        for _ in 0..6 {
            assert_eq!(h.proto.after_audio(&silence), None);
        }
    }

    #[test]
    fn quiet_loopback_flushes_open_speech_with_silero_and_after_a_second_without_it() {
        let mut hybrid = hybrid_client();
        assert_eq!(hybrid.audio_idle_after(), Some(PAUSE_TO_CUT));
        // Quiet session: nothing to flush.
        assert!(hybrid.on_audio_idle().unwrap().is_empty());
        // Speech followed by loopback going silent (no more chunks delivered): flushes once.
        assert_eq!(hybrid.after_audio(&pcm_chunk(10_000)), None);
        assert_eq!(hybrid.on_audio_idle().unwrap(), [AUDIO_STREAM_END]);
        assert!(hybrid.on_audio_idle().unwrap().is_empty());

        // Without Silero (unsupported CPU or missing model): the server alone cuts on pauses, and
        // is told when the audio itself pauses.
        let mut plain = client();
        assert_eq!(plain.audio_idle_after(), Some(AUDIO_PAUSED_AFTER));
        assert_eq!(plain.on_audio_idle().unwrap(), [AUDIO_STREAM_END]);
        for _ in 0..20 {
            assert_eq!(plain.after_audio(&pcm_chunk(10_000)), None);
        }
        for _ in 0..6 {
            assert_eq!(plain.after_audio(&pcm_chunk(0)), None);
        }
    }

    /// Real bundled Silero on `rehearsal-en.wav`: cuts at the recording's natural sentence pauses
    /// and never in silence.
    #[test]
    fn bundled_silero_cuts_the_rehearsal_recording_at_real_pauses() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("resources");
        let vad = Arc::new(Vad::load(&root.join(crate::whisper::vad::RESOURCE)).unwrap());
        let samples =
            crate::audio::fixture::load_fixture(&root.join("fixtures/rehearsal-en.wav")).unwrap();
        let mut c = GeminiTranscribeConfig {
            api_key: String::new(),
            model: DEFAULT_TRANSCRIBE_MODEL.to_string(),
            host: crate::gemini::DEFAULT_HOST.to_string(),
            language_codes: &[],
            custom_vocabulary: Vec::new(),
            vad: Some(vad),
            origin: Origin::Microphone,
        }
        .into_client();

        let mut pcm = Vec::new();
        let mut cuts = 0usize;
        for chunk in samples.chunks(crate::audio::chunk_samples(16_000)) {
            pcm.clear();
            crate::audio::resample::f32_to_pcm16_le(chunk, &mut pcm);
            if let Some(frame) = c.after_audio(&pcm) {
                assert_eq!(frame, AUDIO_STREAM_END);
                cuts += 1;
            }
        }
        // Four sentences with real pauses in `rehearsal-en.wav`: expect at least 3 pause cuts.
        assert!(
            cuts >= 3,
            "expected pause cuts on rehearsal-en.wav, got {cuts}"
        );
        // Silence afterwards never triggers another cut.
        for _ in 0..10 {
            assert_eq!(c.after_audio(&pcm_chunk(0)), None);
        }
    }
}

/// Opt-in probe against the real endpoint. Ignored by default, so CI never runs it and it
/// never bills anyone by accident:
///
/// ```text
/// GEMINI_API_KEY=... cargo test -p live-translation --lib live_probe -- --ignored --nocapture
/// ```
///
/// Serialization tests pin this client to the *documented* shape. They cannot tell us the
/// documentation is right — and it demonstrably is not everywhere, since the live translate
/// guide still shows the transcription sidecars nested under `generationConfig`, a placement
/// the server rejects outright. This closes that gap by putting the production setup message,
/// audio frame and response types in front of Google's servers with the bundled rehearsal
/// recording as input. Re-run it before an event, as `docs/gemini-live-api.md` asks.
#[cfg(test)]
mod live_probe {
    use std::time::Duration;

    use futures_util::{SinkExt, StreamExt};
    use tokio_tungstenite::connect_async;
    use tokio_tungstenite::tungstenite::Message;

    use super::*;
    use crate::audio::fixture::load_fixture;
    use crate::audio::{chunk_samples, resample::f32_to_pcm16_le};
    use crate::gemini::DEFAULT_HOST;
    use crate::gemini::protocol::AUDIO_STREAM_END;

    /// The Live API replies in **binary** frames carrying UTF-8 JSON, not text frames —
    /// undocumented, and the reason this probe reads them the way `realtime/socket.rs` does
    /// rather than matching on `Message::Text`. A text-only reader sees the socket go silent.
    fn frame_json(message: &Message) -> Option<String> {
        match message {
            Message::Text(text) => Some(text.to_string()),
            Message::Binary(bytes) => String::from_utf8(bytes.to_vec()).ok(),
            _ => None,
        }
    }

    const FIXTURE: &str = "resources/fixtures/rehearsal-en.wav";
    const RATE: u32 = 16_000;
    /// The recording is about twenty seconds; the rest is head-room for the closing drain.
    const DEADLINE: Duration = Duration::from_secs(60);

    #[tokio::test]
    #[ignore = "streams the bundled fixture to Google and bills the key; run with --ignored"]
    async fn the_documented_shape_is_the_shape_the_server_accepts() {
        let config = GeminiTranscribeConfig {
            // Proves the server takes the field where the client puts it, not that it helps.
            custom_vocabulary: vec!["Gemini".to_string(), "Voxtral".to_string()],
            ..config(&[])
        };

        let samples = load_fixture(std::path::Path::new(FIXTURE))
            .expect("the bundled rehearsal fixture should load");
        let per_chunk = chunk_samples(RATE);
        println!(
            "probing {} with {:.1}s of bundled speech",
            config.model,
            samples.len() as f32 / RATE as f32
        );
        let config = config.into_client();

        let (socket, _) = connect_async(config.connect_request().unwrap())
            .await
            .expect("the Live API should accept the connection");
        let (mut write, mut read) = socket.split();

        // Failure here is the one this probe exists for: a setup field in the wrong place
        // comes back as `Unknown name ... Cannot find field`, not as a bad transcript.
        write
            .send(Message::Text(config.setup_json().unwrap().unwrap().into()))
            .await
            .unwrap();
        let deadline = tokio::time::Instant::now() + DEADLINE;
        loop {
            let message = tokio::time::timeout_at(deadline, read.next())
                .await
                .expect("timed out waiting for setupComplete")
                .expect("the server closed before confirming setup")
                .unwrap();
            if let Message::Close(frame) = &message {
                panic!("the server rejected setup: {frame:?}");
            }
            if let Some(json) = frame_json(&message) {
                let parsed: ServerMessage = serde_json::from_str(&json)
                    .unwrap_or_else(|e| panic!("unparsed setup reply: {e} :: {json}"));
                assert!(
                    parsed.error.is_none(),
                    "the server rejected setup: {:?}",
                    parsed.error
                );
                if parsed.setup_complete.is_some() {
                    println!("setup accepted");
                    break;
                }
            }
        }

        // Pace the fixture at wall-clock speed. Dumping twenty seconds of audio at once is a
        // different thing from a live room, and this probe is only worth what its realism is.
        let sender = tokio::spawn(async move {
            let mut pcm = Vec::new();
            for chunk in samples.chunks(per_chunk) {
                pcm.clear();
                f32_to_pcm16_le(chunk, &mut pcm);
                if write
                    .send(Message::Text(
                        GeminiTranscribeClient::audio_frame(&pcm).into(),
                    ))
                    .await
                    .is_err()
                {
                    return write;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            let _ = write.send(Message::Text(AUDIO_STREAM_END.into())).await;
            write
        });

        let mut interim = Vec::new();
        let mut finals: Vec<String> = Vec::new();
        let mut closes = 0usize;
        while let Ok(Some(Ok(message))) = tokio::time::timeout_at(deadline, read.next()).await {
            let Some(json) = frame_json(&message) else {
                continue;
            };
            let parsed: ServerMessage = serde_json::from_str(&json)
                .unwrap_or_else(|e| panic!("unparsed server message: {e} :: {json}"));
            assert!(parsed.error.is_none(), "provider error: {:?}", parsed.error);
            let Some(content) = parsed.server_content else {
                continue;
            };
            if let Some(t) = content.interim_input_transcription {
                println!("  interim: {}", t.text);
                interim.push(t.text);
            }
            if let Some(t) = content.input_transcription {
                println!("  FINAL:   {}", t.text);
                finals.push(t.text);
            }
            if content.generation_complete.unwrap_or(false) {
                println!("  [generationComplete]");
                closes += 1;
            }
            // The fixture is one short passage; one finalized segment is enough to prove the
            // field names, and waiting for the socket to close would only cost wall clock.
            if !finals.is_empty() && sender.is_finished() {
                break;
            }
        }

        assert!(
            !finals.iter().any(String::is_empty) && !finals.is_empty(),
            "expected at least one non-empty inputTranscription; interim seen: {}",
            interim.len()
        );
        assert!(
            closes > 0,
            "expected generationComplete to close a segment; the client relies on it to \
             finalize a segment that yields no transcript"
        );
        // Interim is a revision of the segment in progress, never an increment of it. If this
        // ever stops holding, the client's replace-don't-append rule is wrong.
        assert!(
            interim.len() > finals.len(),
            "expected many speculative updates per finalized segment, got {} and {}",
            interim.len(),
            finals.len()
        );
        println!(
            "ok — {} interim update(s), {} finalized segment(s), {} segment close(s)",
            interim.len(),
            finals.len(),
            closes
        );
    }

    /// The production client's configuration, with the key the app saved (or `GEMINI_API_KEY`),
    /// read in process and never printed.
    fn config(language_codes: &'static [&'static str]) -> GeminiTranscribeConfig {
        let _ = dotenvy::dotenv();
        GeminiTranscribeConfig {
            api_key: crate::secrets::resolve_api_key(crate::types::Provider::GeminiTranscribe)
                .expect("save a Gemini key in the app, or set GEMINI_API_KEY"),
            model: DEFAULT_TRANSCRIBE_MODEL.to_string(),
            host: DEFAULT_HOST.to_string(),
            language_codes,
            custom_vocabulary: Vec::new(),
            vad: None,
            origin: Origin::Microphone,
        }
    }

    type Socket = tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >;

    /// Send the production setup and wait for `setupComplete`. `Err` carries the server's
    /// error or close frame, which name the field it refused and nothing secret.
    async fn setup(config: &GeminiTranscribeConfig) -> Result<Socket, String> {
        setup_in_mode(config, None).await
    }

    /// [`setup`], with the transcription `mode` replaced when one is given.
    async fn setup_in_mode(
        config: &GeminiTranscribeConfig,
        mode: Option<&str>,
    ) -> Result<Socket, String> {
        let client = config.clone().into_client();
        let mut setup: serde_json::Value =
            serde_json::from_str(&client.setup_json().unwrap().unwrap()).unwrap();
        if let Some(mode) = mode {
            setup["setup"]["inputAudioTranscription"]["mode"] = mode.into();
        }
        let (mut socket, _) = connect_async(client.connect_request().unwrap())
            .await
            .expect("the Live API should accept the connection");
        socket
            .send(Message::Text(setup.to_string().into()))
            .await
            .unwrap();
        let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
        loop {
            let message = match tokio::time::timeout_at(deadline, socket.next()).await {
                Err(_) => return Err("timed out waiting for setupComplete".into()),
                Ok(None) => return Err("closed before setupComplete".into()),
                Ok(Some(Err(error))) => return Err(error.to_string()),
                Ok(Some(Ok(message))) => message,
            };
            if let Message::Close(frame) = &message {
                return Err(format!("{frame:?}"));
            }
            if let Some(json) = frame_json(&message) {
                let parsed: ServerMessage = serde_json::from_str(&json)
                    .unwrap_or_else(|e| panic!("unparsed setup reply: {e} :: {json}"));
                if let Some(error) = parsed.error {
                    return Err(error.to_string());
                }
                if parsed.setup_complete.is_some() {
                    return Ok(socket);
                }
            }
        }
    }

    /// Every `languageCodes` list the client can send, set up and closed without a byte of
    /// audio — so nothing is transcribed — plus three codes it never sends, to show whether
    /// the server checks the field at all.
    #[tokio::test]
    #[ignore = "opens a Gemini session per spoken language without sending audio; run with --ignored"]
    async fn every_spoken_language_hint_is_accepted() {
        let catalogue: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../../src/lib/whisperLanguages.json")).unwrap();
        let mut refused = Vec::new();
        for spoken in catalogue.iter().filter_map(|l| l["code"].as_str()) {
            let Some(codes) = language_codes(spoken) else {
                continue;
            };
            let verdict = setup(&config(codes)).await;
            println!(
                "{spoken} {codes:?}: {:?}",
                verdict.as_ref().map(|_| "accepted")
            );
            if let Ok(mut socket) = verdict {
                let _ = socket.close(None).await;
            } else {
                refused.push(spoken);
            }
        }
        for codes in [&["fr"][..], &["es-ES"], &["xx-XX"]] {
            let verdict = setup(&config(codes)).await;
            println!(
                "(not sent) {codes:?}: {:?}",
                verdict.as_ref().map(|_| "accepted")
            );
            if let Ok(mut socket) = verdict {
                let _ = socket.close(None).await;
            }
        }
        assert!(refused.is_empty(), "refused: {refused:?}");
    }

    /// Stream the French recording once per hint and print the finalized segments: the right
    /// hint, and English, to see what a wrong one does.
    #[tokio::test]
    #[ignore = "streams the bundled French fixture to Google twice and bills the key; run with --ignored"]
    async fn the_french_recording_under_a_right_and_a_wrong_hint() {
        let samples = load_fixture(std::path::Path::new("resources/fixtures/rehearsal-fr.wav"))
            .expect("the bundled rehearsal fixture should load");
        for spoken in ["fr", "en"] {
            let config = config(language_codes(spoken).unwrap());
            let socket = setup(&config)
                .await
                .unwrap_or_else(|e| panic!("{spoken}: setup refused: {e}"));
            println!(
                "=== hint {spoken} {:?}: setup accepted",
                config.language_codes
            );
            let (mut write, mut read) = socket.split();
            let audio = samples.clone();
            let sender = tokio::spawn(async move {
                let mut pcm = Vec::new();
                for chunk in audio.chunks(chunk_samples(RATE)) {
                    pcm.clear();
                    f32_to_pcm16_le(chunk, &mut pcm);
                    let frame = GeminiTranscribeClient::audio_frame(&pcm);
                    if write.send(Message::Text(frame.into())).await.is_err() {
                        return write;
                    }
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
                let _ = write.send(Message::Text(AUDIO_STREAM_END.into())).await;
                write
            });
            let deadline = tokio::time::Instant::now() + DEADLINE;
            let mut finals = Vec::new();
            while let Ok(Some(Ok(message))) = tokio::time::timeout_at(deadline, read.next()).await {
                let Some(json) = frame_json(&message) else {
                    continue;
                };
                let parsed: ServerMessage = serde_json::from_str(&json)
                    .unwrap_or_else(|e| panic!("unparsed server message: {e} :: {json}"));
                assert!(parsed.error.is_none(), "provider error: {:?}", parsed.error);
                if let Some(text) = parsed.server_content.and_then(|c| c.input_transcription) {
                    println!("  FINAL: {}", text.text);
                    finals.push(text.text);
                }
                // The final after `audioStreamEnd` is the last one the recording yields.
                if sender.is_finished() && !finals.is_empty() {
                    let quiet = tokio::time::Instant::now() + Duration::from_secs(4);
                    while let Ok(Some(Ok(message))) =
                        tokio::time::timeout_at(quiet, read.next()).await
                    {
                        let Some(json) = frame_json(&message) else {
                            continue;
                        };
                        if let Ok(parsed) = serde_json::from_str::<ServerMessage>(&json)
                            && let Some(text) =
                                parsed.server_content.and_then(|c| c.input_transcription)
                        {
                            println!("  FINAL: {}", text.text);
                            finals.push(text.text);
                        }
                    }
                    break;
                }
            }
            drop(sender.await.unwrap());
            assert!(
                finals.iter().any(|t| !t.is_empty()),
                "{spoken}: no transcript"
            );
        }
    }

    /// Three passages with six seconds of silence between them (French, English, French)
    /// under the production setup, printing every frame but the interim ones in arrival order.
    /// On 23 November 2026 its VERBATIM run is the recording behind
    /// `client_tests::verbatim_segments_are_captioned_one_by_one_and_none_is_lost`.
    #[tokio::test]
    #[ignore = "streams about eighty seconds of the bundled fixtures to Google and bills the key; run with --ignored"]
    async fn verbatim_finals_across_three_passages() {
        three_passages(None).await;
    }

    /// The same stream in `SMART` mode, used through 1.15.0. On 23 November 2026 each final was
    /// "the complete updated replacement text for the session so far", the repeated passage
    /// was cleaned away, and finals came 15 to 30 seconds late (`docs/gemini-live-api.md`).
    #[tokio::test]
    #[ignore = "streams about eighty seconds of the bundled fixtures to Google and bills the key; run with --ignored"]
    async fn smart_finals_across_three_passages() {
        three_passages(Some("SMART")).await;
    }

    /// French, six seconds of silence, English, six seconds, French: about 79 seconds.
    fn three_passage_stream() -> (Vec<f32>, [f32; 3]) {
        let french = load_fixture(std::path::Path::new("resources/fixtures/rehearsal-fr.wav"))
            .expect("the bundled rehearsal fixture should load");
        let english = load_fixture(std::path::Path::new(FIXTURE))
            .expect("the bundled rehearsal fixture should load");
        let silence = vec![0.0_f32; RATE as usize * 6];
        let seconds = |samples: usize| samples as f32 / RATE as f32;
        let ends = [
            seconds(french.len()),
            seconds(french.len() + silence.len() + english.len()),
            seconds(2 * (french.len() + silence.len()) + english.len()),
        ];
        let stream = [&french[..], &silence, &english, &silence, &french].concat();
        (stream, ends)
    }

    /// Records what `run_session` reports, with when.
    struct Live(std::sync::mpsc::Sender<(std::time::Instant, String, bool)>);

    impl crate::realtime::Events for Live {
        fn caption(&self, caption: crate::types::Caption<'_>) {
            let _ = self.0.send((
                std::time::Instant::now(),
                caption.text.to_string(),
                caption.final_,
            ));
        }

        fn status(&self, update: crate::types::StatusUpdate) {
            if let Some(error) = update.message {
                println!(
                    "status {:?}: {}",
                    update.state,
                    error.detail.unwrap_or_default()
                );
            }
        }
    }

    /// The three passages through the real runner and the production client, at the pace of
    /// speech, printing each final caption as the app would show it and how long after its
    /// passage's audio ended it came.
    #[tokio::test]
    #[ignore = "streams about eighty seconds of the bundled fixtures to Google and bills the key; run with --ignored"]
    async fn captions_across_three_passages_as_the_app_shows_them() {
        use crate::audio::AudioChunk;

        let (stream, ends) = three_passage_stream();
        let (events, recorded) = std::sync::mpsc::channel();
        let (audio, audio_rx) = tokio::sync::mpsc::channel(5);
        let (_pause, pause_rx) = tokio::sync::watch::channel(false);
        let cancel = tokio_util::sync::CancellationToken::new();
        let session = tokio::spawn(crate::realtime::run_session(
            Live(events),
            config(&[]).into_client(),
            audio_rx,
            cancel.clone(),
            crate::timing::SessionClock::start(),
            pause_rx,
            crate::realtime::Track {
                lane: 0,
                turns: crate::realtime::TurnCounter::default(),
            },
        ));
        let started = std::time::Instant::now();
        for chunk in stream.chunks(chunk_samples(RATE)) {
            let mut pcm_le = Vec::new();
            f32_to_pcm16_le(chunk, &mut pcm_le);
            audio.send(AudioChunk { pcm_le }).await.unwrap();
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        println!(
            "audio sent in {:.1}s; passages end at {:.1}s, {:.1}s and {:.1}s of audio",
            started.elapsed().as_secs_f32(),
            ends[0],
            ends[1],
            ends[2]
        );
        // The last segment's final, then Stop: the close drain flushes what is left.
        tokio::time::sleep(Duration::from_secs(15)).await;
        cancel.cancel();
        session.await.unwrap();

        let events: Vec<_> = recorded.try_iter().collect();
        let mut interims = 0usize;
        let mut finals = Vec::new();
        for (at, text, final_) in &events {
            if *final_ {
                let at = at.duration_since(started).as_secs_f32();
                println!("{at:>6.1}s FINAL ({interims} interim before): {text}");
                interims = 0;
                finals.push(text.clone());
            } else {
                interims += 1;
            }
        }
        assert!(finals.iter().filter(|t| !t.is_empty()).count() >= 3);
    }

    /// The English rehearsal recording twice with no silence between, as Rehearse loops it,
    /// printing every frame in arrival order, interims included: how Transcribe Live ends a
    /// segment in continuous speech, and whether a final follows its `ACTIVITY_END`.
    #[tokio::test]
    #[ignore = "streams about fifty seconds of the bundled fixture to Google and bills the key; run with --ignored"]
    async fn every_frame_of_continuous_speech() {
        let english = load_fixture(std::path::Path::new(FIXTURE))
            .expect("the bundled rehearsal fixture should load");
        let stream = [&english[..], &english[..]].concat();
        let config = config(&[]);
        let socket = setup_in_mode(&config, None)
            .await
            .unwrap_or_else(|e| panic!("setup refused: {e}"));
        let (mut write, mut read) = socket.split();
        let started = tokio::time::Instant::now();
        let sender = tokio::spawn(async move {
            let mut pcm = Vec::new();
            for chunk in stream.chunks(chunk_samples(RATE)) {
                pcm.clear();
                f32_to_pcm16_le(chunk, &mut pcm);
                let frame = GeminiTranscribeClient::audio_frame(&pcm);
                if write.send(Message::Text(frame.into())).await.is_err() {
                    return write;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            let _ = write.send(Message::Text(AUDIO_STREAM_END.into())).await;
            write
        });
        let deadline = started + Duration::from_secs(90);
        let mut drained_at = None;
        while let Ok(Some(Ok(message))) = tokio::time::timeout_at(deadline, read.next()).await {
            let Some(json) = frame_json(&message) else {
                continue;
            };
            println!("{:>6.2}s {json}", started.elapsed().as_secs_f32());
            if sender.is_finished() {
                let at = *drained_at.get_or_insert_with(tokio::time::Instant::now);
                if at.elapsed() > Duration::from_secs(8) {
                    break;
                }
            }
        }
        drop(sender.await.unwrap());
    }

    async fn three_passages(mode: Option<&'static str>) {
        let (stream, _) = three_passage_stream();
        println!(
            "streaming {:.1}s: French, 6 s silence, English, 6 s silence, French",
            stream.len() as f32 / RATE as f32
        );

        let config = config(&[]);
        let socket = setup_in_mode(&config, mode)
            .await
            .unwrap_or_else(|e| panic!("setup refused: {e}"));
        let (mut write, mut read) = socket.split();
        let started = tokio::time::Instant::now();
        let sender = tokio::spawn(async move {
            let mut pcm = Vec::new();
            for chunk in stream.chunks(chunk_samples(RATE)) {
                pcm.clear();
                f32_to_pcm16_le(chunk, &mut pcm);
                let frame = GeminiTranscribeClient::audio_frame(&pcm);
                if write.send(Message::Text(frame.into())).await.is_err() {
                    return write;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            let _ = write.send(Message::Text(AUDIO_STREAM_END.into())).await;
            write
        });

        let deadline = started + Duration::from_secs(150);
        let mut interim = 0usize;
        let mut last_interim = String::new();
        let mut finals: Vec<String> = Vec::new();
        let mut drained_at = None;
        while let Ok(Some(Ok(message))) = tokio::time::timeout_at(deadline, read.next()).await {
            let Some(json) = frame_json(&message) else {
                continue;
            };
            let parsed: ServerMessage = serde_json::from_str(&json)
                .unwrap_or_else(|e| panic!("unparsed server message: {e} :: {json}"));
            assert!(parsed.error.is_none(), "provider error: {:?}", parsed.error);
            let Some(content) = parsed.server_content else {
                println!("{:>6.1}s {json}", started.elapsed().as_secs_f32());
                continue;
            };
            if let Some(text) = &content.interim_input_transcription
                && content.input_transcription.is_none()
            {
                interim += 1;
                last_interim.clone_from(&text.text);
                continue;
            }
            if interim > 0 {
                println!("        ({interim} interim, the last: {last_interim:?})");
                interim = 0;
            }
            println!("{:>6.1}s {json}", started.elapsed().as_secs_f32());
            if let Some(text) = content.input_transcription {
                finals.push(text.text);
            }
            // Once the audio is all sent, give the server ten seconds to flush and stop.
            if sender.is_finished() {
                let at = *drained_at.get_or_insert_with(tokio::time::Instant::now);
                if at.elapsed() > Duration::from_secs(10) {
                    break;
                }
            }
        }
        drop(sender.await.unwrap());
        println!("{} finalized segment(s)", finals.len());
        for (i, text) in finals.iter().enumerate() {
            println!("--- final {i} ({} chars)\n{text}", text.chars().count());
        }
        assert!(finals.len() > 1, "expected more than one final");
    }

    /// Issue #281: run the production `GeminiTranscribeClient` with bundled Silero Hybrid VAD
    /// through the real session runner (`crate::realtime::run_session`) on continuous speech
    /// (`rehearsal-en.wav` twice with no silence between), verifying every sentence is captioned
    /// cleanly with no lost words.
    #[tokio::test]
    #[ignore = "streams ~42s of continuous speech with Hybrid VAD to Google and bills the key"]
    async fn hybrid_vad_on_continuous_speech() {
        use crate::audio::AudioChunk;

        let vad_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("resources")
            .join(crate::whisper::vad::RESOURCE);
        let vad = Arc::new(
            crate::whisper::vad::Vad::load(&vad_path).expect("bundled Silero should load"),
        );
        let english = load_fixture(std::path::Path::new(FIXTURE))
            .expect("the bundled rehearsal fixture should load");
        let stream = [&english[..], &english[..]].concat();

        let client = GeminiTranscribeConfig {
            vad: Some(vad),
            ..config(&[])
        }
        .into_client();

        let (events, recorded) = std::sync::mpsc::channel();
        let (audio, audio_rx) = tokio::sync::mpsc::channel(5);
        let (_pause, pause_rx) = tokio::sync::watch::channel(false);
        let cancel = tokio_util::sync::CancellationToken::new();
        let session = tokio::spawn(crate::realtime::run_session(
            Live(events),
            client,
            audio_rx,
            cancel.clone(),
            crate::timing::SessionClock::start(),
            pause_rx,
            crate::realtime::Track {
                lane: 0,
                turns: crate::realtime::TurnCounter::default(),
            },
        ));
        let started = std::time::Instant::now();
        for chunk in stream.chunks(chunk_samples(RATE)) {
            let mut pcm_le = Vec::new();
            f32_to_pcm16_le(chunk, &mut pcm_le);
            audio.send(AudioChunk { pcm_le }).await.unwrap();
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        tokio::time::sleep(Duration::from_secs(4)).await;
        cancel.cancel();
        session.await.unwrap();

        let finals: Vec<String> = recorded
            .try_iter()
            .filter_map(|(at, text, final_)| {
                if final_ && !text.is_empty() {
                    println!(
                        "{:>6.1}s FINAL: {text}",
                        at.duration_since(started).as_secs_f32()
                    );
                    Some(text)
                } else {
                    None
                }
            })
            .collect();
        let joined = finals.join(" ");
        println!("Hybrid VAD through run_session: {} finals", finals.len());
        assert!(
            finals.len() >= 6,
            "expected sentence-shaped finals, got {}",
            finals.len()
        );
        for phrase in [
            "rehearsal recording for the live caption system",
            "speaker is presenting to an audience",
            "every sentence is transcribed and shown on screen as it is spoken",
            "corrected once the sentence becomes clear",
            "check the overlay before the room fills up",
        ] {
            let count = joined.to_lowercase().matches(phrase).count();
            assert_eq!(count, 2, "expected '{phrase}' twice in: {joined}");
        }
    }
}
