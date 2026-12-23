//! Gemini Live integration: WebSocket clients and wire protocol. Two models share the one
//! endpoint — Live Translate for translated captions, Transcribe Live for subtitles.

pub mod client;
pub mod protocol;
pub mod transcribe;

use std::time::Duration;

use anyhow::{Context, Result};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::handshake::client::Request;

use crate::realtime::{
    Keepalive, MessageControl, MessageOutcome, RealtimeProtocol, idle_keepalive_after,
    provider_error, ws_url,
};
use protocol::ServerMessage;

pub use client::{DEFAULT_HOST, DEFAULT_TRANSLATE_MODEL, GeminiConfig};
pub use transcribe::{DEFAULT_TRANSCRIBE_MODEL, GeminiTranscribeConfig};

/// Google's Live API closes the socket with 1008 after 120 seconds without client audio or
/// content (WebSocket pings do not reset it). Sending 100 ms of silence after 60 quiet seconds
/// keeps a silent source alive while costing ~0.16% of continuous input audio tokens.
const KEEPALIVE_AFTER: Duration = Duration::from_secs(60);

/// When audio stops arriving, `audioStreamEnd` makes both models finish what they have heard.
/// Google's guide asks for it "when the audio stream is paused for more than a second", and lets
/// the client go on sending audio at any time after it.
const AUDIO_PAUSED_AFTER: Duration = Duration::from_secs(1);

fn gemini_keepalive() -> Keepalive {
    idle_keepalive_after(KEEPALIVE_AFTER)
}

/// The handshake both models share: one endpoint, authenticated by a `key` query parameter
/// rather than a header; the model is named in the setup message. `provider` names the client
/// in the error, which the operator reads as the detail of a reconnecting status.
fn gemini_request(provider: &str, host: &str, api_key: &str) -> Result<Request> {
    ws_url(
        host,
        &format!("/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent?key={api_key}"),
    )
    .into_client_request()
    .with_context(|| format!("failed to build {provider} request"))
}

impl ServerMessage {
    /// What both models do with a frame before its content: log its token counts, confirm setup,
    /// move on `goAway`, or act on an error as the shared `classify_json` reads it — a
    /// `google.rpc.Status` whose UNAVAILABLE or INTERNAL reconnects, and whose bad request, key
    /// or quota stops the source. `None` leaves the frame's content to the caller. `error_label`
    /// is the client's own wording for a fatal error, which the operator reads after its name.
    fn control<P: RealtimeProtocol>(&self, proto: &P, error_label: &str) -> Option<MessageOutcome> {
        // Numbers only, and never a cost report: see `UsageMetadata`.
        if let Some(counts) = &self.usage_metadata {
            tracing::debug!(
                origin = ?proto.origin(),
                input_tokens = ?counts.prompt_token_count,
                output_tokens = ?counts.response_token_count,
                "{} token counts",
                P::NAME
            );
        }
        if self.setup_complete.is_some() {
            let origin = proto.origin();
            tracing::debug!(?origin, "{} setup complete; streaming audio", P::NAME);
            return Some(MessageOutcome::setup_complete());
        }
        // Live sessions are capped — transcription at ten minutes, so a long room session
        // reconnects several times an hour. `goAway` warns ahead of the cut, with the time left
        // before it, and as a planned handover the runner drains the old socket within that
        // time, then reconnects at once rather than backing off.
        if let Some(go_away) = &self.go_away {
            let time_left = go_away
                .get("timeLeft")
                .and_then(serde_json::Value::as_str)
                .and_then(duration);
            return Some(MessageOutcome::control(MessageControl::Handover {
                time_left,
            }));
        }
        self.error
            .as_ref()
            .map(|error| provider_error(proto, Some(error_label), error))
    }
}

