//! The cloud engines' real clients through the runner, against a loopback server: the rules that
//! every engine has to keep, each in its own way. Nothing here reaches a provider.

use super::super::test_support::unread;
use super::*;
use crate::gemini::GeminiConfig;
use crate::types::{Provider, TargetLanguage};

/// Every engine that opens a connection. A new one does not compile until `connect` can start it,
/// and belongs here as well.
const CLOUD: [Provider; 7] = [
    Provider::Gemini,
    Provider::GeminiTranscribe,
    Provider::OpenAi,
    Provider::OpenAiTranscribe,
    Provider::Mistral,
    Provider::DeepL,
    Provider::Qwen,
];

/// One engine's client, running, with the test at both ends of it: its source and its server.
struct Connected {
    provider: Provider,
    client: Client,
    server: WebSocketStream<TcpStream>,
}

/// Start `provider`'s client on a loopback server and see it Running.
async fn connect(provider: Provider) -> Connected {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let host = listener.local_addr().unwrap().to_string();
    let origin = Origin::System;
    let (api_key, model) = ("key".to_string(), "model".to_string());
    let target = TargetLanguage::En;
    match provider {
        Provider::Gemini => {
            let config = GeminiConfig {
                api_key,
                model,
                host,
                target_language_code: target.bcp47().into(),
                glossary: Vec::new(),
                origin,
            };
            run(provider, config.into_client(), listener, GEMINI_READY).await
        }
        Provider::GeminiTranscribe => {
            let config = crate::gemini::GeminiTranscribeConfig {
                api_key,
                model,
                host,
                language_codes: &[],
                custom_vocabulary: Vec::new(),
                vad: None,
                origin,
            };
            run(provider, config.into_client(), listener, GEMINI_READY).await
        }
        Provider::OpenAi => {
            let config = crate::openai::OpenAiConfig {
                api_key,
                model,
                transcribe_model: "transcribe".into(),
                host,
                target_language_code: target.bcp47().into(),
                origin,
            };
            run(provider, config, listener, SESSION_UPDATED).await
        }
        Provider::OpenAiTranscribe => {
            let config = crate::openai::OpenAiTranscribeConfig {
                api_key,
                model,
                host,
                keywords: Vec::new(),
                language: None,
                origin,
            };
            run(provider, config.into_client(), listener, SESSION_UPDATED).await
        }
        Provider::Mistral => {
            let config = crate::mistral::MistralConfig {
                api_key,
                model,
                host,
                target_streaming_delay_ms: crate::mistral::DEFAULT_TARGET_STREAMING_DELAY_MS,
                context_bias: Vec::new(),
                language: None,
                origin,
            };
            run(provider, config.into_client(), listener, SESSION_UPDATED).await
        }
        // Its session is asked for over REST first, and its socket takes no setup message.
        Provider::DeepL => {
            let rest = crate::deepl::tests::Rest::bind().await;
            let config = crate::deepl::DeepLConfig {
                api_key,
                api_base: rest.base.clone(),
                target,
                glossary_id: None,
                spoken_terms_id: None,
                origin,
            };
            let ticket = format!(r#"{{"streaming_url":"ws://{host}/","token":"token"}}"#);
            let answer = tokio::spawn(async move { rest.answer("200 OK", &ticket).await });
            let engine = run(provider, config.into_client(), listener, "").await;
            answer.await.unwrap();
            engine
        }
        Provider::Qwen => {
            let config = crate::qwen::QwenConfig {
                api_key,
                model,
                host,
                target,
                glossary: Vec::new(),
                origin,
            };
            run(provider, config.into_client(), listener, SESSION_UPDATED).await
        }
        Provider::OnDevice | Provider::Whisper | Provider::WhisperTranslate => {
            panic!("{provider:?} opens no connection")
        }
    }
}

const GEMINI_READY: &str = r#"{"setupComplete":{}}"#;
const SESSION_UPDATED: &str = r#"{"type":"session.updated"}"#;

/// `ready` is the server's answer to the setup message; empty for a client that sends none.
async fn run<P: RealtimeProtocol + Send + 'static>(
    provider: Provider,
    client: P,
    listener: TcpListener,
    ready: &str,
) -> Connected {
    let mut client = Client::start(client);
    let (stream, _) = timeout(GUARD, listener.accept()).await.unwrap().unwrap();
    stream.set_nodelay(true).unwrap();
    let mut server = accept_async(stream).await.unwrap();
    if !ready.is_empty() {
        let setup = timeout(GUARD, server.next()).await.unwrap().unwrap();
        assert!(setup.unwrap().is_text());
        server.send(Message::text(ready)).await.unwrap();
    }
    for state in [SessionState::Connecting, SessionState::Running] {
        client.expect(status(state)).await;
    }
    Connected {
        provider,
        client,
        server,
    }
}

