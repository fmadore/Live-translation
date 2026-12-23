//! Alibaba Cloud Model Studio Qwen3.8-LiveTranslate Realtime protocol: connection details and
//! event handling for the shared realtime session runner (`crate::realtime`). Streams 16 kHz
//! mono PCM16 chunks and turns `response.text.delta` / `response.text.done` into caption events
//! while streaming source transcription from `conversation.item.input_audio_transcription.delta`.
//!
//! Connects to the international Singapore endpoint:
//! `wss://dashscope-intl.aliyuncs.com/api-ws/v1/realtime?model=qwen3.8-livetranslate-flash-realtime`

use std::time::Duration;

use anyhow::Result;
use tokio_tungstenite::tungstenite::handshake::client::Request;

use super::protocol::{ServerEvent, SessionUpdate};
use crate::realtime::{
    AUDIO_IDLE_AFTER, CaptionUpdate, Keepalive, MessageControl, MessageOutcome, RealtimeProtocol,
    ReportedUsage, SILENCE_AFTER_AUDIO, TurnAccumulator, bearer_request, ends_sentence,
    idle_keepalive_after, parse_or_log, provider_error, ws_url,
};
use crate::types::{Origin, TargetLanguage};

/// Realtime speech translation model (60 languages text output, 16 kHz mono PCM input).
pub const DEFAULT_QWEN_MODEL: &str = "qwen3.8-livetranslate-flash-realtime";
/// International (Singapore) Model Studio endpoint host.
pub const DEFAULT_QWEN_HOST: &str = "dashscope-intl.aliyuncs.com";

/// Alibaba's list prices in Singapore, in USD for a million tokens: of the speech it takes and of
/// the text it writes. Of the rest it counts, its own prompt is not billed and no speech is asked
/// for. `providers.ts` has the hourly figure they come to.
const AUDIO_INPUT_RATE: f64 = 7.5;
const TEXT_OUTPUT_RATE: f64 = 20.0;

/// 100 ms of 16 kHz silence keeps a quiet system-audio session within DashScope's gateway idle
/// timeout (server-side VAD skips silence for billing).
const KEEPALIVE_AFTER: Duration = Duration::from_secs(15);

/// Safety-net idle boundary if speech pauses without ending on sentence punctuation before the
/// server's 2.5 s `silence_duration_ms` fires `response.text.done`.
const FINALIZE_AFTER: Duration = Duration::from_millis(1200);

#[derive(Clone)]
pub struct QwenConfig {
    pub api_key: String,
    pub model: String,
    pub host: String,
    pub target: TargetLanguage,
    pub glossary: Vec<String>,
    pub origin: Origin,
}

impl QwenConfig {
    /// The protocol the realtime runner drives for this source, with nothing received yet.
    pub fn into_client(self) -> QwenClient {
        QwenClient {
            config: self,
            streamed: false,
            source_streamed: false,
            counted: [0; 2],
        }
    }

    pub(crate) fn connect_request(&self) -> Result<Request> {
        bearer_request(QwenClient::NAME, &self.ws_url(), &self.api_key)
    }

    pub(crate) fn ws_url(&self) -> String {
        ws_url(
            &self.host,
            &format!("/api-ws/v1/realtime?model={}", self.model),
        )
    }
}

/// One Qwen source: its configuration, plus what the current response and the current
/// transcribed item have streamed.
///
/// Qwen ends both with the whole text again (`response.text.done`, and
/// `conversation.item.input_audio_transcription.completed`), long after the lines that
/// streamed it have closed. Taken as it comes, that whole text is a second caption.
pub struct QwenClient {
    config: QwenConfig,
    /// Whether the open response has sent `response.text.delta` text. Its lines are closed as
    /// they stream (at `response.inference_unit_finished` on a sentence end, or by the idle
    /// timer), so the full text that `response.text.done` repeats is already on screen.
    streamed: bool,
    /// The same for the source transcript: whether the open item has sent deltas, so its
    /// `completed` transcript is already on screen under the lines it went with.
    source_streamed: bool,
    /// The tokens of speech and of text that the session had used at its last report.
    counted: [u64; 2],
}

