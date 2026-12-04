//! Opt-in check of `qwen3.8-livetranslate-flash-realtime` against Alibaba Cloud Model Studio
//! (Singapore region, `dashscope-intl.aliyuncs.com`). Ignored by default, so CI never runs it
//! and it never bills anyone by accident.
//!
//! Reads the API key from the OS keychain or `DASHSCOPE_API_KEY` (including `.env`). Never
//! prints the key:
//!
//! ```text
//! cargo test --manifest-path src-tauri/Cargo.toml --lib qwen::live_probe -- --ignored --nocapture
//! ```

use std::time::{Duration, Instant};

use base64::Engine;
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

use super::protocol::{InputAudioAppend, SessionUpdate};
use super::{DEFAULT_QWEN_HOST, DEFAULT_QWEN_MODEL, QwenConfig};
use crate::audio::fixture::load_fixture;
use crate::audio::resample::f32_to_pcm16_le;
use crate::types::{Origin, Provider, TargetLanguage};

const FIXTURE: &str = "resources/fixtures/rehearsal-fr.wav";
const RATE: u32 = 16_000;
const DEADLINE: Duration = Duration::from_secs(60);

fn frame_json(message: &Message) -> Option<String> {
    match message {
        Message::Text(text) => Some(text.to_string()),
        Message::Binary(bytes) => String::from_utf8(bytes.to_vec()).ok(),
        _ => None,
    }
}

