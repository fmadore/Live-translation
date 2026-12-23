//! Mistral Voxtral Mini Transcribe Realtime 3.1. Unlike the translation providers, its
//! transcript is the audience caption itself: it goes in the accumulator's `text`, where a
//! translation would, and is exported through the existing caption/transcript path.

use std::time::Duration;

use anyhow::Result;
use tokio_tungstenite::tungstenite::handshake::client::Request;

use super::protocol::{ServerEvent, SessionUpdate};
use crate::realtime::{
    AUDIO_IDLE_AFTER, CaptionUpdate, FATAL_WORDING, Keepalive, MessageControl, MessageOutcome,
    RealtimeProtocol, ReportedUsage, SILENCE_AFTER_AUDIO, Signal, TurnAccumulator, bearer_request,
    ends_sentence, idle_keepalive, parse_or_log, provider_error, ws_url,
};
use crate::types::Origin;

pub const DEFAULT_MISTRAL_MODEL: &str = "voxtral-mini-transcribe-realtime-3-1";
pub const DEFAULT_MISTRAL_HOST: &str = "api.mistral.ai";
/// A small context window keeps subtitles responsive while improving recognition quality.
pub const DEFAULT_TARGET_STREAMING_DELAY_MS: u32 = 480;
const FINALIZE_AFTER: Duration = Duration::from_millis(900);
/// Published hourly list rates in USD: Realtime 3.0 and 3.1 ($0.48/hr), and 2602 ($0.36/hr).
/// `src/lib/contract.test.ts` holds the first to `providers.ts`.
const RATE_REALTIME_3: f64 = 0.48;
const RATE_REALTIME_2602: f64 = 0.36;

/// Map a Whisper language code from the setup picker to the two-letter ISO 639-1 code
/// Mistral accepts, or `None` when Whisper's code has no two-letter ISO 639-1 form (such as
/// three-letter `"haw"` for Hawaiian). Whisper names Javanese `"jw"`, whereas ISO 639-1 is
/// `"jv"`.
pub fn language_code(spoken: &str) -> Option<&str> {
    if spoken == "jw" {
        return Some("jv");
    }
    if spoken.len() == 2 && spoken.bytes().all(|b| b.is_ascii_lowercase()) {
        Some(spoken)
    } else {
        None
    }
}

/// Refuse a spoken language Mistral cannot be told. `None` keeps automatic detection.
pub fn validate_spoken_language(spoken: Option<&str>) -> Result<()> {
    if let Some(code) = spoken {
        anyhow::ensure!(
            language_code(code).is_some(),
            "Mistral does not accept spoken language '{code}' (expected a two-letter ISO 639-1 code)"
        );
    }
    Ok(())
}

#[derive(Clone)]
pub struct MistralConfig {
    pub api_key: String,
    pub model: String,
    pub host: String,
    pub target_streaming_delay_ms: u32,
    /// The session's glossary, sent as `context_bias`.
    pub context_bias: Vec<String>,
    /// Optional ISO 639-1 language hint, sent on Realtime 3 when known.
    pub language: Option<String>,
    pub origin: Origin,
}

impl MistralConfig {
    /// Realtime 2602, the model before Realtime 3, still reachable through
    /// `MISTRAL_TRANSCRIBE_MODEL` until Mistral retires it on 30 April 2027. It rejects turn
    /// detection and context bias, which 3.0, reachable the same way, takes as 3.1 does.
    fn is_realtime_2602(&self) -> bool {
        self.model.contains("2602")
    }

    /// The protocol the realtime runner drives for this source, with nothing heard yet.
    pub fn into_client(self) -> MistralClient {
        MistralClient {
            config: self,
            setup_done: false,
            received_delta: false,
            mid_turn: false,
        }
    }

    fn ws_url(&self) -> String {
        ws_url(
            &self.host,
            &format!("/v1/audio/transcriptions/realtime?model={}", self.model),
        )
    }
}

/// One Mistral source: its configuration, plus what the provider has sent on the current
/// connection that a later event depends on. That part is the protocol's own business, so it
/// lives here rather than in a configuration the session has to fill in.
pub struct MistralClient {
    config: MistralConfig,
    /// Whether the current connection has completed `session.updated`. Used to distinguish a
    /// setup-time context overflow (an oversized `context_bias`, which is fatal) from a
    /// long-session audio context overflow (65,536-token window full, which hands over to a
    /// fresh session).
    setup_done: bool,
    /// Whether the provider's current session has streamed any transcript delta. Cleared by
    /// the `session.created` that opens each connection.
    received_delta: bool,
    /// Whether turn detection last said the speaker is talking: after `turn.start` or
    /// `turn.resume`, until `turn.eager_end` or `turn.end`. Never set on Realtime 2602.
    mid_turn: bool,
}