/// What a client sent.
#[derive(Debug, PartialEq, Eq)]
enum Sent {
    /// One loud chunk of the source's.
    Speech,
    /// So many milliseconds of it.
    Silence(usize),
    Message(String),
}

/// One thing sent, or a run of silence: from and until how many milliseconds after the test began
/// to listen, rounded down to a tenth of a second, which is when all of it is due. A message is
/// never seen early, but it can be late: the paused clock runs on while it is on its way, and a
/// Mac's loopback takes longer than Linux's.
#[derive(Debug, PartialEq, Eq)]
struct Told {
    from: u128,
    until: u128,
    sent: Sent,
}

impl Connected {
    /// Bytes in a millisecond of this engine's audio.
    fn rate(&self) -> usize {
        self.provider.input_sample_rate() as usize * 2 / 1_000
    }

    /// 100 ms of speech, or of silence.
    async fn chunk(&self, loud: bool) {
        let pcm_le = vec![if loud { 0x22 } else { 0 }; 100 * self.rate()];
        self.client
            .audio
            .try_send(AudioChunk { pcm_le })
            .expect("the producer queue overflowed");
        sleep(Duration::from_millis(100)).await;
    }

    async fn reply(&mut self, message: &str) {
        self.server.send(Message::text(message)).await.unwrap();
    }

    fn read(&self, frame: &str) -> Sent {
        // The one long run of base64 in a frame is its audio.
        let Some(audio) = frame.split('"').find(|part| part.len() > 200) else {
            return Sent::Message(frame.to_string());
        };
        let pcm = base64::engine::general_purpose::STANDARD
            .decode(audio)
            .unwrap();
        if pcm.iter().all(|&byte| byte == 0) {
            Sent::Silence(pcm.len() / self.rate())
        } else {
            Sent::Speech
        }
    }

    /// What the client sends in the next `duration`, silence in a row counted as one.
    async fn told_within(&mut self, duration: Duration) -> Vec<Told> {
        let began = Instant::now();
        let mut told: Vec<Told> = Vec::new();
        while let Ok(message) = timeout_at(began + duration, self.server.next()).await {
            let Message::Text(frame) = message.expect("the client went away").unwrap() else {
                continue;
            };
            let at = began.elapsed().as_millis() / 100 * 100;
            match (self.read(&frame), told.last_mut()) {
                (
                    Sent::Silence(more),
                    Some(Told {
                        until,
                        sent: Sent::Silence(length),
                        ..
                    }),
                ) => {
                    *until = at;
                    *length += more;
                }
                (sent, _) => told.push(Told {
                    from: at,
                    until: at,
                    sent,
                }),
            }
        }
        told
    }
}