#[tokio::test]
#[ignore = "streams the bundled fixture to Alibaba Cloud Model Studio and bills the key; run with --ignored"]
async fn live_probe_singapore_rehearsal() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    let api_key = crate::secrets::resolve_api_key(Provider::Qwen)?;

    let config = QwenConfig {
        api_key,
        model: std::env::var("QWEN_TRANSLATE_MODEL")
            .unwrap_or_else(|_| DEFAULT_QWEN_MODEL.to_string()),
        host: std::env::var("QWEN_WS_HOST").unwrap_or_else(|_| DEFAULT_QWEN_HOST.to_string()),
        target: TargetLanguage::En,
        glossary: vec!["Bayreuth".to_string()],
        origin: Origin::System,
        ws_url_override: None,
    };

    println!("Connecting to: {}", config.ws_url());
    let (socket, _) = tokio::time::timeout(
        Duration::from_secs(20),
        connect_async(config.connect_request()?),
    )
    .await??;
    let (mut write, mut read) = socket.split();

    let update = SessionUpdate::translate(config.target, &config.glossary);
    let update_json = serde_json::to_string(&update)?;
    println!("Sent session.update: {update_json}");
    write.send(Message::Text(update_json.into())).await?;

    let deadline = tokio::time::Instant::now() + DEADLINE;
    loop {
        let message = tokio::time::timeout_at(deadline, read.next())
            .await?
            .ok_or_else(|| anyhow::anyhow!("closed before session.updated"))??;
        let Some(json) = frame_json(&message) else {
            continue;
        };
        let event: serde_json::Value = serde_json::from_str(&json)?;
        match event["type"].as_str() {
            Some("session.created") => println!("Received session.created"),
            Some("session.updated") => {
                println!("Received session.updated: {json}");
                break;
            }
            Some("error") => anyhow::bail!("rejected: {}", event["error"]),
            other => println!("Setup event {other:?}: {json}"),
        }
    }

    let samples = load_fixture(std::path::Path::new(FIXTURE))?;
    let duration_secs = samples.len() as f64 / f64::from(RATE);
    println!("Streaming {FIXTURE} ({duration_secs:.2} s at {RATE} Hz)...");
    let started = Instant::now();

    let sender = tokio::spawn(async move {
        let mut pcm = Vec::new();
        for chunk in samples.chunks(crate::audio::chunk_samples(RATE)) {
            pcm.clear();
            f32_to_pcm16_le(chunk, &mut pcm);
            let data = base64::engine::general_purpose::STANDARD.encode(&pcm);
            let frame = serde_json::to_string(&InputAudioAppend::pcm16(data)).unwrap();
            if write.send(Message::Text(frame.into())).await.is_err() {
                return write;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let _ = write
            .send(Message::Text(r#"{"type":"session.finish"}"#.into()))
            .await;
        write
    });

    let mut source = String::new();
    let mut translation = String::new();
    let mut first_delta_ms = None;
    let mut total_audio_tokens: u64 = 0;
    let mut total_output_text_tokens: u64 = 0;

    while let Ok(Some(Ok(message))) = tokio::time::timeout_at(deadline, read.next()).await {
        let Some(json) = frame_json(&message) else {
            continue;
        };
        let elapsed_ms = started.elapsed().as_millis();
        let event: serde_json::Value = serde_json::from_str(&json)?;
        let kind = event["type"].as_str().unwrap_or_default();
        match kind {
            "error" => anyhow::bail!("provider error mid-stream: {}", event["error"]),
            "session.finished" => {
                println!("[{elapsed_ms:>5} ms] session.finished");
                break;
            }
            "conversation.item.input_audio_transcription.delta" => {
                if let Some(d) = event["delta"].as_str() {
                    source.push_str(d);
                }
            }
            "conversation.item.input_audio_transcription.completed" => {
                println!(
                    "[{elapsed_ms:>5} ms] source.completed: {:?}",
                    event["transcript"]
                );
            }
            "response.text.delta" => {
                if first_delta_ms.is_none() {
                    first_delta_ms = Some(elapsed_ms);
                    println!("[{elapsed_ms:>5} ms] FIRST response.text.delta");
                }
                if let Some(d) = event["delta"].as_str() {
                    translation.push_str(d);
                }
            }
            "response.text.done" => {
                println!(
                    "[{elapsed_ms:>5} ms] response.text.done: {:?}",
                    event["text"]
                );
            }
            "response.done" => {
                let usage = &event["response"]["usage"];
                println!("[{elapsed_ms:>5} ms] response.done usage: {usage}");
                if let Some(a) = usage["input_tokens_details"]["audio_tokens"].as_u64() {
                    total_audio_tokens += a;
                }
                if let Some(t) = usage["output_tokens_details"]["text_tokens"].as_u64() {
                    total_output_text_tokens += t;
                }
            }
            _ => {
                println!("[{elapsed_ms:>5} ms] {kind}");
            }
        }
    }

    drop(sender.await?);
    println!("\n--- Summary ---");
    println!("Fixture duration: {duration_secs:.2} s");
    println!("First translation delta: {first_delta_ms:?} ms");
    println!("Source transcript: {source}");
    println!("English translation: {translation}");
    println!(
        "Total audio input tokens: {total_audio_tokens} ({:.2} tokens/s)",
        total_audio_tokens as f64 / duration_secs
    );
    println!(
        "Total output text tokens: {total_output_text_tokens} ({:.2} tokens/s)",
        total_output_text_tokens as f64 / duration_secs
    );
    assert!(
        !translation.trim().is_empty(),
        "expected non-empty translation"
    );
    Ok(())
}

/// The app's own client through the session runner, with a pause after the speech long enough
/// for Qwen to close its response (2.5 s of silence): the case where `response.text.done`
/// repeated the whole response as a second final. Prints every final; fails if one repeats.
///
/// ```text
/// cargo test --manifest-path src-tauri/Cargo.toml --lib qwen::live_probe::live_session -- --ignored --nocapture
/// ```
#[tokio::test]
#[ignore = "streams the bundled fixture to Alibaba Cloud Model Studio and bills the key; run with --ignored"]
async fn live_session_shows_each_sentence_once_after_a_pause() -> anyhow::Result<()> {
    use std::sync::{Arc, Mutex};

    use tokio::sync::{mpsc, watch};
    use tokio_util::sync::CancellationToken;

    use crate::audio::AudioChunk;
    use crate::realtime::{Events, Track, run_session};
    use crate::timing::SessionClock;
    use crate::types::{Caption, StatusUpdate};

    #[derive(Clone, Default)]
    struct Finals(Arc<Mutex<Vec<String>>>);

    impl Events for Finals {
        fn caption(&self, caption: Caption<'_>) {
            if caption.final_ {
                println!(
                    "final: {:?} (original speech: {:?})",
                    caption.text, caption.source_text
                );
                assert!(
                    !caption.text.trim().is_empty() || caption.source_text.trim().is_empty(),
                    "original speech with no translation: {:?}",
                    caption.source_text
                );
                self.0.lock().unwrap().push(caption.text.trim().to_string());
            }
        }

        fn status(&self, update: StatusUpdate) {
            println!("status: {:?}", update.state);
        }
    }

    let _ = dotenvy::dotenv();
    let config = QwenConfig {
        api_key: crate::secrets::resolve_api_key(Provider::Qwen)?,
        model: std::env::var("QWEN_TRANSLATE_MODEL")
            .unwrap_or_else(|_| DEFAULT_QWEN_MODEL.to_string()),
        host: std::env::var("QWEN_WS_HOST").unwrap_or_else(|_| DEFAULT_QWEN_HOST.to_string()),
        target: TargetLanguage::En,
        glossary: Vec::new(),
        origin: Origin::System,
        ws_url_override: None,
    };

    let finals = Finals::default();
    let (audio_tx, audio_rx) = mpsc::channel(64);
    let cancel = CancellationToken::new();
    let (_pause_tx, pause_rx) = watch::channel(false);
    let runner = tokio::spawn(run_session(
        finals.clone(),
        config.into_client(),
        audio_rx,
        cancel.clone(),
        SessionClock::start(),
        pause_rx,
        Track::default(),
    ));

    let samples = load_fixture(std::path::Path::new(FIXTURE))?;
    let chunk = crate::audio::chunk_samples(RATE);
    // The speech, then six seconds of silence: past the server's 2.5 s response close.
    let silence = vec![0.0_f32; RATE as usize * 6];
    for part in samples.chunks(chunk).chain(silence.chunks(chunk)) {
        let mut pcm = Vec::new();
        f32_to_pcm16_le(part, &mut pcm);
        if audio_tx.send(AudioChunk { pcm_le: pcm }).await.is_err() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    cancel.cancel();
    tokio::time::timeout(DEADLINE, runner).await??;

    let finals = finals.0.lock().unwrap().clone();
    for (index, line) in finals.iter().enumerate() {
        println!("final {index}: {line}");
    }
    assert!(!finals.is_empty(), "expected at least one final caption");
    let mut seen = std::collections::HashSet::new();
    for line in finals.iter().filter(|line| !line.is_empty()) {
        assert!(seen.insert(line.clone()), "shown twice: {line:?}");
    }
    // A repeated response is the earlier lines joined, so it contains them. Short lines
    // ("Yes.") could turn up inside others honestly, so only longer ones are checked.
    let joined = finals.join(" ");
    for line in finals.iter().filter(|line| line.chars().count() > 12) {
        assert_eq!(
            joined.matches(line.as_str()).count(),
            1,
            "{line:?} appears again inside another final: {finals:?}"
        );
    }
    Ok(())
}
