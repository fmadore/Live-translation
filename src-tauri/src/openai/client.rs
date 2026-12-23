//! OpenAI Realtime *translations* protocol: connection details and event handling for the
//! shared realtime session runner (`crate::realtime`). Streams 24 kHz PCM chunks and turns
//! the transcript-delta stream into caption events.
//!
//! Two things differ from Gemini: authentication is an `Authorization: Bearer` header (not
//! a query param), and the translate stream has **no turn-complete event** — so a caption
//! is finalized after a short idle gap with no new translated text (`FINALIZE_AFTER`, run
//! by the shared runner's idle timer). See `docs/openai-realtime-api.md`.

use std::time::Duration;

use anyhow::Result;
use tokio_tungstenite::tungstenite::handshake::client::Request;

use super::protocol::{NoiseReduction, ServerEvent, SessionUpdate};
use crate::realtime::{
    CaptionUpdate, Keepalive, MessageControl, MessageOutcome, RealtimeProtocol, TurnAccumulator,
    bearer_request, idle_keepalive_at, parse_or_log, provider_error, ws_url,
};
use crate::types::Origin;

/// Dedicated speech-to-speech translate model (captions come from its transcript sidecar).
pub const DEFAULT_OPENAI_TRANSLATE_MODEL: &str = "gpt-realtime-translate";
/// Streaming STT model used for the source-language transcription (operator monitor).
pub const DEFAULT_OPENAI_TRANSCRIBE_MODEL: &str = "gpt-realtime-whisper";
pub const DEFAULT_OPENAI_HOST: &str = "api.openai.com";

/// Input sample rate OpenAI's Realtime translation endpoint requires.
const SAMPLE_RATE_HZ: u32 = 24_000;
/// OpenAI's translation engine consumes 200 ms frames; silence keepalives and flushes align to it.
const ENGINE_FRAME_MS: usize = 200;
const ENGINE_FRAME_BYTES: usize = SAMPLE_RATE_HZ as usize * ENGINE_FRAME_MS / 1_000 * 2;
/// Periodic 200 ms silence frame when a system source sends no packets while quiet (~0.67% of
/// continuous audio).
const KEEPALIVE_AFTER: Duration = Duration::from_secs(30);
/// After live audio stops arriving (Windows event-driven WASAPI loopback on silence), flush
/// trailing audio through the 200 ms engine frame and supply a brief pause so resumed speech is
/// not treated as contiguous with the previous utterance.
const SILENCE_FLUSH_AFTER: Duration = Duration::from_millis(500);
/// Three 200 ms frames (600 ms of silence): pushes any odd 100 ms speech tail through a full
/// frame and gives the model half a second of silence between phrases.
const SILENCE_FLUSH_FRAMES: usize = 3;

/// The translate stream has no turn lifecycle: finalize a caption once this much time
/// passes with no new transcript text.
const FINALIZE_AFTER: Duration = Duration::from_millis(900);

#[derive(Clone)]
pub struct OpenAiConfig {
    pub api_key: String,
    pub model: String,
    pub transcribe_model: String,
    pub host: String,
    pub target_language_code: String,
    pub origin: Origin,
}

impl OpenAiConfig {
    fn ws_url(&self) -> String {
        ws_url(
            &self.host,
            &format!("/v1/realtime/translations?model={}", self.model),
        )
    }
}

impl RealtimeProtocol for OpenAiConfig {
    const NAME: &'static str = "OpenAI";
    const AUDIO_FRAME: (&'static str, &'static str) = (
        r#"{"type":"session.input_audio_buffer.append","audio":""#,
        r#""}"#,
    );
    const APPENDS: bool = true;

    fn origin(&self) -> Origin {
        self.origin
    }

    fn connect_request(&self) -> Result<Request> {
        // OpenAI authenticates the WebSocket with an Authorization header, not a query param.
        bearer_request(Self::NAME, &self.ws_url(), &self.api_key)
    }

    fn setup_json(&self) -> Result<Option<String>> {
        let setup = SessionUpdate::translate(
            &self.target_language_code,
            &self.transcribe_model,
            NoiseReduction::for_origin(self.origin),
        );
        Ok(Some(serde_json::to_string(&setup)?))
    }

    fn keepalive(&self) -> Option<Keepalive> {
        Some(idle_keepalive_at(
            KEEPALIVE_AFTER,
            SAMPLE_RATE_HZ,
            ENGINE_FRAME_MS,
        ))
    }

    fn audio_idle_after(&self) -> Option<Duration> {
        Some(SILENCE_FLUSH_AFTER)
    }

    fn on_audio_idle(&mut self) -> Result<Vec<String>> {
        let frame = Self::audio_frame(&[0; ENGINE_FRAME_BYTES]);
        Ok(vec![frame; SILENCE_FLUSH_FRAMES])
    }

    fn wait_for_setup_complete(&self) -> bool {
        true
    }