/// A microphone goes on with silence when nobody speaks. System audio on Windows stops arriving
/// when nothing plays, and a provider that writes the last words only as more audio follows them
/// then holds them back until the keepalive, ten seconds to a minute later. Every engine is told
/// instead, once per pause and never while chunks keep coming.
#[tokio::test(start_paused = true)]
async fn every_engine_is_told_that_the_audio_stopped() {
    tick_clock();
    let mut wrong = Vec::new();
    for provider in CLOUD {
        let told = match provider {
            // Google asks for it "when the audio stream is paused for more than a second".
            Provider::Gemini | Provider::GeminiTranscribe => Told {
                from: 1_000,
                until: 1_000,
                sent: Sent::Message(r#"{"realtimeInput":{"audioStreamEnd":true}}"#.into()),
            },
            Provider::OpenAi => Told {
                from: 500,
                until: 500,
                sent: Sent::Silence(600),
            },
            Provider::OpenAiTranscribe => Told {
                from: 500,
                until: 500,
                sent: Sent::Message(r#"{"type":"input_audio_buffer.commit"}"#.into()),
            },
            // As a microphone would: a chunk every 100 ms, for as long as the slowest needs.
            Provider::Mistral | Provider::DeepL | Provider::Qwen => Told {
                from: 500,
                until: 3_400,
                sent: Sent::Silence(3_000),
            },
            Provider::OnDevice | Provider::Whisper | Provider::WhisperTranslate => continue,
        };
        let mut engine = connect(provider).await;
        for spell in ["first", "second"] {
            for _ in 0..20 {
                engine.chunk(true).await;
            }
            // `chunk` returns 100 ms after the last of them went out.
            let mut seen = engine.told_within(Duration::from_secs(9)).await;
            let chunks = seen.extract_if(.., |told| told.sent == Sent::Speech);
            assert_eq!(chunks.count(), 20, "{provider:?}");
            for told in &mut seen {
                told.from += 100;
                told.until += 100;
            }
            if seen != std::slice::from_ref(&told) {
                wrong.push((provider, spell, seen));
            }
        }
        engine.client.cancel.cancel();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What that is for, on a server that writes each word 480 ms of audio after it, as Mistral's
/// does: a question is captioned whole, not without the words it ends with.
#[tokio::test(start_paused = true)]
async fn the_last_words_before_the_audio_stops_are_captioned() {
    tick_clock();
    let mut engine = connect(Provider::Mistral).await;
    let words = ["Can", " we", " meet", " on", " Friday?"];
    // Three chunks a word, and the source goes quiet with the last one.
    for _ in 0..words.len() * 3 {
        engine.chunk(true).await;
    }
    let stopped = Instant::now();
    let mut chunks = 0;
    while let Ok(message) = timeout(Duration::from_secs(5), engine.server.next()).await {
        if !message.unwrap().unwrap().is_text() {
            continue;
        }
        chunks += 1;
        if let Some(at) = (0..words.len()).find(|at| chunks == (at + 1) * 3 + 5) {
            let word = words[at];
            let delta = format!(r#"{{"type":"transcription.text.delta","text":"{word}"}}"#);
            engine.reply(&delta).await;
        }
    }
    let mut lines = Vec::new();
    for report in unread(&mut engine.client.reports) {
        if let Some(line) = report.line() {
            lines.push(line.to_string());
            let after = report.at - stopped;
            assert!(after < Duration::from_secs(3), "{after:?}");
        }
    }
    assert_eq!(lines, ["Can we meet on Friday?"]);
    engine.client.cancel.cancel();
}

/// What `provider`'s server sends as `words` are heard after `line`.
fn hears(provider: Provider, line: &str, words: &str) -> String {
    match provider {
        Provider::Gemini => {
            format!(r#"{{"serverContent":{{"outputTranscription":{{"text":"{words}"}}}}}}"#)
        }
        Provider::OpenAi => {
            format!(r#"{{"type":"session.output_transcript.delta","delta":"{words}"}}"#)
        }
        Provider::OpenAiTranscribe => format!(
            r#"{{"type":"conversation.item.input_audio_transcription.delta","item_id":"1","delta":"{words}"}}"#
        ),
        Provider::Mistral => format!(r#"{{"type":"transcription.text.delta","text":"{words}"}}"#),
        Provider::Qwen => format!(r#"{{"type":"response.text.delta","delta":"{words}"}}"#),
        // These send the line anew each time, and may word it differently.
        Provider::GeminiTranscribe => format!(
            r#"{{"serverContent":{{"interimInputTranscription":{{"text":"{line}{words}"}}}}}}"#
        ),
        Provider::DeepL => format!(
            r#"{{"target_transcript_update":{{"concluded":[],"tentative":[{{"text":"{line}{words}","start_time":0,"end_time":1000}}]}}}}"#
        ),
        Provider::OnDevice | Provider::Whisper | Provider::WhisperTranslate => {
            panic!("{provider:?} has no server")
        }
    }
}

/// The full stop of a sentence can come after the pause that closed its line. It is not a line of
/// its own, nor how the next one begins.
#[tokio::test(start_paused = true)]
async fn a_full_stop_that_comes_late_is_not_a_line() {
    tick_clock();
    let mut wrong = Vec::new();
    for provider in CLOUD {
        let mut engine = connect(provider).await;
        for (line, words) in [("", "Thank you for coming"), ("Thank you for coming", ".")] {
            engine.reply(&hears(provider, line, words)).await;
            sleep(Duration::from_secs(5)).await;
        }
        let reports = unread(&mut engine.client.reports);
        let events: Vec<Event> = reports.into_iter().map(|report| report.event).collect();
        if events
            != [
                interim("Thank you for coming"),
                final_("Thank you for coming"),
            ]
        {
            wrong.push((provider, events));
        }
        engine.client.cancel.cancel();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What `provider`'s server sends as it hears `words`, before it translates them.
fn original(provider: Provider, words: &str) -> String {
    match provider {
        Provider::Gemini => {
            format!(r#"{{"serverContent":{{"inputTranscription":{{"text":"{words}"}}}}}}"#)
        }
        Provider::OpenAi => {
            format!(r#"{{"type":"session.input_transcript.delta","delta":"{words}"}}"#)
        }
        Provider::Qwen => format!(
            r#"{{"type":"conversation.item.input_audio_transcription.delta","delta":"{words}"}}"#
        ),
        _ => panic!("{provider:?} sends no original speech"),
    }
}

/// Nor does it end the next line, whose original speech comes seconds before its translation: heard
/// before the full stop or just after it, the next sentence was captioned without its original.
#[tokio::test(start_paused = true)]
async fn a_full_stop_that_comes_late_leaves_the_next_sentence_its_original() {
    tick_clock();
    let mut wrong = Vec::new();
    for provider in [Provider::Gemini, Provider::OpenAi, Provider::Qwen] {
        for heard_first in [true, false] {
            let mut engine = connect(provider).await;
            engine
                .reply(&original(provider, "Merci d'être venus"))
                .await;
            engine
                .reply(&hears(provider, "", "Thank you for coming"))
                .await;
            sleep(Duration::from_secs(4)).await;
            let mut next = [
                hears(provider, "", "."),
                original(provider, "Passons à la suite"),
            ];
            if heard_first {
                next.reverse();
            }
            for message in &next {
                engine.reply(message).await;
                sleep(Duration::from_millis(200)).await;
            }
            sleep(Duration::from_secs(2)).await;
            engine.reply(&hears(provider, "", "Let us move on")).await;
            sleep(Duration::from_secs(4)).await;
            let reports = unread(&mut engine.client.reports);
            let lines: Vec<_> = reports
                .iter()
                .filter_map(|report| Some((report.turn_id, report.line()?, &*report.source_text)))
                .collect();
            if lines
                != [
                    (0, "Thank you for coming", "Merci d'être venus"),
                    (1, "Let us move on", "Passons à la suite"),
                ]
            {
                wrong.push(format!(
                    "{provider:?}, heard first: {heard_first}: {lines:?}"
                ));
            }
            engine.client.cancel.cancel();
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A speaker who does not pause gets a line for every few sentences, whatever the engine closes
/// its lines on: a minute of it used to be one line. Only from an engine that is done with the
/// text, though. One that may still revise it closes its own.
#[tokio::test(start_paused = true)]
async fn fluent_speech_is_not_one_endless_line() {
    tick_clock();
    for provider in CLOUD {
        let mut engine = connect(provider).await;
        let mut said = String::from("Sentence 0");
        engine.reply(&hears(provider, "", &said)).await;
        for next in 1..=20 {
            // No pause, and never one message that ends where a sentence does.
            let last = format!(" words and stops. Sentence {next}");
            for words in [" has", " all of", " its", &last] {
                sleep(Duration::from_millis(300)).await;
                engine.reply(&hears(provider, &said, words)).await;
                said.push_str(words);
            }
        }
        sleep(Duration::from_millis(300)).await;
        let (mut lines, mut open) = (Vec::new(), String::new());
        for report in unread(&mut engine.client.reports) {
            match report.event {
                Event::Caption { text, final_: true } => lines.push(text),
                Event::Caption { text, .. } => open = text,
                _ => {}
            }
        }
        if matches!(provider, Provider::GeminiTranscribe | Provider::DeepL) {
            assert_eq!((lines.len(), &open), (0, &said), "{provider:?}");
            continue;
        }
        for line in &lines {
            assert!(line.starts_with("Sentence "), "{provider:?}: {line}");
            assert!(line.ends_with(" stops."), "{provider:?}: {line}");
            assert!(line.len() >= 160, "{provider:?}: {line}");
        }
        lines.push(open);
        for line in &lines {
            assert!(line.len() < 220, "{provider:?}: {line}");
        }
        assert_eq!(lines.join(" "), said, "{provider:?}");
        engine.client.cancel.cancel();
    }
}
