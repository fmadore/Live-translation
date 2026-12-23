//! Gemini Live protocol: connection details and server-message handling for the shared
//! realtime session runner (`crate::realtime`). Sends 16 kHz PCM chunks and turns the
//! returned transcriptions into caption events.

use std::time::Duration;

use anyhow::Result;
use tokio_tungstenite::tungstenite::handshake::client::Request;

use super::protocol::{AUDIO_FRAME, AUDIO_STREAM_END, ServerMessage, SetupMessage};
use super::{AUDIO_PAUSED_AFTER, gemini_keepalive, gemini_request};
use crate::realtime::{
    CaptionUpdate, Keepalive, MessageOutcome, RealtimeProtocol, TurnAccumulator, ends_sentence,
    parse_or_log,
};
use crate::types::Origin;

/// Dedicated speech-to-speech translate model; audio output is discarded after its
/// transcription sidecar is extracted.
pub const DEFAULT_TRANSLATE_MODEL: &str = "gemini-4-live-translate";
pub const DEFAULT_HOST: &str = "generativelanguage.googleapis.com";

/// Safety-net idle boundary if speech stops without sentence punctuation. `gemini-4-live-translate`
/// streams continuous ~1 s translation deltas without emitting `turnComplete` during speech (live
/// probes, 11 December 2026), so 2.5 s clears normal 1.0–1.3 s mid-sentence delta gaps while still
/// finalizing an unpunctuated trailing phrase when a speaker pauses.
const FINALIZE_AFTER: Duration = Duration::from_millis(2_500);
/// How long after its last translated text a closing session is taken to have flushed: past the
/// 1.0–1.3 s between deltas, since the model sent no `turnComplete` after `audioStreamEnd` in
/// the same probes.
const DRAIN_QUIET_AFTER: Duration = Duration::from_millis(1_500);

#[derive(Clone)]
pub struct GeminiConfig {
    pub api_key: String,
    pub model: String,
    pub host: String,
    pub target_language_code: String,
    /// The session's names and terms, sent as `setup.systemInstruction`.
    pub glossary: Vec<String>,
    pub origin: Origin,
}

impl GeminiConfig {
    pub fn into_client(self) -> GeminiClient {
        GeminiClient {
            config: self,
            turn_complete: false,
        }
    }
}

pub struct GeminiClient {
    config: GeminiConfig,
    /// The last message was a `turnComplete`, which closes no caption when the turn is empty.
    turn_complete: bool,
}

impl RealtimeProtocol for GeminiClient {
    const NAME: &'static str = "Gemini";
    const AUDIO_FRAME: (&'static str, &'static str) = AUDIO_FRAME;
    const APPENDS: bool = true;

    fn origin(&self) -> Origin {
        self.config.origin
    }

    fn connect_request(&self) -> Result<Request> {
        gemini_request(Self::NAME, &self.config.host, &self.config.api_key)
    }

    fn setup_json(&self) -> Result<Option<String>> {
        let setup = SetupMessage::live_translate(
            &self.config.model,
            &self.config.target_language_code,
            &self.config.glossary,
        );
        Ok(Some(serde_json::to_string(&setup)?))
    }

    fn keepalive(&self) -> Option<Keepalive> {
        Some(gemini_keepalive())
    }

    fn audio_idle_after(&self) -> Option<Duration> {
        Some(AUDIO_PAUSED_AFTER)
    }

    fn on_audio_idle(&mut self) -> Result<Vec<String>> {
        Ok(vec![AUDIO_STREAM_END.to_string()])
    }

    fn wait_for_setup_complete(&self) -> bool {
        true
    }

    /// Without it, closing at once loses the translation of the last one to three seconds of
    /// speech on every Pause and Stop. Verified live against `gemini-4-live-translate` on 11
    /// December 2026 (`system_instruction_glossary_and_echo` and
    /// `continuous_speech_turn_boundaries` sent `audioStreamEnd` cleanly at stream end); if a
    /// server ever rejects it, the runner ends the drain quietly and keeps the turn so far.
    fn closing_json(&mut self) -> Result<Vec<String>> {
        self.turn_complete = false;
        Ok(vec![AUDIO_STREAM_END.to_string()])
    }