/// A `google.protobuf.Duration` as JSON writes it: seconds with up to nine decimals and an
/// `s`, such as `"10s"` or `"0.5s"`. `None` for anything else, which leaves the drain its own
/// limit.
fn duration(text: &str) -> Option<Duration> {
    let seconds: f64 = text.strip_suffix('s')?.parse().ok()?;
    Duration::try_from_secs_f64(seconds).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn go_away_says_how_long_the_connection_has_left() {
        let mut h = Harness::new(
            GeminiTranscribeConfig {
                api_key: String::new(),
                model: DEFAULT_TRANSCRIBE_MODEL.to_string(),
                host: DEFAULT_HOST.to_string(),
                language_codes: &[],
                custom_vocabulary: Vec::new(),
                vad: None,
                origin: Origin::Microphone,
            }
            .into_client(),
        );
        for (frame, expected) in [
            (
                r#"{"goAway":{"timeLeft":"10s"}}"#,
                Some(Duration::from_secs(10)),
            ),
            (
                r#"{"goAway":{"timeLeft":"0.5s"}}"#,
                Some(Duration::from_millis(500)),
            ),
            (r#"{"goAway":{"timeLeft":"soon"}}"#, None),
            (r#"{"goAway":{"timeLeft":"-1s"}}"#, None),
            (r#"{"goAway":{}}"#, None),
        ] {
            let MessageControl::Handover { time_left } = h.send(frame).control else {
                panic!("{frame} did not hand over");
            };
            assert_eq!(time_left, expected, "{frame}");
        }
    }
    use crate::realtime::test_support::Harness;
    use crate::types::Origin;

    fn fatal(outcome: MessageOutcome) -> String {
        match outcome.control {
            MessageControl::Fatal(message) => message,
            other => panic!("expected a fatal outcome, got {other:?}"),
        }
    }

    /// The operator reads this after the provider's name, so each client keeps its own words.
    #[test]
    fn a_provider_error_is_fatal_in_each_clients_words() {
        let frame = r#"{"error":{"code":400,"message":"bad"}}"#;
        let mut translate = Harness::new(
            GeminiConfig {
                api_key: String::new(),
                model: DEFAULT_TRANSLATE_MODEL.to_string(),
                host: DEFAULT_HOST.to_string(),
                target_language_code: "fr".to_string(),
                glossary: Vec::new(),
                origin: Origin::Microphone,
            }
            .into_client(),
        );
        assert_eq!(
            fatal(translate.send(frame)),
            r#"Gemini realtime error: {"code":400,"message":"bad"}"#
        );
        let mut transcribe = Harness::new(
            GeminiTranscribeConfig {
                api_key: String::new(),
                model: DEFAULT_TRANSCRIBE_MODEL.to_string(),
                host: DEFAULT_HOST.to_string(),
                language_codes: &[],
                custom_vocabulary: Vec::new(),
                vad: None,
                origin: Origin::Microphone,
            }
            .into_client(),
        );
        assert_eq!(
            fatal(transcribe.send(frame)),
            r#"Gemini Transcribe error: {"code":400,"message":"bad"}"#
        );
    }

    /// Every `error` used to be fatal, so one "try again later" at a ten-minute handover left
    /// the source in Error until the operator restarted it.
    #[test]
    fn a_transient_provider_error_reconnects_instead() {
        let mut transcribe = Harness::new(
            GeminiTranscribeConfig {
                api_key: String::new(),
                model: DEFAULT_TRANSCRIBE_MODEL.to_string(),
                host: DEFAULT_HOST.to_string(),
                language_codes: &[],
                custom_vocabulary: Vec::new(),
                vad: None,
                origin: Origin::Microphone,
            }
            .into_client(),
        );
        for frame in [
            r#"{"error":{"code":503,"message":"The service is currently unavailable.","status":"UNAVAILABLE"}}"#,
            r#"{"error":{"code":500,"message":"Internal error encountered.","status":"INTERNAL"}}"#,
        ] {
            assert!(
                matches!(transcribe.send(frame).control, MessageControl::Reconnect(_)),
                "{frame}"
            );
        }
        let quota = r#"{"error":{"code":429,"message":"You exceeded your current quota.","status":"RESOURCE_EXHAUSTED"}}"#;
        assert!(fatal(transcribe.send(quota)).starts_with("Gemini Transcribe error: "));
    }

    /// The one series published for this family (`docs/gemini-live-api.md`) repeats the same
    /// counts on every message. Read as running totals, they left a few cents on the meter for
    /// an hour of translation, and the spending guard never spoke. Counts of either shape leave
    /// the estimate alone, and the text beside them is still captioned.
    #[test]
    fn googles_token_counts_do_not_replace_the_cost_estimate() {
        let mut translate = Harness::new(
            GeminiConfig {
                api_key: String::new(),
                model: DEFAULT_TRANSLATE_MODEL.to_string(),
                host: DEFAULT_HOST.to_string(),
                target_language_code: "fr".to_string(),
                glossary: Vec::new(),
                origin: Origin::Microphone,
            }
            .into_client(),
        );
        let mut transcribe = Harness::new(
            GeminiTranscribeConfig {
                api_key: String::new(),
                model: DEFAULT_TRANSCRIBE_MODEL.to_string(),
                host: DEFAULT_HOST.to_string(),
                language_codes: &[],
                custom_vocabulary: Vec::new(),
                vad: None,
                origin: Origin::Microphone,
            }
            .into_client(),
        );
        let flat = [(25, 25); 4];
        let growing = [(25, 25), (50, 50), (75, 75), (100, 100)];
        for (input, output) in flat.into_iter().chain(growing) {
            let frame = format!(
                r#"{{"serverContent":{{"inputTranscription":{{"text":"Bonjour. "}}}},"usageMetadata":{{"promptTokenCount":{input},"responseTokenCount":{output},"totalTokenCount":{}}}}}"#,
                input + output
            );
            assert_eq!(translate.send(&frame).usage, None, "{frame}");
            assert_eq!(transcribe.send(&frame).usage, None, "{frame}");
        }
        assert_eq!(translate.captions.len(), 8);
        assert_eq!(transcribe.captions.len(), 8);
    }

    /// Both Gemini Live clients send silence well inside Google's 120-second client inactivity
    /// timeout so a silent source (such as WASAPI loopback with nothing playing) is not closed
    /// with 1008.
    #[test]
    fn both_clients_keep_a_quiet_session_within_the_inactivity_limit() {
        let translate = GeminiConfig {
            api_key: String::new(),
            model: DEFAULT_TRANSLATE_MODEL.to_string(),
            host: DEFAULT_HOST.to_string(),
            target_language_code: "fr".to_string(),
            glossary: Vec::new(),
            origin: Origin::Microphone,
        }
        .into_client();
        let transcribe = GeminiTranscribeConfig {
            api_key: String::new(),
            model: DEFAULT_TRANSCRIBE_MODEL.to_string(),
            host: DEFAULT_HOST.to_string(),
            language_codes: &[],
            custom_vocabulary: Vec::new(),
            vad: None,
            origin: Origin::Microphone,
        }
        .into_client();

        for keepalive in [
            translate.keepalive().expect("translate keepalive"),
            transcribe.keepalive().expect("transcribe keepalive"),
        ] {
            assert_eq!(keepalive.after, Duration::from_secs(60));
            assert!(keepalive.after < Duration::from_secs(120));
            assert_eq!(keepalive.silence.pcm_le.len(), 3_200);
            assert!(keepalive.silence.pcm_le.iter().all(|&byte| byte == 0));
        }
    }
}