impl QwenClient {
    /// What a finished response adds to the bill. Its `usage` counts from the start of the session,
    /// so Alibaba asks for the last one rather than their sum.
    fn added_usage(&mut self, response: &serde_json::Value) -> Option<ReportedUsage> {
        let count = |tokens: &str| response["usage"].pointer(tokens)?.as_u64();
        let [speech, text] = self.counted;
        self.counted = [
            speech.max(count("/input_tokens_details/audio_tokens")?),
            text.max(count("/output_tokens_details/text_tokens")?),
        ];
        let (speech, text) = (self.counted[0] - speech, self.counted[1] - text);
        let cost = speech as f64 * AUDIO_INPUT_RATE + text as f64 * TEXT_OUTPUT_RATE;
        Some(ReportedUsage {
            cost_usd: cost / 1_000_000.0,
            input_tokens: Some(speech),
            output_tokens: Some(text),
            audio_seconds: None,
        })
    }
}

impl RealtimeProtocol for QwenClient {
    const NAME: &'static str = "Qwen";
    const AUDIO_FRAME: (&'static str, &'static str) =
        (r#"{"type":"input_audio_buffer.append","audio":""#, r#""}"#);
    const APPENDS: bool = true;

    fn origin(&self) -> Origin {
        self.config.origin
    }

    fn connect_request(&self) -> Result<Request> {
        self.config.connect_request()
    }

    fn setup_json(&self) -> Result<Option<String>> {
        let setup = SessionUpdate::translate(self.config.target, &self.config.glossary);
        Ok(Some(serde_json::to_string(&setup)?))
    }

    fn wait_for_setup_complete(&self) -> bool {
        true
    }

    fn keepalive(&self) -> Option<Keepalive> {
        Some(idle_keepalive_after(KEEPALIVE_AFTER))
    }

    fn audio_idle_after(&self) -> Option<Duration> {
        Some(AUDIO_IDLE_AFTER)
    }

    /// The server's voice detection ends a response after 2.5 seconds of silence, and has no
    /// frame that asks for it sooner while it is on.
    fn silence_after_audio(&self) -> Duration {
        SILENCE_AFTER_AUDIO
    }

    fn closing_json(&mut self) -> Result<Vec<String>> {
        Ok(vec![r#"{"type":"session.finish"}"#.to_string()])
    }

    fn handle_message(&mut self, text: &str, acc: &mut TurnAccumulator) -> MessageOutcome {
        let Some(ev) = parse_or_log::<ServerEvent>(Self::NAME, text) else {
            return MessageOutcome::default();
        };

        let kind = ev.kind.as_str();

        // Source-ASR failure on one item is non-fatal: translation can continue. Reset
        // `source_streamed` so a failed item cannot suppress the next item's `.completed` fallback.
        if kind == "conversation.item.input_audio_transcription.failed" {
            self.source_streamed = false;
            let origin = self.config.origin;
            tracing::warn!(
                ?origin,
                error = ?ev.error,
                "Qwen source transcription failed for an item"
            );
            return MessageOutcome::default();
        }

        if let Some(error) = ev.error {
            return provider_error(self, Some("Qwen realtime error"), &error);
        }

        match kind {
            "session.updated" => {
                self.streamed = false;
                self.source_streamed = false;
                self.counted = [0; 2];
                MessageOutcome::setup_complete()
            }
            "session.finished" => MessageOutcome::control(MessageControl::Closed),
            "conversation.item.input_audio_transcription.delta" => {
                if let Some(delta) = ev.delta.as_deref()
                    && !delta.is_empty()
                {
                    acc.source.push_str(delta);
                    self.source_streamed = true;
                    // Source transcription may lead translation; only target-text activity
                    // restarts the idle-finalize timer.
                    return MessageOutcome::caption(CaptionUpdate::Interim);
                }
                MessageOutcome::default()
            }
            "conversation.item.input_audio_transcription.completed" => {
                // Filled only for an item that streamed no delta, as `response.text.done` is.
                if !std::mem::take(&mut self.source_streamed)
                    && acc.source.is_empty()
                    && let Some(transcript) = ev.transcript.as_deref()
                    && !transcript.is_empty()
                {
                    acc.source.push_str(transcript);
                    return MessageOutcome::caption(CaptionUpdate::Interim);
                }
                MessageOutcome::default()
            }
            "response.text.delta" => {
                if let Some(delta) = ev.delta.as_deref()
                    && !delta.is_empty()
                {
                    acc.text.push_str(delta);
                    self.streamed = true;
                    return MessageOutcome::activity(CaptionUpdate::Interim);
                }
                MessageOutcome::default()
            }
            // Confirmed live (3 Dec 2026): during continuous speech Qwen keeps one response open
            // until 2.5 s of silence or `session.finish`, emitting `response.inference_unit_finished`
            // after each incremental translation burst. Close the line whenever that burst ends a
            // sentence so captions break cleanly instead of growing into multi-sentence paragraphs.
            "response.inference_unit_finished" => {
                if !acc.text.is_empty() && ends_sentence(&acc.text) {
                    return MessageOutcome::caption(CaptionUpdate::Final);
                }
                MessageOutcome::default()
            }
            // `text` is the whole response, not what is left of it. A response that streamed
            // deltas has had its earlier lines closed already, so only an open tail is closed
            // here; the full text fills the line only when no delta carried it.
            "response.text.done" => {
                let streamed = std::mem::take(&mut self.streamed);
                if acc.text.is_empty() {
                    if streamed {
                        return MessageOutcome::default();
                    }
                    if let Some(full) = ev.text.as_deref()
                        && !full.is_empty()
                    {
                        acc.text.push_str(full);
                    }
                }
                if !acc.is_empty() {
                    return MessageOutcome::caption(CaptionUpdate::Final);
                }
                MessageOutcome::default()
            }
            "response.done" => MessageOutcome {
                usage: ev.response.and_then(|ended| self.added_usage(&ended)),
                ..MessageOutcome::default()
            },
            _ => MessageOutcome::default(),
        }
    }

    fn finalize_after(&self) -> Option<Duration> {
        Some(FINALIZE_AFTER)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use futures_util::{SinkExt, StreamExt};
    use tokio::net::TcpListener;
    use tokio::sync::{mpsc, watch};
    use tokio_tungstenite::accept_async;
    use tokio_tungstenite::tungstenite::Message;
    use tokio_util::sync::CancellationToken;

    use super::*;
    use crate::audio::AudioChunk;
    use crate::realtime::test_support::{Emitted, Harness, handshake};
    use crate::realtime::{Events, Signal, Track, run_session};
    use crate::timing::SessionClock;
    use crate::types::{Caption, SessionState, StatusUpdate};

    #[derive(Clone, Debug)]
    struct RecordedCaption {
        text: String,
        source_text: String,
        final_: bool,
    }

    #[derive(Clone, Default)]
    struct Recorder {
        captions: Arc<Mutex<Vec<RecordedCaption>>>,
        statuses: Arc<Mutex<Vec<StatusUpdate>>>,
    }

    impl Recorder {
        fn captions(&self) -> Vec<RecordedCaption> {
            self.captions.lock().unwrap().clone()
        }

        fn statuses(&self) -> Vec<StatusUpdate> {
            self.statuses.lock().unwrap().clone()
        }
    }

    impl Events for Recorder {
        fn caption(&self, caption: Caption<'_>) {
            self.captions.lock().unwrap().push(RecordedCaption {
                text: caption.text.to_string(),
                source_text: caption.source_text.to_string(),
                final_: caption.final_,
            });
        }

        fn status(&self, update: StatusUpdate) {
            self.statuses.lock().unwrap().push(update);
        }
    }

    fn config(api_key: &str) -> QwenConfig {
        QwenConfig {
            api_key: api_key.to_string(),
            model: DEFAULT_QWEN_MODEL.to_string(),
            host: DEFAULT_QWEN_HOST.to_string(),
            target: TargetLanguage::En,
            glossary: Vec::new(),
            origin: Origin::System,
        }
    }

    fn harness() -> Harness<QwenClient> {
        Harness::new(config("").into_client())
    }

    /// Alibaba's example of the event that ends a response, with other counts.
    fn response_done(speech: u64, text: u64) -> String {
        serde_json::json!({
            "event_id": "event_1",
            "type": "response.done",
            "response": {
                "id": "resp_1",
                "status": "completed",
                "usage": {
                    "total_tokens": 20 + speech + text,
                    "input_tokens": 20 + speech,
                    "output_tokens": text,
                    "input_tokens_details": { "text_tokens": 20, "audio_tokens": speech },
                    "output_tokens_details": { "text_tokens": text },
                },
            },
        })
        .to_string()
    }

    /// Each response counts from the start of the session, so it adds only what is new in it. The
    /// first has the counts of the live run of 3 December 2026.
    #[test]
    fn a_response_reports_what_it_added_to_the_bill() {
        let mut h = harness();
        let report = |cost_usd, speech, text| ReportedUsage {
            cost_usd,
            input_tokens: Some(speech),
            output_tokens: Some(text),
            audio_seconds: None,
        };
        let first = Some(report(0.003_32, 168, 103));
        assert_eq!(h.send(&response_done(168, 103)).usage, first);
        let without = h.send(r#"{"type":"response.done","response":{"usage":null}}"#);
        assert!(without.usage.is_none());
        let second = Some(report(0.002_59, 132, 80));
        assert_eq!(h.send(&response_done(300, 183)).usage, second);

        // A new connection is a new session, which counts from nothing.
        h.send(r#"{"type":"session.updated"}"#);
        assert_eq!(h.send(&response_done(168, 103)).usage, first);
        assert!(h.captions.is_empty());
    }

    #[test]
    fn the_handshake_targets_singapore_with_bearer_header() {
        let request = config("sk-dashscope-test").connect_request().unwrap();
        assert_eq!(
            handshake(request),
            "wss://dashscope-intl.aliyuncs.com/api-ws/v1/realtime?model=qwen3.8-livetranslate-flash-realtime\n\
             GET /api-ws/v1/realtime?model=qwen3.8-livetranslate-flash-realtime HTTP/1.1\r\n\
             Host: dashscope-intl.aliyuncs.com\r\n\
             Connection: Upgrade\r\n\
             Upgrade: websocket\r\n\
             Sec-WebSocket-Version: 13\r\n\
             Sec-WebSocket-Key: <key>\r\n\
             authorization: Bearer sk-dashscope-test\r\n\
             \r\n"
        );
    }

    #[test]
    fn session_updated_completes_setup_and_session_finished_closes() {
        let mut h = harness();
        assert_eq!(
            h.send(r#"{"type":"session.created","session":{"id":"sess_1"}}"#)
                .signal,
            Signal::None
        );
        assert_eq!(
            h.send(r#"{"type":"session.updated","session":{"id":"sess_1"}}"#)
                .signal,
            Signal::SetupComplete
        );
        assert!(matches!(
            h.send(r#"{"type":"session.finished"}"#).control,
            MessageControl::Closed
        ));
    }

    #[test]
    fn inference_unit_finished_closes_only_on_sentence_boundary() {
        let mut h = harness();
        h.send(r#"{"type":"response.text.delta","delta":"Good evening"}"#);
        assert_eq!(
            h.send(r#"{"type":"response.inference_unit_finished"}"#)
                .caption,
            CaptionUpdate::None
        );
        h.send(r#"{"type":"response.text.delta","delta":" everyone."}"#);
        assert_eq!(
            h.send(r#"{"type":"response.inference_unit_finished"}"#)
                .caption,
            CaptionUpdate::Final
        );
        assert_eq!(
            h.captions.last(),
            Some(&Emitted::final_(0, "Good evening everyone.", ""))
        );
    }

    #[test]
    fn source_deltas_do_not_restart_timer_and_response_text_done_finalizes() {
        let mut h = harness();
        let src = h.send(
            r#"{"type":"conversation.item.input_audio_transcription.delta","delta":"Bonjour"}"#,
        );
        assert_eq!(src.caption, CaptionUpdate::Interim);
        assert_eq!(src.signal, Signal::None);

        let tr = h.send(r#"{"type":"response.text.delta","delta":"Hello"}"#);
        assert_eq!(tr.caption, CaptionUpdate::Interim);
        assert_eq!(tr.signal, Signal::TranscriptActivity);

        let done = h.send(r#"{"type":"response.text.done","text":"Hello"}"#);
        assert_eq!(done.caption, CaptionUpdate::Final);

        assert_eq!(
            h.captions,
            [
                Emitted::interim(0, "", "Bonjour"),
                Emitted::interim(0, "Hello", "Bonjour"),
                Emitted::final_(0, "Hello", "Bonjour"),
            ]
        );
    }

    #[test]
    fn response_text_done_fills_missing_translation_and_ignores_empty() {
        let mut h = harness();
        h.send(r#"{"type":"response.text.done","text":""}"#);
        assert!(h.captions.is_empty());

        h.send(
            r#"{"type":"conversation.item.input_audio_transcription.completed","transcript":"Merci"}"#,
        );
        h.send(r#"{"type":"response.text.done","text":"Thank you"}"#);
        assert_eq!(
            h.captions,
            [
                Emitted::interim(0, "", "Merci"),
                Emitted::final_(0, "Thank you", "Merci"),
            ]
        );
    }

    // A sentence followed by a pause: the line closes at the burst's end, then the server's
    // 2.5 s silence closes the response with its full text. One final, not two.
    #[test]
    fn response_text_done_after_a_closed_line_adds_no_second_final() {
        let mut h = harness();
        h.send(r#"{"type":"response.text.delta","delta":"Good evening everyone."}"#);
        h.send(r#"{"type":"response.inference_unit_finished"}"#);
        // The next item's source transcript can arrive before the response closes.
        h.send(r#"{"type":"conversation.item.input_audio_transcription.delta","delta":"Merci"}"#);
        let done = h.send(r#"{"type":"response.text.done","text":"Good evening everyone."}"#);
        assert_eq!(done.caption, CaptionUpdate::None);

        let finals: Vec<_> = h.captions.iter().filter(|c| c.final_).collect();
        assert_eq!(finals, [&Emitted::final_(0, "Good evening everyone.", "")]);

        // The next response starts afresh: done without deltas still fills the line.
        h.send(r#"{"type":"response.text.done","text":"Thank you"}"#);
        assert_eq!(
            h.captions.last(),
            Some(&Emitted::final_(1, "Thank you", "Merci"))
        );
    }

    // Two sentences in one response, the second still open when the response closes: done
    // closes the tail only.
    #[test]
    fn response_text_done_closes_only_the_open_tail() {
        let mut h = harness();
        h.send(r#"{"type":"response.text.delta","delta":"Good evening."}"#);
        h.send(r#"{"type":"response.inference_unit_finished"}"#);
        h.send(r#"{"type":"response.text.delta","delta":" Welcome"}"#);
        let done = h.send(r#"{"type":"response.text.done","text":"Good evening. Welcome"}"#);
        assert_eq!(done.caption, CaptionUpdate::Final);

        let finals: Vec<_> = h
            .captions
            .iter()
            .filter(|c| c.final_)
            .map(|c| c.text.as_str())
            .collect();
        assert_eq!(finals, ["Good evening.", " Welcome"]);
    }

    // The live order: the source streams, the lines close with their translations, and only
    // then does the item's `completed` transcript arrive with all of it. Nothing is left over
    // to become a caption with no translation and the whole passage as its original speech.
    #[test]
    fn a_completed_transcript_after_streamed_deltas_is_not_kept() {
        let mut h = harness();
        h.send(
            r#"{"type":"conversation.item.input_audio_transcription.delta","delta":"Bonsoir."}"#,
        );
        h.send(r#"{"type":"response.text.delta","delta":"Good evening."}"#);
        h.send(r#"{"type":"response.inference_unit_finished"}"#);
        h.send(r#"{"type":"conversation.item.input_audio_transcription.completed","transcript":"Bonsoir."}"#);
        h.send(r#"{"type":"response.text.done","text":"Good evening."}"#);
        h.finalize_idle();
        assert_eq!(
            h.captions.iter().filter(|c| c.final_).collect::<Vec<_>>(),
            [&Emitted::final_(0, "Good evening.", "Bonsoir.")]
        );

        // An item that streamed nothing still brings its transcript.
        h.send(r#"{"type":"conversation.item.input_audio_transcription.completed","transcript":"Merci"}"#);
        h.send(r#"{"type":"response.text.done","text":"Thank you"}"#);
        assert_eq!(
            h.captions.last(),
            Some(&Emitted::final_(1, "Thank you", "Merci"))
        );
    }

    #[test]
    fn transcription_failed_is_ignored_and_errors_are_classified() {
        let mut h = harness();
        // A partial source delta followed by a failed ASR item resets `source_streamed` so the
        // next item's `.completed` fallback is not suppressed.
        h.send(r#"{"type":"conversation.item.input_audio_transcription.delta","delta":"partial"}"#);
        h.acc.source.clear();
        assert!(matches!(
            h.send(r#"{"type":"conversation.item.input_audio_transcription.failed","error":{"code":"asr_error","message":"failed"}}"#)
                .control,
            MessageControl::Continue
        ));
        h.send(r#"{"type":"conversation.item.input_audio_transcription.completed","transcript":"Next item"}"#);
        assert_eq!(h.acc.source, "Next item");
        for (error, expected) in [
            (
                r#"{"type":"server_error","code":"internal","message":"backend error"}"#,
                "reconnect",
            ),
            (
                r#"{"type":"rate_limit_error","code":"rate_limit_exceeded","message":"too many requests"}"#,
                "reconnect",
            ),
            (
                r#"{"type":"invalid_request_error","code":"invalid_api_key","message":"Invalid API key"}"#,
                "fatal",
            ),
            (
                r#"{"type":"invalid_request_error","code":"invalid_value","message":"Unsupported language"}"#,
                "fatal",
            ),
            (
                r#"{"type":"rate_limit_error","code":"quota_exceeded","message":"Insufficient quota"}"#,
                "fatal",
            ),
            (
                r#"{"code":"Gateway:IDLE_TIMEOUT","message":"Connection closed due to idle timeout"}"#,
                "reconnect",
            ),
            (
                r#"{"code":"Throttling","message":"Rate limit exceeded"}"#,
                "reconnect",
            ),
        ] {
            let frame = format!(r#"{{"type":"error","error":{error}}}"#);
            let got = match h.send(&frame).control {
                MessageControl::Reconnect(_) => "reconnect",
                MessageControl::Fatal(_) => "fatal",
                _ => "other",
            };
            assert_eq!(got, expected, "error {error}");
        }
    }

    #[test]
    fn audio_goes_out_in_the_documented_frame() {
        assert_eq!(
            QwenClient::audio_frame(&[0, 0]),
            r#"{"type":"input_audio_buffer.append","audio":"AAA="}"#
        );
    }

    #[test]
    fn a_quiet_source_is_kept_open_with_16khz_silence() {
        let keepalive = config("")
            .into_client()
            .keepalive()
            .expect("qwen keepalive");
        assert_eq!(keepalive.after, Duration::from_secs(15));
        assert_eq!(keepalive.silence.pcm_le.len(), 3_200);
        assert!(keepalive.silence.pcm_le.iter().all(|&b| b == 0));
    }

    #[test]
    fn replays_recorded_fixture_frames() {
        let mut h = harness();
        for line in include_str!("fixtures/live-translate-en.jsonl").lines() {
            if !line.trim().is_empty() {
                h.send(line);
            }
        }
        assert_eq!(
            h.captions.last(),
            Some(&Emitted::final_(
                0,
                "Good evening everyone.",
                "Bonsoir tout le monde."
            ))
        );
    }

    /// Full loopback WebSocket contract test: connect, send `session.update`, wait for
    /// `session.updated`, send audio as `input_audio_buffer.append`, receive captions, send
    /// `session.finish` on Stop, and drain until `session.finished`.
    #[tokio::test]
    async fn loopback_session_streams_and_drains_through_session_finish() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (ready_tx, ready_rx) = tokio::sync::oneshot::channel();
        let (audio_seen_tx, audio_seen_rx) = tokio::sync::oneshot::channel();

        let server = tokio::spawn(async move {
            let mut audio_seen_tx = Some(audio_seen_tx);
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = accept_async(stream).await.unwrap();

            ws.send(Message::Text(
                r#"{"type":"session.created","session":{"id":"sess_loop"}}"#.into(),
            ))
            .await
            .unwrap();

            let setup: serde_json::Value = match ws.next().await.unwrap().unwrap() {
                Message::Text(t) => serde_json::from_str(&t).unwrap(),
                other => panic!("expected session.update text frame, got {other:?}"),
            };
            assert_eq!(setup["type"], "session.update");
            assert_eq!(
                setup["session"]["output_modalities"],
                serde_json::json!(["text"])
            );
            assert_eq!(setup["session"]["translation"]["language"], "en");

            ws.send(Message::Text(
                r#"{"type":"session.updated","session":{"id":"sess_loop"}}"#.into(),
            ))
            .await
            .unwrap();
            let _ = ready_tx.send(());

            let mut saw_audio = false;
            let mut saw_finish = false;
            while let Some(Ok(msg)) = ws.next().await {
                if let Message::Text(t) = msg {
                    let v: serde_json::Value = serde_json::from_str(&t).unwrap();
                    match v["type"].as_str() {
                        Some("input_audio_buffer.append") => {
                            saw_audio = true;
                            ws.send(Message::Text(
                                r#"{"type":"conversation.item.input_audio_transcription.delta","delta":"Bonjour"}"#
                                    .into(),
                            ))
                            .await
                            .unwrap();
                            ws.send(Message::Text(
                                r#"{"type":"response.text.delta","delta":"Hello"}"#.into(),
                            ))
                            .await
                            .unwrap();
                            if let Some(tx) = audio_seen_tx.take() {
                                let _ = tx.send(());
                            }
                        }
                        Some("session.finish") => {
                            saw_finish = true;
                            ws.send(Message::Text(
                                r#"{"type":"response.text.done","text":"Hello"}"#.into(),
                            ))
                            .await
                            .unwrap();
                            ws.send(Message::Text(r#"{"type":"session.finished"}"#.into()))
                                .await
                                .unwrap();
                            break;
                        }
                        _ => {}
                    }
                }
            }
            assert!(saw_audio, "server never received audio");
            assert!(saw_finish, "server never received session.finish");
        });

        let mut cfg = config("sk-loopback");
        cfg.host = addr.to_string();

        let events = Recorder::default();
        let (audio_tx, audio_rx) = mpsc::channel(4);
        let cancel = CancellationToken::new();
        let (_pause_tx, pause_rx) = watch::channel(false);

        let runner = tokio::spawn(run_session(
            events.clone(),
            cfg.into_client(),
            audio_rx,
            cancel.clone(),
            SessionClock::start(),
            pause_rx,
            Track::default(),
        ));

        // Wait until setup is complete so the initial stale-audio drain does not drop our chunk.
        tokio::time::timeout(Duration::from_secs(5), ready_rx)
            .await
            .unwrap()
            .unwrap();
        audio_tx
            .send(AudioChunk {
                pcm_le: vec![0; 3_200],
            })
            .await
            .unwrap();
        // Wait until the server has received the audio chunk and sent the deltas, then stop.
        tokio::time::timeout(Duration::from_secs(5), audio_seen_rx)
            .await
            .unwrap()
            .unwrap();
        cancel.cancel();

        runner.await.unwrap();
        server.await.unwrap();

        let states: Vec<SessionState> = events.statuses().into_iter().map(|s| s.state).collect();
        assert!(states.contains(&SessionState::Running), "{states:?}");
        assert!(
            events
                .captions()
                .iter()
                .any(|c| c.final_ && c.text == "Hello" && c.source_text == "Bonjour"),
            "{:?}",
            events.captions()
        );
    }
}