    /// Not a final caption: every sentence closes one, and ending on the first lost the rest.
    fn drain_complete(&self, _outcome: &MessageOutcome) -> bool {
        self.turn_complete
    }

    fn drain_quiet_after(&self) -> Option<Duration> {
        Some(DRAIN_QUIET_AFTER)
    }

    fn handle_message(&mut self, text: &str, acc: &mut TurnAccumulator) -> MessageOutcome {
        self.turn_complete = false;
        let Some(msg) = parse_or_log::<ServerMessage>(Self::NAME, text) else {
            return MessageOutcome::default();
        };

        if let Some(outcome) = msg.control(self, "Gemini realtime error") {
            return outcome;
        }
        let Some(content) = msg.server_content else {
            return MessageOutcome::default();
        };

        // Source text (operator monitor) comes from the input transcription; the
        // translated text from the output-audio transcription sidecar.
        if let Some(t) = &content.input_transcription {
            acc.source.push_str(&t.text);
        }
        let translated_delta = content
            .output_transcription
            .as_ref()
            .map(|t| t.text.as_str());
        let got_translation = translated_delta.is_some_and(|s| !s.is_empty());
        if let Some(delta) = translated_delta {
            acc.text.push_str(delta);
        }

        // Emit whenever we have new text, or to mark the turn final.
        // Confirmed live (11 Dec 2026): `gemini-4-live-translate` operates as a continuous
        // interpreter emitting ~1 s translation deltas without `turnComplete` frames, so close the
        // turn whenever a translation delta completes a sentence (as Qwen does) and rely on
        // `FINALIZE_AFTER` for unpunctuated pauses, while still honouring `turnComplete` if sent.
        self.turn_complete = content.turn_complete.unwrap_or(false);
        if self.turn_complete {
            if acc.is_empty() {
                MessageOutcome::default()
            } else {
                MessageOutcome::caption(CaptionUpdate::Final)
            }
        } else if got_translation && ends_sentence(&acc.text) {
            MessageOutcome::caption(CaptionUpdate::Final)
        } else if got_translation {
            MessageOutcome::activity(CaptionUpdate::Interim)
        } else if content.input_transcription.is_some() {
            MessageOutcome::caption(CaptionUpdate::Interim)
        } else {
            MessageOutcome::default()
        }
    }