    fn closing_json(&mut self) -> Result<Vec<String>> {
        Ok(vec![r#"{"type":"session.close"}"#.to_string()])
    }

    fn handle_message(&mut self, text: &str, acc: &mut TurnAccumulator) -> MessageOutcome {
        let Some(ev) = parse_or_log::<ServerEvent>(Self::NAME, text) else {
            return MessageOutcome::default();
        };

        // Its `error` object carries a `type` (`invalid_request_error`, `server_error`, …) and
        // an optional `code`. `session_expired`, the 60-minute session cap, arrives as an
        // `invalid_request_error` but is a planned end, so it hands over like Gemini's
        // `goAway`: after a stable connection the runner reconnects at once and replays the
        // audio queued meanwhile. An exhausted quota is reported like a rate limit, but no
        // reconnect refills it, so it stays fatal.
        if let Some(error) = ev.error {
            return provider_error(self, Some("OpenAI realtime error"), &error);
        }

        let kind = ev.kind.as_str();

        if kind == "session.updated" {
            return MessageOutcome::setup_complete();
        }

        // The drain's end after `session.close`; mid-stream the runner moves to a new session.
        if kind == "session.closed" {
            return MessageOutcome::control(MessageControl::Closed);
        }

        if kind.ends_with("input_transcript.delta") {
            if let Some(t) = ev.payload() {
                acc.source.push_str(t);
                // Source transcription may lead translated output by a noticeable amount;
                // only target-text activity should start the caption-finalize timer.
                return MessageOutcome::caption(CaptionUpdate::Interim);
            }
        } else if kind.ends_with("output_transcript.delta") {
            if let Some(t) = ev.payload() {
                acc.text.push_str(t);
                return MessageOutcome::activity(CaptionUpdate::Interim);
            }
        } else if kind.ends_with("output_transcript.done")
            || kind.ends_with("output_transcript.completed")
        {
            // Some preview builds send an explicit completion; finalize immediately.
            if !acc.is_empty() {
                if acc.text.is_empty()
                    && let Some(t) = ev.transcript.as_deref()
                {
                    acc.text.push_str(t);
                }
                return MessageOutcome::caption(CaptionUpdate::Final);
            }
        }

        MessageOutcome::default()
    }

    fn finalize_after(&self) -> Option<Duration> {
        Some(FINALIZE_AFTER)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::realtime::Signal;
    use crate::realtime::test_support::{Emitted, Harness, handshake};

    fn config(api_key: &str) -> OpenAiConfig {
        OpenAiConfig {
            api_key: api_key.to_string(),
            model: DEFAULT_OPENAI_TRANSLATE_MODEL.to_string(),
            transcribe_model: DEFAULT_OPENAI_TRANSCRIBE_MODEL.to_string(),
            host: DEFAULT_OPENAI_HOST.to_string(),
            target_language_code: "en".to_string(),
            origin: Origin::System,
        }
    }

    fn harness() -> Harness<OpenAiConfig> {
        Harness::new(config(""))
    }

    #[test]
    fn the_handshake_authenticates_with_a_bearer_header() {
        let request = config("sk-test").connect_request().unwrap();
        assert_eq!(
            handshake(request),
            "wss://api.openai.com/v1/realtime/translations?model=gpt-realtime-translate\n\
             GET /v1/realtime/translations?model=gpt-realtime-translate HTTP/1.1\r\n\
             Host: api.openai.com\r\n\
             Connection: Upgrade\r\n\
             Upgrade: websocket\r\n\
             Sec-WebSocket-Version: 13\r\n\
             Sec-WebSocket-Key: <key>\r\n\
             authorization: Bearer sk-test\r\n\
             \r\n"
        );
    }

    /// The operator reads these as the reconnecting status's detail.
    #[test]
    fn a_request_that_cannot_be_built_says_which_part_failed() {
        let error = config("sk-\ntest").connect_request().unwrap_err();
        assert_eq!(
            error.to_string(),
            "OpenAI API key is not a valid header value"
        );
        let mut config = config("sk-test");
        config.host = "not a host".to_string();
        let error = config.connect_request().unwrap_err();
        assert_eq!(error.to_string(), "failed to build OpenAI request");
    }

    #[test]
    fn only_translated_text_restarts_the_finalize_timer() {
        let mut h = harness();
        let source = h.send(r#"{"type":"session.input_transcript.delta","delta":"Bonjour"}"#);
        assert_eq!(source.caption, CaptionUpdate::Interim);
        assert_eq!(source.signal, Signal::None);

        let target = h.send(r#"{"type":"session.output_transcript.delta","delta":"Hello"}"#);
        assert_eq!(target.caption, CaptionUpdate::Interim);
        assert_eq!(target.signal, Signal::TranscriptActivity);

        assert_eq!(
            h.captions,
            [
                Emitted::interim(0, "", "Bonjour"),
                Emitted::interim(0, "Hello", "Bonjour"),
            ]
        );
    }

    #[test]
    fn an_explicit_done_finalizes_and_fills_a_missing_translation() {
        let mut h = harness();
        h.send(r#"{"type":"session.input_transcript.delta","delta":"Merci"}"#);
        h.send(r#"{"type":"session.output_transcript.done","transcript":"Thank you"}"#);
        h.send(r#"{"type":"session.output_transcript.delta","delta":"Next"}"#);
        assert_eq!(
            h.captions,
            [
                Emitted::interim(0, "", "Merci"),
                Emitted::final_(0, "Thank you", "Merci"),
                Emitted::interim(1, "Next", ""),
            ]
        );
    }

    #[test]
    fn done_keeps_streamed_text_and_ignores_an_empty_turn() {
        let mut h = harness();
        h.send(r#"{"type":"session.output_transcript.done","transcript":"stray"}"#);
        assert!(h.captions.is_empty(), "nothing to finalize yet");

        h.send(r#"{"type":"session.output_transcript.delta","delta":"Streamed"}"#);
        h.send(r#"{"type":"session.output_transcript.completed","transcript":"Different"}"#);
        assert_eq!(h.captions[1], Emitted::final_(0, "Streamed", ""));
    }

    #[test]
    fn session_closed_ends_the_session_and_unclassified_errors_are_fatal() {
        let mut h = harness();
        assert!(h.proto.wait_for_setup_complete());
        assert_eq!(h.send(r#"{"type":"session.created"}"#).signal, Signal::None);
        assert_eq!(
            h.send(r#"{"type":"session.updated"}"#).signal,
            Signal::SetupComplete
        );
        assert!(matches!(
            h.send(r#"{"type":"session.closed"}"#).control,
            MessageControl::Closed
        ));
        assert!(matches!(
            h.send(r#"{"type":"error","error":{"message":"quota"}}"#)
                .control,
            MessageControl::Fatal(_)
        ));
    }

    #[test]
    fn the_session_cap_hands_over_transient_errors_reconnect_and_the_rest_are_fatal() {
        let mut h = harness();
        for (error, expected) in [
            (
                r#"{"type":"invalid_request_error","code":"session_expired","message":"Your session hit the maximum duration of 60 minutes."}"#,
                "handover",
            ),
            (
                r#"{"type":"server_error","message":"The server had an error"}"#,
                "reconnect",
            ),
            (
                r#"{"type":"rate_limit_error","code":"rate_limit_exceeded"}"#,
                "reconnect",
            ),
            (
                r#"{"type":"server_error","code":"overloaded"}"#,
                "reconnect",
            ),
            (
                r#"{"type":"insufficient_quota","code":"insufficient_quota"}"#,
                "fatal",
            ),
            (
                r#"{"type":"rate_limit_error","code":"insufficient_quota"}"#,
                "fatal",
            ),
            (
                r#"{"type":"invalid_request_error","code":"invalid_api_key"}"#,
                "fatal",
            ),
            (r#"{"type":"authentication_error"}"#, "fatal"),
            (r#"{"type":"permission_error"}"#, "fatal"),
            (
                r#"{"type":"invalid_request_error","code":"model_not_found"}"#,
                "fatal",
            ),
            (
                r#"{"type":"invalid_request_error","code":"invalid_value","param":"session.audio.output.language"}"#,
                "fatal",
            ),
            (r#"{"type":"something_new"}"#, "fatal"),
            (r#""a bare string""#, "fatal"),
        ] {
            let frame = format!(r#"{{"type":"error","error":{error}}}"#);
            let control = h.send(&frame).control;
            let got = match control {
                MessageControl::Handover { .. } => "handover",
                MessageControl::Reconnect(_) => "reconnect",
                MessageControl::Fatal(_) => "fatal",
                _ => "other",
            };
            assert_eq!(got, expected, "{error}");
        }
        assert!(h.captions.is_empty());
    }

    /// On Windows WASAPI loopback, silence produces no packets. A 200 ms silence keepalive and a
    /// three-frame (600 ms) post-speech flush keep the 24 kHz stream aligned to OpenAI's 200 ms
    /// engine frames and separate utterances across quiet spells.
    #[test]
    fn a_quiet_source_flushes_trailing_audio_and_sends_24khz_silence_keepalives() {
        use base64::Engine;

        let mut proto = config("");
        let keepalive = proto.keepalive().expect("translate keepalive");
        assert_eq!(keepalive.after, Duration::from_secs(30));
        assert_eq!(keepalive.silence.pcm_le.len(), 9_600);
        assert!(keepalive.silence.pcm_le.iter().all(|&b| b == 0));

        assert_eq!(proto.audio_idle_after(), Some(Duration::from_millis(500)));
        let frames = proto.on_audio_idle().unwrap();
        assert_eq!(frames.len(), 3);
        for frame in frames {
            let value: serde_json::Value = serde_json::from_str(&frame).unwrap();
            assert_eq!(value["type"], "session.input_audio_buffer.append");
            let pcm = base64::engine::general_purpose::STANDARD
                .decode(value["audio"].as_str().unwrap())
                .unwrap();
            assert_eq!(pcm.len(), 9_600);
            assert!(pcm.iter().all(|&b| b == 0));
        }
    }
}