impl RealtimeProtocol for MistralClient {
    const NAME: &'static str = "Mistral";
    const AUDIO_FRAME: (&'static str, &'static str) =
        (r#"{"type":"input_audio.append","audio":""#, r#""}"#);
    const APPENDS: bool = true;

    fn origin(&self) -> Origin {
        self.config.origin
    }

    fn connect_request(&self) -> Result<Request> {
        bearer_request(Self::NAME, &self.config.ws_url(), &self.config.api_key)
    }

    fn setup_json(&self) -> Result<Option<String>> {
        let update = SessionUpdate::pcm16(self.config.target_streaming_delay_ms);
        if self.config.is_realtime_2602() {
            if !self.config.context_bias.is_empty() {
                tracing::warn!(
                    model = %self.config.model,
                    "this Mistral model takes no glossary; sending none"
                );
            }
            if self.config.language.is_some() {
                tracing::warn!(
                    model = %self.config.model,
                    "this Mistral model takes no spoken-language hint; sending none"
                );
            }
            return Ok(Some(serde_json::to_string(&update)?));
        }
        Ok(Some(serde_json::to_string(
            &update
                .with_turns_and_bias(&self.config.context_bias)
                .with_language(self.config.language.as_deref()),
        )?))
    }

    fn wait_for_setup_complete(&self) -> bool {
        true
    }

    /// Mistral ends a session after 30 seconds without audio (code 3401, seen live on 17
    /// November 2026 on the system source of a quiet meeting). Silence goes out well before.
    fn keepalive(&self) -> Option<Keepalive> {
        Some(idle_keepalive())
    }

    fn audio_idle_after(&self) -> Option<Duration> {
        Some(AUDIO_IDLE_AFTER)
    }

    /// A word is written once a streaming delay of audio has followed it, and turn detection
    /// needs half a second of silence to end the turn. 3.1's `input_audio.flush_now` would ask for
    /// the words at once, but nothing says that it works beside turn detection.
    fn silence_after_audio(&self) -> Duration {
        SILENCE_AFTER_AUDIO
    }

    fn closing_json(&mut self) -> Result<Vec<String>> {
        Ok(vec![
            r#"{"type":"input_audio.flush"}"#.to_string(),
            r#"{"type":"input_audio.end"}"#.to_string(),
        ])
    }

    /// `transcription.done`, the answer to `input_audio.end`, is the only event with usage.
    fn wait_for_usage_on_close(&self) -> bool {
        true
    }

    fn handle_message(&mut self, text: &str, acc: &mut TurnAccumulator) -> MessageOutcome {
        let Some(event) = parse_or_log::<ServerEvent>(Self::NAME, text) else {
            return MessageOutcome::default();
        };

        match event.kind.as_str() {
            "session.created" => {
                self.setup_done = false;
                self.received_delta = false;
                self.mid_turn = false;
                tracing::debug!(origin = ?self.config.origin, "Mistral session created");
            }
            "session.updated" => {
                self.setup_done = true;
                self.received_delta = false;
                self.mid_turn = false;
                tracing::debug!(origin = ?self.config.origin, "Mistral session updated; streaming audio");
                return MessageOutcome::setup_complete();
            }
            "turn.start" | "turn.resume" => self.mid_turn = true,
            // Most pauses between sentences send one, followed by `turn.resume`.
            "turn.eager_end" => self.mid_turn = false,
            "transcription.text.delta" => {
                if let Some(delta) = event.text.as_deref().filter(|delta| !delta.is_empty()) {
                    self.received_delta = true;
                    acc.text.push_str(delta);
                    return MessageOutcome::activity(CaptionUpdate::Interim);
                }
            }
            // The speaker finished. Their last words are written a streaming delay after
            // they were spoken, so they can still follow this event; anything spoken after
            // it arrives later than that. The turn closes once the delay has passed.
            "turn.end" => {
                self.mid_turn = false;
                tracing::debug!(origin = ?self.config.origin, reason = ?event.end_reason, "Mistral end of turn");
                return MessageOutcome {
                    signal: Signal::EndOfTurn(Duration::from_millis(u64::from(
                        self.config.target_streaming_delay_ms,
                    ))),
                    ..MessageOutcome::default()
                };
            }
            // The drain's end after `input_audio.end`. Mid-stream the final caption still goes
            // out, and the runner moves to a new session rather than ending the source.
            "transcription.done" => {
                // `done.text` contains the full session transcript. Only use it when the
                // server sent no deltas; otherwise idle-finalized turns would be duplicated.
                if !self.received_delta
                    && acc.text.is_empty()
                    && let Some(full_text) = event.text
                {
                    acc.text = full_text;
                }
                let caption = if acc.is_empty() {
                    CaptionUpdate::None
                } else {
                    CaptionUpdate::Final
                };
                let rate = if self.config.is_realtime_2602() {
                    RATE_REALTIME_2602
                } else {
                    RATE_REALTIME_3
                };
                let usage = event
                    .usage
                    .and_then(|usage| usage.prompt_audio_seconds)
                    .and_then(|seconds| ReportedUsage::for_audio(seconds, rate));
                return MessageOutcome {
                    caption,
                    control: MessageControl::Closed,
                    usage,
                    ..MessageOutcome::default()
                };
            }
            // The official SDK types the error as `{ message, code }`: `message` a string or an
            // object, `code` an integer it calls an internal code for debugging. The shared
            // `classify_json` reads it: HTTP's transient codes and names, and Mistral's own
            // backend failing to reach an internal service (seen live as code 3803 with a gRPC
            // UNAVAILABLE message), timing out on its recogniser (code 3804) or losing it (code
            // 3800, a dead engine), and a session it ended for want of audio (code 3401),
            // reconnect; quota wording and anything unknown stay fatal.
            "error" => {
                let Some(error) = event.error else {
                    return MessageOutcome::control(MessageControl::Fatal(
                        "Mistral realtime transcription error".to_string(),
                    ));
                };
                // Realtime 3 shares a 65,536-token context window between `context_bias` and
                // streamed audio and rejects overflow with a 400. During setup that means the
                // glossary itself is too big (stay fatal); mid-session it means a long meeting
                // filled the window, so hand over to a fresh session.
                if self.setup_done && is_context_window_error(&error) {
                    let origin = self.config.origin;
                    tracing::info!(
                        ?origin,
                        %error,
                        "Mistral session reached its context window; moving to a new one"
                    );
                    return MessageOutcome::control(MessageControl::Handover { time_left: None });
                }
                return provider_error(self, None, &error);
            }
            // Among them 3.1's `transcription.flush_done`, which ends neither a turn nor a drain. It
            // answers `input_audio.flush_now`, which this client does not send: whether that works
            // beside turn detection is not documented.
            _ => {}
        }

        MessageOutcome::default()
    }

    fn finalize_after(&self) -> Option<Duration> {
        Some(FINALIZE_AFTER)
    }

    /// Text can stall for longer than the idle boundary in the middle of a sentence. When turn
    /// detection says the speaker is still talking and the text has not ended a sentence, the
    /// line stays open; a sentence that has ended still closes at the boundary, though the turn
    /// goes on. An empty turn holds nothing open: after `MAX_HOLD` closed an unpunctuated line, turn detection can still say
    /// mid-turn, and a Pause or Stop in a quiet room would wait for words that are not coming.
    fn keeps_turn_open(&self, acc: &TurnAccumulator) -> bool {
        !acc.is_empty() && self.mid_turn && !ends_sentence(&acc.text)
    }
}

/// Whether a Mistral `error` payload reports a context-window overflow (as opposed to quota,
/// billing, or auth failures, which stay fatal).
fn is_context_window_error(error: &serde_json::Value) -> bool {
    let text = error.to_string().to_lowercase();
    if FATAL_WORDING.iter().any(|word| text.contains(word)) {
        return false;
    }
    [
        "context length",
        "context window",
        "maximum context",
        "max context",
        "token limit",
    ]
    .iter()
    .any(|phrase| text.contains(phrase))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::realtime::Signal;
    use crate::realtime::test_support::{Emitted, Harness, handshake};

    fn config(api_key: &str) -> MistralConfig {
        MistralConfig {
            api_key: api_key.to_string(),
            model: DEFAULT_MISTRAL_MODEL.to_string(),
            host: DEFAULT_MISTRAL_HOST.to_string(),
            target_streaming_delay_ms: DEFAULT_TARGET_STREAMING_DELAY_MS,
            context_bias: Vec::new(),
            language: None,
            origin: Origin::Microphone,
        }
    }

    fn harness() -> Harness<MistralClient> {
        Harness::new(config("").into_client())
    }

    fn setup(config: MistralConfig) -> serde_json::Value {
        serde_json::from_str(&config.into_client().setup_json().unwrap().unwrap()).unwrap()
    }

    #[test]
    fn realtime_3_detects_turns_and_takes_the_glossary() {
        let mut config = config("");
        config.context_bias = vec!["Voxtral".into(), "Université Joseph Ki-Zerbo".into()];
        config.language = Some("fr".into());
        let session = &setup(config.clone())["session"];
        assert_eq!(session["turn_detection"], serde_json::json!({}));
        assert_eq!(
            session["context_bias"],
            serde_json::json!(["Voxtral", "Université Joseph Ki-Zerbo"])
        );
        assert_eq!(session["language"], "fr");

        // As Mistral answered on 21 October 2026: "Model '…-2602' does not support turn
        // detection." (and the same for context biasing), code 3051.
        config.model = "voxtral-mini-transcribe-realtime-2602".into();
        let session = &setup(config)["session"];
        assert!(session.get("turn_detection").is_none());
        assert!(session.get("context_bias").is_none());
        assert!(session.get("language").is_none());
    }

    #[test]
    fn spoken_language_codes_map_to_iso_639_1() {
        assert_eq!(language_code("fr"), Some("fr"));
        assert_eq!(language_code("jw"), Some("jv"));
        assert_eq!(language_code("haw"), None);
        assert_eq!(language_code("FR"), None);
        assert!(validate_spoken_language(None).is_ok());
        assert!(validate_spoken_language(Some("fr")).is_ok());
        assert!(validate_spoken_language(Some("jw")).is_ok());
        assert!(validate_spoken_language(Some("haw")).is_err());
    }

    #[test]
    fn transcription_done_reports_actual_audio_usage_cost() {
        let mut h = harness();
        let outcome = h.send(
            r#"{"type":"transcription.done","text":"Done.","usage":{"prompt_audio_seconds":30.0}}"#,
        );
        let usage = outcome.usage.expect("usage reported");
        assert_eq!(usage.audio_seconds, Some(30.0));
        assert!((usage.cost_usd - 0.004).abs() < 1e-9, "{usage:?}");

        let mut old = config("");
        old.model = "voxtral-mini-transcribe-realtime-2602".into();
        let mut h2 = Harness::new(old.into_client());
        let outcome2 = h2.send(
            r#"{"type":"transcription.done","text":"Done.","usage":{"prompt_audio_seconds":30.0}}"#,
        );
        let usage2 = outcome2.usage.expect("usage reported");
        assert!((usage2.cost_usd - 0.003).abs() < 1e-9, "{usage2:?}");
    }

    #[test]
    fn the_end_of_a_turn_finalizes_after_the_streaming_delay() {
        let mut h = harness();
        h.send(r#"{"type":"turn.start","time_s":0.0}"#);
        h.send(r#"{"type":"transcription.text.delta","text":"Ceci est en direct"}"#);
        for kind in ["turn.eager_end", "turn.resume"] {
            let outcome = h.send(&format!(r#"{{"type":"{kind}","time_s":4.72}}"#));
            assert_eq!(outcome.signal, Signal::None, "{kind}");
        }
        let outcome = h.send(r#"{"type":"turn.end","time_s":5.28,"end_reason":"threshold"}"#);
        assert_eq!(outcome.caption, CaptionUpdate::None);
        assert_eq!(
            outcome.signal,
            Signal::EndOfTurn(Duration::from_millis(480))
        );
        // The turn's last word, after its end (seen live on 21 October 2026).
        h.send(r#"{"type":"transcription.text.delta","text":"."}"#);
        h.finalize_idle();
        assert_eq!(
            h.captions.last(),
            Some(&Emitted::final_(0, "Ceci est en direct.", ""))
        );
    }

    /// Seen live on 21 October 2026: text stalls for over a second inside a sentence ("Une |
    /// oratrice", "Utilisez cet | enregistrement"), long enough for the idle boundary to cut it.
    #[test]
    fn a_sentence_stays_open_while_the_speaker_is_mid_turn() {
        let mut h = harness();
        let open = |h: &Harness<MistralClient>| h.proto.keeps_turn_open(&h.acc);
        h.send(r#"{"type":"transcription.text.delta","text":" Une"}"#);
        assert!(!open(&h), "no turn detection, nothing held");

        h.send(r#"{"type":"turn.start","time_s":5.44}"#);
        assert!(open(&h));
        h.send(r#"{"type":"transcription.text.delta","text":" oratrice s'adresse au public."}"#);
        assert!(!open(&h), "a finished sentence closes at the boundary");
        h.send(r#"{"type":"transcription.text.delta","text":" Utilisez cet"}"#);
        assert!(open(&h));
        h.send(r#"{"type":"turn.eager_end","time_s":20.1}"#);
        assert!(!open(&h), "the speaker has probably finished");
        h.send(r#"{"type":"turn.resume","time_s":20.2}"#);
        assert!(open(&h));
        h.send(r#"{"type":"turn.end","time_s":20.9,"end_reason":"timeout"}"#);
        assert!(!open(&h));

        h.send(r#"{"type":"turn.start","time_s":21.0}"#);
        h.send(r#"{"type":"session.created"}"#);
        assert!(!open(&h), "a new session starts with no turn");
    }

    /// `MAX_HOLD` closes a line turn detection still calls mid-turn. Nothing of it is left to
    /// hold, so a Pause or Stop in a quiet room closes at once (the drain is skipped when the
    /// turn is empty and nothing holds it open) instead of waiting out the close timeout.
    #[test]
    fn a_forced_close_leaves_nothing_for_a_pause_to_wait_for() {
        let mut h = harness();
        let open = |h: &Harness<MistralClient>| h.proto.keeps_turn_open(&h.acc);
        h.send(r#"{"type":"turn.start","time_s":1.0}"#);
        h.send(r#"{"type":"transcription.text.delta","text":"Utilisez cet"}"#);
        assert!(open(&h));
        // The runner's hold ran out, with the speaker still mid-turn.
        h.finalize_idle();
        assert_eq!(
            h.captions.last(),
            Some(&Emitted::final_(0, "Utilisez cet", ""))
        );
        assert!(!open(&h), "an empty turn holds nothing open");
        // Its words resume: the new line is held again.
        h.send(r#"{"type":"transcription.text.delta","text":" enregistrement"}"#);
        assert!(open(&h));
    }

    #[test]
    fn the_handshake_authenticates_with_a_bearer_header() {
        let request = config("mistral-test")
            .into_client()
            .connect_request()
            .unwrap();
        assert_eq!(
            handshake(request),
            "wss://api.mistral.ai/v1/audio/transcriptions/realtime?model=voxtral-mini-transcribe-realtime-3-1\n\
             GET /v1/audio/transcriptions/realtime?model=voxtral-mini-transcribe-realtime-3-1 HTTP/1.1\r\n\
             Host: api.mistral.ai\r\n\
             Connection: Upgrade\r\n\
             Upgrade: websocket\r\n\
             Sec-WebSocket-Version: 13\r\n\
             Sec-WebSocket-Key: <key>\r\n\
             authorization: Bearer mistral-test\r\n\
             \r\n"
        );
    }

    /// The operator reads these as the reconnecting status's detail.
    #[test]
    fn a_request_that_cannot_be_built_says_which_part_failed() {
        let error = config("bad\nkey")
            .into_client()
            .connect_request()
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            "Mistral API key is not a valid header value"
        );
        let mut config = config("mistral-test");
        config.host = "not a host".to_string();
        let error = config.into_client().connect_request().unwrap_err();
        assert_eq!(error.to_string(), "failed to build Mistral request");
    }

    /// The words flushed go on as deltas, so the line they are on stays open.
    #[test]
    fn a_flush_done_leaves_the_turn_and_the_session_as_they_are() {
        let mut h = harness();
        h.send(r#"{"type":"turn.start"}"#);
        h.send(r#"{"type":"transcription.text.delta","text":"Bonjour à"}"#);
        let outcome = h.send(r#"{"type":"transcription.flush_done"}"#);
        assert_eq!(outcome.caption, CaptionUpdate::None);
        assert_eq!(outcome.signal, Signal::None);
        assert!(matches!(outcome.control, MessageControl::Continue));
        assert!(h.proto.keeps_turn_open(&h.acc));
        assert!(!h.proto.drain_complete(&outcome));
        assert_eq!(h.captions, [Emitted::interim(0, "Bonjour à", "")]);
    }

    /// 3.0 stays reachable through `MISTRAL_TRANSCRIBE_MODEL`, set up as 3.1 is.
    #[test]
    fn realtime_3_0_is_set_up_as_3_1_is() {
        let setup = |model: &str| {
            let mut config = config("");
            config.model = model.into();
            config.context_bias = vec!["IWAC".into()];
            config.language = Some("fr".into());
            config.into_client().setup_json().unwrap().unwrap()
        };
        let current = setup(DEFAULT_MISTRAL_MODEL);
        assert!(current.contains("turn_detection"), "{current}");
        assert_eq!(setup("voxtral-mini-transcribe-realtime-3-0"), current);
    }

    /// System audio delivers nothing while nothing plays, and Mistral ends a session after 30
    /// seconds of that.
    #[test]
    fn a_quiet_source_is_kept_open_with_silence() {
        assert_eq!(
            MistralClient::audio_frame(&[0, 0]),
            r#"{"type":"input_audio.append","audio":"AAA="}"#
        );
        let keepalive = config("").into_client().keepalive().unwrap();
        assert!(keepalive.after < Duration::from_secs(30));
        assert_eq!(keepalive.silence.pcm_le.len(), 3_200);
        assert!(keepalive.silence.pcm_le.iter().all(|&byte| byte == 0));
    }

    #[test]
    fn deltas_are_interim_activity() {
        let mut h = harness();
        let outcome = h.send(r#"{"type":"transcription.text.delta","text":"Hello "}"#);
        assert_eq!(outcome.caption, CaptionUpdate::Interim);
        assert_eq!(outcome.signal, Signal::TranscriptActivity);
        h.send(r#"{"type":"transcription.text.delta","text":""}"#);
        h.send(r#"{"type":"transcription.text.delta","text":"world"}"#);
        assert_eq!(
            h.captions,
            [
                Emitted::interim(0, "Hello ", ""),
                Emitted::interim(0, "Hello world", ""),
            ]
        );
    }

    /// `done` repeats the whole session. After deltas, idle finalization has already
    /// committed those turns, so replaying `done.text` would print every line twice.
    #[test]
    fn done_after_deltas_does_not_replay_the_session() {
        let mut h = harness();
        h.send(r#"{"type":"transcription.text.delta","text":"First line."}"#);
        h.finalize_idle();
        let outcome = h.send(r#"{"type":"transcription.done","text":"First line."}"#);
        assert!(matches!(outcome.control, MessageControl::Closed));
        assert_eq!(
            h.captions,
            [
                Emitted::interim(0, "First line.", ""),
                Emitted::final_(0, "First line.", ""),
            ]
        );
    }

    #[test]
    fn done_without_deltas_supplies_the_whole_transcript() {
        let mut h = harness();
        h.send(r#"{"type":"session.created"}"#);
        h.send(r#"{"type":"transcription.done","text":"Only the summary."}"#);
        assert_eq!(h.captions, [Emitted::final_(0, "Only the summary.", "")]);
    }

    #[test]
    fn a_new_session_forgets_earlier_deltas() {
        let mut h = harness();
        assert!(h.proto.wait_for_setup_complete());
        assert_eq!(h.send(r#"{"type":"session.created"}"#).signal, Signal::None);
        h.send(r#"{"type":"transcription.text.delta","text":"Before reconnect"}"#);
        h.finalize_idle();
        assert_eq!(
            h.send(r#"{"type":"session.updated"}"#).signal,
            Signal::SetupComplete
        );
        h.send(r#"{"type":"transcription.done","text":"After reconnect"}"#);
        assert_eq!(
            h.captions.last(),
            Some(&Emitted::final_(1, "After reconnect", ""))
        );
    }

    #[test]
    fn transient_errors_reconnect_and_the_rest_stop_the_source() {
        let mut h = harness();
        for (error, reconnects) in [
            (r#"{"message":"Internal server error","code":500}"#, true),
            (r#"{"message":"Service unavailable","code":503}"#, true),
            (r#"{"message":"Rate limit exceeded","code":429}"#, true),
            (
                r#"{"message":{"type":"server_error","detail":"retry"},"code":3000}"#,
                true,
            ),
            // As Mistral sent it on 7 October 2026, mid-session.
            (
                concat!(
                    r#"{"code":3803,"message":"gRPC connection error: <AioRpcError of RPC that "#,
                    r#"terminated with:\n\tstatus = StatusCode.UNAVAILABLE\n\tdetails = \"failed "#,
                    r#"to connect to all addresses; last error: UNAVAILABLE: "#,
                    r#"ipv4:10.235.138.223:50052: recvmsg:Connection reset by peer\"\n\t"#,
                    r#"debug_error_string = \"UNKNOWN:Error received from peer {grpc_status:14, "#,
                    r#"grpc_message:\"failed to connect to all addresses; last error: "#,
                    r#"UNAVAILABLE: ipv4:10.235.138.223:50052: recvmsg:Connection reset by "#,
                    r#"peer\"}\"\n>"}"#
                ),
                true,
            ),
            // As Mistral sent it on 11 November 2026, during a live stream.
            (
                r#"{"code":3804,"message":"Timeout waiting for response from streaming transcription."}"#,
                true,
            ),
            // Both as Mistral sent them on 17 November 2026, with both sources in a meeting.
            (
                r#"{"code":3401,"message":"No new audio received for 30s: the client was idle."}"#,
                true,
            ),
            (
                concat!(
                    r#"{"code":3800,"message":"gRPC streaming transcription error: <AioRpcError "#,
                    r#"of RPC that terminated with:\n\tstatus = StatusCode.UNKNOWN\n\tdetails = "#,
                    r#"\"Unexpected <class 'vllm.v1.engine.exceptions.EngineDeadError'>: EngineCore "#,
                    r#"encountered an issue. See stack trace (above) for the root cause.\"\n\t"#,
                    r#"debug_error_string = \"UNKNOWN:Error received from peer "#,
                    r#"ipv4:10.235.232.9:50052 {grpc_message:\"Unexpected <class "#,
                    r#"\\'vllm.v1.engine.exceptions.EngineDeadError\\'>: EngineCore encountered an "#,
                    r#"issue. See stack trace (above) for the root cause.\", grpc_status:2}\"\n>"}"#
                ),
                true,
            ),
            (
                r#"{"message":"Model voxtral-mini-transcribe is unavailable for this key","code":3001}"#,
                false,
            ),
            // Session configuration errors, as Mistral documents them for Realtime 3.
            (
                r#"{"message":"Session fields cannot be changed after audio has started.","code":3051}"#,
                false,
            ),
            (
                r#"{"message":"target_streaming_delay_ms must be one of the trained values: ['80-1200', '2400'] (got 1300).","code":3051}"#,
                false,
            ),
            (r#"{"message":"Monthly quota exceeded","code":429}"#, false),
            (r#"{"message":"Unauthorized","code":401}"#, false),
            (r#"{"message":"Forbidden","code":403}"#, false),
            (
                r#"{"message":"Invalid model: voxtral-unknown","code":400}"#,
                false,
            ),
            (
                r#"{"message":{"detail":"something new"},"code":3001}"#,
                false,
            ),
            (r#"{"message":"invalid key"}"#, false),
        ] {
            let frame = format!(r#"{{"type":"error","error":{error}}}"#);
            let control = h.send(&frame).control;
            assert_eq!(
                matches!(control, MessageControl::Reconnect(_)),
                reconnects,
                "{error} -> {control:?}"
            );
            if !reconnects {
                assert!(matches!(control, MessageControl::Fatal(_)), "{error}");
            }
        }
        assert!(matches!(
            h.send(r#"{"type":"error"}"#).control,
            MessageControl::Fatal(_)
        ));
    }

    /// A context-window overflow during setup means `context_bias` itself is too large (fatal);
    /// mid-session it means a long meeting filled Realtime 3's 65,536-token window (handover).
    #[test]
    fn context_window_overflow_is_fatal_during_setup_and_hands_over_mid_session() {
        let mut h = harness();
        let overflow = r#"{"type":"error","error":{"code":400,"message":"Maximum context length of 65536 tokens exceeded."}}"#;
        // Before `session.updated`: fatal.
        h.send(r#"{"type":"session.created"}"#);
        assert!(matches!(h.send(overflow).control, MessageControl::Fatal(_)));

        // After `session.updated`: planned handover to a fresh session.
        h.send(r#"{"type":"session.updated"}"#);
        assert!(matches!(
            h.send(overflow).control,
            MessageControl::Handover { time_left: None }
        ));

        // A limit that a fresh session would meet again stays fatal even mid-session.
        for word in FATAL_WORDING {
            let message = format!("Monthly token limit: {word}");
            let error =
                format!(r#"{{"type":"error","error":{{"code":429,"message":"{message}"}}}}"#);
            let control = h.send(&error).control;
            assert!(
                matches!(control, MessageControl::Fatal(_)),
                "{word}: {control:?}"
            );
        }

        // A fresh session resets `setup_done` so setup-time overflow is fatal again.
        h.send(r#"{"type":"session.created"}"#);
        assert!(matches!(h.send(overflow).control, MessageControl::Fatal(_)));
    }

    /// Records what `run_session` reports, with when, for the live check below.
    struct Live(std::sync::mpsc::Sender<(std::time::Instant, String, bool)>);

    impl crate::realtime::Events for Live {
        fn caption(&self, caption: crate::types::Caption<'_>) {
            let event = (
                std::time::Instant::now(),
                caption.text.to_string(),
                caption.final_,
            );
            let _ = self.0.send(event);
        }

        fn status(&self, update: crate::types::StatusUpdate) {
            if let Some(error) = update.message {
                let detail = format!("{:?}: {}", update.state, error.detail.unwrap_or_default());
                let _ = self.0.send((std::time::Instant::now(), detail, false));
            }
        }
    }

    /// The French recording through the real runner, with Realtime 3 accepting turn detection
    /// and a glossary. Its text stalls mid-sentence for longer than the idle boundary, yet every
    /// caption must close on a whole sentence; and the first sentence, the one followed by a
    /// detected end of turn, sooner than the idle boundary would close it.
    #[tokio::test]
    #[ignore = "streams the bundled fixture to Mistral and bills the key; run with --ignored"]
    async fn realtime_3_closes_a_sentence_at_its_detected_end() {
        use crate::audio::fixture::load_fixture;
        use crate::audio::{AudioChunk, chunk_samples, resample::f32_to_pcm16_le};

        let _ = dotenvy::dotenv();
        let mut config = config(
            &std::env::var("MISTRAL_API_KEY")
                .expect("set MISTRAL_API_KEY, or copy .env.example to .env at the repo root"),
        );
        config.context_bias = vec!["Voxtral".into(), "sous-titres".into()];
        let samples = load_fixture(std::path::Path::new("resources/fixtures/rehearsal-fr.wav"))
            .expect("the bundled rehearsal fixture should load");

        let (events, recorded) = std::sync::mpsc::channel();
        let (audio, audio_rx) = tokio::sync::mpsc::channel(5);
        let (_pause, pause_rx) = tokio::sync::watch::channel(false);
        let cancel = tokio_util::sync::CancellationToken::new();
        let session = tokio::spawn(crate::realtime::run_session(
            Live(events),
            config.into_client(),
            audio_rx,
            cancel.clone(),
            crate::timing::SessionClock::start(),
            pause_rx,
            crate::realtime::Track::default(),
        ));
        // At the pace of speech: a recording sent at once is not what a room sounds like.
        for chunk in samples.chunks(chunk_samples(16_000)) {
            let mut pcm_le = Vec::new();
            f32_to_pcm16_le(chunk, &mut pcm_le);
            audio.send(AudioChunk { pcm_le }).await.unwrap();
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        cancel.cancel();
        session.await.unwrap();

        let events: Vec<_> = recorded.try_iter().collect();
        let finals: Vec<_> = events.iter().filter(|(_, _, final_)| *final_).collect();
        for (at, text, _) in &finals {
            println!("{:>12?} {text}", at.duration_since(events[0].0));
        }
        assert!(
            finals.len() >= 2,
            "expected the first sentence as a caption of its own: {events:#?}"
        );
        for (_, text, _) in &finals {
            assert!(ends_sentence(text), "cut mid-sentence: {text}");
        }
        let (closed, first, _) = finals[0];
        assert!(first.contains("en direct"), "{first}");
        let (spoken, _, _) = events
            .iter()
            .rfind(|(at, text, final_)| !final_ && at < closed && text == first)
            .expect("the sentence was shown before it was closed");
        let after = closed.duration_since(*spoken);
        println!("closed {after:?} after its last word");
        assert!(
            after < FINALIZE_AFTER,
            "closed by the idle boundary instead"
        );
    }
}