    fn finalize_after(&self) -> Option<Duration> {
        Some(FINALIZE_AFTER)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::realtime::test_support::{Emitted, Harness, handshake};
    use crate::realtime::{MessageControl, Signal};

    fn config(api_key: &str) -> GeminiConfig {
        GeminiConfig {
            api_key: api_key.to_string(),
            model: DEFAULT_TRANSLATE_MODEL.to_string(),
            host: DEFAULT_HOST.to_string(),
            target_language_code: "fr".to_string(),
            glossary: Vec::new(),
            origin: Origin::Microphone,
        }
    }

    fn harness() -> Harness<GeminiClient> {
        Harness::new(config("").into_client())
    }

    /// The Live API takes its key as a query parameter; the model goes in the setup message.
    #[test]
    fn the_handshake_carries_the_key_in_the_query() {
        let request = config("gemini-test")
            .into_client()
            .connect_request()
            .unwrap();
        assert_eq!(
            handshake(request),
            "wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent?key=gemini-test\n\
             GET /ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent?key=gemini-test HTTP/1.1\r\n\
             Host: generativelanguage.googleapis.com\r\n\
             Connection: Upgrade\r\n\
             Upgrade: websocket\r\n\
             Sec-WebSocket-Version: 13\r\n\
             Sec-WebSocket-Key: <key>\r\n\
             \r\n"
        );
    }

    #[test]
    fn audio_goes_out_in_the_documented_frame() {
        assert_eq!(
            GeminiClient::audio_frame(&[0, 0]),
            r#"{"realtimeInput":{"audio":{"mimeType":"audio/pcm;rate=16000","data":"AAA="}}}"#
        );
    }

    /// The operator reads this as the reconnecting status's detail.
    #[test]
    fn a_request_that_cannot_be_built_names_the_provider() {
        let mut config = config("gemini-test");
        config.host = "not a host".to_string();
        let error = config.into_client().connect_request().unwrap_err();
        assert_eq!(error.to_string(), "failed to build Gemini request");
    }

    #[test]
    fn source_and_translation_accumulate_until_the_turn_completes() {
        let mut h = harness();
        h.send(r#"{"serverContent":{"inputTranscription":{"text":"Good "}}}"#);
        h.send(r#"{"serverContent":{"inputTranscription":{"text":"morning"},"outputTranscription":{"text":"Bonjour"}}}"#);
        h.send(r#"{"serverContent":{"turnComplete":true}}"#);
        h.send(r#"{"serverContent":{"outputTranscription":{"text":"Merci"}}}"#);
        assert_eq!(
            h.captions,
            [
                Emitted::interim(0, "", "Good "),
                Emitted::interim(0, "Bonjour", "Good morning"),
                Emitted::final_(0, "Bonjour", "Good morning"),
                Emitted::interim(1, "Merci", ""),
            ]
        );
    }

    #[test]
    fn an_empty_translation_delta_alone_emits_nothing() {
        let mut h = harness();
        h.send(r#"{"serverContent":{"outputTranscription":{"text":""}}}"#);
        h.send(r#"{"serverContent":{"modelTurn":{}}}"#);
        assert!(h.captions.is_empty());
    }

    #[test]
    fn closing_ends_the_audio_stream_and_the_drain_ends_on_turn_complete() {
        let mut h = harness();
        assert_eq!(h.proto.closing_json().unwrap(), [AUDIO_STREAM_END]);
        let interim = h.send(r#"{"serverContent":{"outputTranscription":{"text":"Merci"}}}"#);
        assert!(!h.proto.drain_complete(&interim));
        // The end of a sentence is not the end of the speech.
        let sentence = h.send(r#"{"serverContent":{"outputTranscription":{"text":" à tous."}}}"#);
        assert_eq!(sentence.caption, CaptionUpdate::Final);
        assert!(!h.proto.drain_complete(&sentence));
        let done = h.send(r#"{"serverContent":{"turnComplete":true}}"#);
        assert!(h.proto.drain_complete(&done));
        assert_eq!(done.caption, CaptionUpdate::None, "nothing was open");
        // The next close waits for one of its own.
        h.proto.closing_json().unwrap();
        assert!(!h.proto.drain_complete(&MessageOutcome::default()));
    }

    #[test]
    fn sentence_ending_translation_closes_the_turn_and_signals_idle_timer_on_interims() {
        let mut h = harness();
        assert_eq!(h.proto.finalize_after(), Some(FINALIZE_AFTER));

        // Source text alone emits an interim without arming the idle-finalize timer.
        let src = h.send(r#"{"serverContent":{"inputTranscription":{"text":"Bonjour."}}}"#);
        assert_eq!(src.signal, Signal::None);

        // Unfinished translation delta arms the idle-finalize timer.
        let mid = h.send(r#"{"serverContent":{"outputTranscription":{"text":"Hello"}}}"#);
        assert_eq!(mid.signal, Signal::TranscriptActivity);

        // Completing the sentence closes the turn immediately without waiting for `turnComplete`.
        let done = h.send(r#"{"serverContent":{"outputTranscription":{"text":" everyone."}}}"#);
        assert_eq!(done.caption, CaptionUpdate::Final);

        // A later bare `turnComplete` on an already-closed turn emits nothing.
        let bare = h.send(r#"{"serverContent":{"turnComplete":true}}"#);
        assert_eq!(bare.caption, CaptionUpdate::None);

        assert_eq!(
            h.captions,
            [
                Emitted::interim(0, "", "Bonjour."),
                Emitted::interim(0, "Hello", "Bonjour."),
                Emitted::final_(0, "Hello everyone.", "Bonjour."),
            ]
        );
    }

    #[test]
    fn setup_go_away_and_errors_steer_the_connection() {
        let mut h = harness();
        assert_eq!(
            h.send(r#"{"setupComplete":{}}"#).signal,
            Signal::SetupComplete
        );
        assert!(matches!(
            h.send(r#"{"goAway":{"timeLeft":"10s"}}"#).control,
            MessageControl::Handover { .. }
        ));
        assert!(matches!(
            h.send(r#"{"error":{"code":400,"message":"bad"}}"#).control,
            MessageControl::Fatal(_)
        ));
        assert!(h.captions.is_empty());
    }
}

#[cfg(test)]
mod live_probe {
    use std::time::Duration;

    use futures_util::{SinkExt, StreamExt};
    use tokio_tungstenite::connect_async;
    use tokio_tungstenite::tungstenite::Message;

    use super::*;
    use crate::audio::fixture::load_fixture;
    use crate::audio::{chunk_samples, resample::f32_to_pcm16_le};

    const RATE: u32 = 16_000;

    fn frame_json(message: &Message) -> Option<String> {
        match message {
            Message::Text(text) => Some(text.to_string()),
            Message::Binary(bytes) => String::from_utf8(bytes.to_vec()).ok(),
            _ => None,
        }
    }

    fn translate_config(target: &str, glossary: Vec<String>) -> GeminiConfig {
        let _ = dotenvy::dotenv();
        GeminiConfig {
            api_key: crate::secrets::resolve_api_key(crate::types::Provider::Gemini)
                .expect("save a Gemini key in the app, or set GEMINI_API_KEY"),
            model: DEFAULT_TRANSLATE_MODEL.to_string(),
            host: DEFAULT_HOST.to_string(),
            target_language_code: target.to_string(),
            glossary,
            origin: Origin::Microphone,
        }
    }

    async fn connect_with_setup(
        client: &GeminiClient,
        setup_json: String,
    ) -> Result<
        tokio_tungstenite::WebSocketStream<
            tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
        >,
        String,
    > {
        let (mut socket, _) = connect_async(client.connect_request().unwrap())
            .await
            .map_err(|e| format!("connect failed: {e}"))?;
        socket
            .send(Message::Text(setup_json.into()))
            .await
            .map_err(|e| format!("send setup failed: {e}"))?;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
        loop {
            let msg = tokio::time::timeout_at(deadline, socket.next())
                .await
                .map_err(|_| "timed out waiting for setupComplete".to_string())?
                .ok_or_else(|| "closed before setupComplete".to_string())?
                .map_err(|e| format!("ws error: {e}"))?;
            if let Message::Close(frame) = &msg {
                return Err(format!("closed: {frame:?}"));
            }
            if let Some(json) = frame_json(&msg) {
                let parsed: ServerMessage = serde_json::from_str(&json)
                    .map_err(|e| format!("unparsed setup reply: {e} :: {json}"))?;
                if let Some(err) = parsed.error {
                    return Err(format!("error: {err}"));
                }
                if parsed.setup_complete.is_some() {
                    return Ok(socket);
                }
            }
        }
    }

    /// Issue #348: verify `setup.systemInstruction` on `gemini-4-live-translate`:
    /// 1) setup-only acceptance for 100 and 1,000 glossary entries,
    /// 2) live FR->EN translation + EN->EN echo (`echoTargetLanguage: true`) with the production
    ///    100-term `setup_json()`, checking latency and clean translation/echo output.
    #[tokio::test]
    #[ignore = "streams fixtures to gemini-4-live-translate and bills the key; run with --ignored"]
    async fn system_instruction_glossary_and_echo() {
        // 1) Setup acceptance for 100 vs 1,000 entries (no audio billed).
        for count in [100usize, 1000usize] {
            let mut terms = vec![
                "IWAC".to_string(),
                "Université Joseph Ki-Zerbo".to_string(),
                "STIAS".to_string(),
            ];
            for i in terms.len()..count {
                terms.push(format!("Institute of African Studies {i}"));
            }
            let client = translate_config("en", terms).into_client();
            let setup = client.setup_json().unwrap().unwrap();
            let res = connect_with_setup(&client, setup).await;
            println!(
                "setup with {count} glossary terms: {:?}",
                res.as_ref().map(|_| "accepted")
            );
            if let Ok(mut sock) = res {
                let _ = sock.close(None).await;
            }
        }

        // 2) Live test: 100-term glossary through the production `setup_json()`, streaming
        //    French (translated to EN) + 3 s silence + English (echoed in EN).
        let mut terms = vec![
            "IWAC".to_string(),
            "Université Joseph Ki-Zerbo".to_string(),
            "STIAS".to_string(),
            "Bayreuth".to_string(),
        ];
        for i in terms.len()..100 {
            terms.push(format!("Colloquium Term {i}"));
        }
        let config = translate_config("en", terms);
        let client = config.clone().into_client();
        let setup = client.setup_json().unwrap().unwrap();
        let socket = connect_with_setup(&client, setup)
            .await
            .expect("100-term setup should be accepted");
        let (mut write, mut read) = socket.split();

        let fr = load_fixture(std::path::Path::new("resources/fixtures/rehearsal-fr.wav")).unwrap();
        let en = load_fixture(std::path::Path::new("resources/fixtures/rehearsal-en.wav")).unwrap();
        let silence = vec![0.0_f32; RATE as usize * 3];
        let stream = [&fr[..], &silence[..], &en[..]].concat();
        println!(
            "streaming {:.1}s (FR {:.1}s + 3s silence + EN {:.1}s) to {} with 100-term systemInstruction",
            stream.len() as f32 / RATE as f32,
            fr.len() as f32 / RATE as f32,
            en.len() as f32 / RATE as f32,
            config.model
        );

        let started = tokio::time::Instant::now();
        let sender = tokio::spawn(async move {
            let mut pcm = Vec::new();
            for chunk in stream.chunks(chunk_samples(RATE)) {
                pcm.clear();
                f32_to_pcm16_le(chunk, &mut pcm);
                let frame = GeminiClient::audio_frame(&pcm);
                if write.send(Message::Text(frame.into())).await.is_err() {
                    return (write, started.elapsed());
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            let end_sent = started.elapsed();
            let _ = write.send(Message::Text(AUDIO_STREAM_END.into())).await;
            (write, end_sent)
        });

        let deadline = started + Duration::from_secs(90);
        let mut first_out_at: Option<Duration> = None;
        let mut all_in = String::new();
        let mut all_out = String::new();
        let mut turn_completes = 0usize;
        let mut end_sent_at: Option<tokio::time::Instant> = None;

        while let Ok(Some(Ok(msg))) = tokio::time::timeout_at(deadline, read.next()).await {
            if let Message::Close(frame) = &msg {
                println!("{:>6.2}s CLOSE: {frame:?}", started.elapsed().as_secs_f32());
                break;
            }
            let Some(json) = frame_json(&msg) else {
                continue;
            };
            let parsed: ServerMessage =
                serde_json::from_str(&json).unwrap_or_else(|e| panic!("unparsed: {e} :: {json}"));
            assert!(parsed.error.is_none(), "provider error: {:?}", parsed.error);
            if let Some(content) = parsed.server_content {
                if let Some(t) = content.input_transcription {
                    all_in.push_str(&t.text);
                }
                if let Some(t) = content.output_transcription {
                    if !t.text.is_empty() && first_out_at.is_none() {
                        first_out_at = Some(started.elapsed());
                    }
                    all_out.push_str(&t.text);
                }
                if content.turn_complete.unwrap_or(false) {
                    turn_completes += 1;
                    if sender.is_finished() {
                        break;
                    }
                }
            }
            if sender.is_finished() {
                let since = *end_sent_at.get_or_insert_with(tokio::time::Instant::now);
                if since.elapsed() > Duration::from_secs(6) {
                    break;
                }
            }
        }
        let (_write, audio_end) = sender.await.unwrap();
        println!("IN:  {all_in}\nOUT: {all_out}");
        println!(
            "first output at {:?}, audioStreamEnd sent at {:.2}s, turnComplete frames: {turn_completes}",
            first_out_at,
            audio_end.as_secs_f32(),
        );
        assert!(
            all_out.contains("rehearsal") && all_out.contains("overlay"),
            "expected translated French and echoed English output; got: {all_out}"
        );
    }

    /// The readings of `usageMetadata`, to hold against the console's bill for the session
    /// (`docs/gemini-live-api.md`, "What the token counts mean").
    #[derive(Default)]
    struct TokenCounts {
        added_up: (u64, u64),
        last: (u64, u64),
        /// Every message's `promptTokensDetails`: the context it was answered from.
        context: u64,
    }

    impl TokenCounts {
        /// Print a message's counts, whole, beside the seconds of audio sent before it came.
        fn note(&mut self, json: &str, sent: f64) {
            let message: serde_json::Value = serde_json::from_str(json).unwrap();
            let Some(counts) = message.get("usageMetadata") else {
                return;
            };
            println!("{sent:>6.1}s sent, usageMetadata: {counts}");
            let count = |name: &str| counts[name].as_u64().unwrap_or_default();
            self.last = (count("promptTokenCount"), count("responseTokenCount"));
            self.added_up.0 += self.last.0;
            self.added_up.1 += self.last.1;
            self.context += counts["promptTokensDetails"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|part| part["tokenCount"].as_u64())
                .sum::<u64>();
        }

        fn sum_up(&self, sent: f64) {
            println!(
                "{sent:.1}s of audio is {:.0} tokens each way at Google's 25 a second",
                sent * 25.0
            );
            for (reading, (input, output)) in [
                ("every message added up", self.added_up),
                ("the last message alone", self.last),
                ("every context added up", (self.context, self.added_up.1)),
            ] {
                // The model's list prices, checked 23 December 2026.
                let usd = (input as f64 * 3.50 + output as f64 * 21.00) / 1_000_000.0;
                println!("{reading}: {input} tokens in, {output} out, ${usd:.4}");
            }
        }
    }

    /// Issue #281: check whether `gemini-4-live-translate` drops words at turn boundaries on
    /// continuous speech (the English rehearsal recording twice with no silence between,
    /// translating into French). Prints the token counts of every message as well.
    #[tokio::test]
    #[ignore = "streams ~42s of continuous English to gemini-4-live-translate and bills the key"]
    async fn continuous_speech_turn_boundaries() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};

        let config = translate_config("fr", Vec::new());
        let client = config.clone().into_client();
        let setup = client.setup_json().unwrap().unwrap();
        let socket = connect_with_setup(&client, setup)
            .await
            .expect("setup accepted");
        let (mut write, mut read) = socket.split();

        let en = load_fixture(std::path::Path::new("resources/fixtures/rehearsal-en.wav")).unwrap();
        let stream = [&en[..], &en[..]].concat();
        let samples_sent = Arc::new(AtomicUsize::new(0));
        let seconds_sent = {
            let samples = Arc::clone(&samples_sent);
            move || samples.load(Ordering::Relaxed) as f64 / f64::from(RATE)
        };
        let mut counts = TokenCounts::default();
        let started = tokio::time::Instant::now();
        let sender = tokio::spawn(async move {
            let mut pcm = Vec::new();
            for chunk in stream.chunks(chunk_samples(RATE)) {
                pcm.clear();
                f32_to_pcm16_le(chunk, &mut pcm);
                let frame = GeminiClient::audio_frame(&pcm);
                if write.send(Message::Text(frame.into())).await.is_err() {
                    return write;
                }
                samples_sent.fetch_add(chunk.len(), Ordering::Relaxed);
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            let _ = write.send(Message::Text(AUDIO_STREAM_END.into())).await;
            write
        });

        let deadline = started + Duration::from_secs(90);
        let mut turn_in = String::new();
        let mut turn_out = String::new();
        let mut drained_at: Option<tokio::time::Instant> = None;

        while let Ok(Some(Ok(msg))) = tokio::time::timeout_at(deadline, read.next()).await {
            let Some(json) = frame_json(&msg) else {
                continue;
            };
            let parsed: ServerMessage =
                serde_json::from_str(&json).unwrap_or_else(|e| panic!("unparsed: {e} :: {json}"));
            assert!(parsed.error.is_none(), "provider error: {:?}", parsed.error);
            counts.note(&json, seconds_sent());
            if let Some(content) = parsed.server_content {
                if let Some(t) = content.input_transcription {
                    turn_in.push_str(&t.text);
                }
                if let Some(t) = content.output_transcription {
                    turn_out.push_str(&t.text);
                }
                if content.turn_complete.unwrap_or(false) {
                    println!(
                        "{:>6.2}s TURN COMPLETE\n    IN:  {turn_in}\n    OUT: {turn_out}",
                        started.elapsed().as_secs_f32()
                    );
                    turn_in.clear();
                    turn_out.clear();
                    if sender.is_finished() {
                        break;
                    }
                }
            }
            if sender.is_finished() {
                let at = *drained_at.get_or_insert_with(tokio::time::Instant::now);
                if at.elapsed() > Duration::from_secs(6) {
                    break;
                }
            }
        }
        drop(sender.await.unwrap());
        if !turn_in.is_empty() || !turn_out.is_empty() {
            println!("TRAILING\n    IN:  {turn_in}\n    OUT: {turn_out}");
        }
        counts.sum_up(seconds_sent());
    }

    /// Run `GeminiConfig` through the real session runner (`crate::realtime::run_session`) on
    /// continuous English speech translated into French, verifying sentence-end closing and the
    /// idle timer produce multiple cleanly finalized captions without waiting for `turnComplete`.
    #[tokio::test]
    #[ignore = "streams ~21s of English to gemini-4-live-translate through run_session and bills the key"]
    async fn live_session_finalizes_continuous_sentences() {
        use crate::audio::AudioChunk;
        use crate::realtime::Events;
        use crate::types::{Caption, StatusUpdate};

        struct Recorded {
            at: std::time::Instant,
            turn_id: u64,
            text: String,
            source_text: String,
            is_final: bool,
        }
        struct Recorder(std::sync::mpsc::Sender<Recorded>);
        impl Events for Recorder {
            fn caption(&self, caption: Caption<'_>) {
                let _ = self.0.send(Recorded {
                    at: std::time::Instant::now(),
                    turn_id: caption.turn_id,
                    text: caption.text.to_string(),
                    source_text: caption.source_text.to_string(),
                    is_final: caption.final_,
                });
            }
            fn status(&self, _status: StatusUpdate) {}
        }

        let english = load_fixture(std::path::Path::new("resources/fixtures/rehearsal-en.wav"))
            .expect("the bundled rehearsal fixture should load");
        let client = translate_config("fr", Vec::new()).into_client();

        let (events, recorded) = std::sync::mpsc::channel();
        let (audio, audio_rx) = tokio::sync::mpsc::channel(5);
        let (_pause, pause_rx) = tokio::sync::watch::channel(false);
        let cancel = tokio_util::sync::CancellationToken::new();
        let session = tokio::spawn(crate::realtime::run_session(
            Recorder(events),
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
        for chunk in english.chunks(chunk_samples(RATE)) {
            let mut pcm_le = Vec::new();
            f32_to_pcm16_le(chunk, &mut pcm_le);
            audio.send(AudioChunk { pcm_le }).await.unwrap();
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        // Let the trailing sentence flush via sentence-end or the 2.5 s idle timer.
        tokio::time::sleep(Duration::from_secs(4)).await;
        cancel.cancel();
        session.await.unwrap();

        let finals: Vec<Recorded> = recorded
            .try_iter()
            .filter_map(|caption| {
                if caption.is_final && !caption.text.is_empty() {
                    println!(
                        "{:>5.1}s FINAL #{}: {}  [src: {}]",
                        caption.at.duration_since(started).as_secs_f32(),
                        caption.turn_id,
                        caption.text,
                        caption.source_text
                    );
                    Some(caption)
                } else {
                    None
                }
            })
            .collect();
        println!(
            "gemini-4-live-translate via run_session: {} finals",
            finals.len()
        );
        assert!(
            finals.len() >= 3,
            "expected multiple finalized sentences during continuous speech, got {}",
            finals.len()
        );
    }
}
