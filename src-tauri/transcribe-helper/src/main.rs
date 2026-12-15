//! Live Translation's Cohere Transcribe 2, through transcribe.cpp.
//!
//! The app starts this program beside itself when a local session with a Cohere model begins,
//! sends it the model to load, then each window to decode, over standard input and output. It
//! speaks the Vulkan helper's protocol (`protocol.rs`, shared by path), so the app drives both
//! the same way. It answers each request in turn and ends when the app closes its input.
//!
//! It runs on the processor only. transcribe.cpp links its own ggml, which may not share a
//! program with whisper.cpp's, so Cohere never runs in the app itself; a fault here ends this
//! program, and the app reports it.

#[allow(dead_code)]
#[path = "../../whisper-vulkan/src/protocol.rs"]
mod protocol;

use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

use sha2::{Digest, Sha256};
use transcribe_cpp::{
    Backend, Model, ModelOptions, RunOptions, Session, SessionOptions, TimestampKind, Transcript,
};

use protocol::{Decode, RawSegment, Request, Response};

/// The architecture transcribe.cpp names Cohere Transcribe 2 by. Any other model is refused: the
/// app pins the files it downloads, and this program decodes no other family.
const ARCHITECTURE: &str = "cohere_v2";

/// Whisper's "no language detected" in the protocol's `language`: Cohere does not say which
/// language it heard.
const NO_LANGUAGE: i32 = -1;

fn main() -> ExitCode {
    // transcribe.cpp's own log is for its developers; the app reads only what fails.
    transcribe_cpp::disable_logging();
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    match serve(&mut input, &mut output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("transcribe-helper: {error}");
            ExitCode::FAILURE
        }
    }
}

struct Loaded {
    model: Model,
    /// Made on the first window, and again if the app asks for another number of threads.
    session: Option<(i32, Session)>,
}

/// Answer requests until the input ends. An error here is the stream itself breaking; a request
/// that fails is answered with `Failed`.
fn serve(input: &mut impl Read, output: &mut impl Write) -> io::Result<()> {
    let mut loaded: Option<Loaded> = None;
    while let Some(request) = protocol::receive::<Request>(input)? {
        let response = match request {
            Request::Load {
                path,
                bytes,
                sha256,
                ..
            } => {
                loaded = None;
                match load(&path, bytes, &sha256) {
                    Ok(model) => {
                        loaded = Some(model);
                        Response::Loaded {
                            device: "cpu".into(),
                            // No prompt: Cohere takes neither a context nor a vocabulary.
                            text_context: 0,
                        }
                    }
                    Err(message) => Response::Failed { message },
                }
            }
            Request::Tokenize { .. } => Response::Tokens { tokens: None },
            Request::Decode(decode) => {
                let samples = protocol::read_frame(input)?.ok_or_else(|| {
                    io::Error::new(io::ErrorKind::UnexpectedEof, "a window without samples")
                })?;
                let samples = protocol::bytes_to_samples(&samples)?;
                match loaded.as_mut() {
                    None => Response::Failed {
                        message: "No model is loaded".into(),
                    },
                    Some(model) => match model.decode(&decode, &samples) {
                        Ok(segments) => Response::Decoded {
                            segments,
                            language: NO_LANGUAGE,
                        },
                        Err(message) => Response::Failed { message },
                    },
                }
            }
        };
        protocol::send(output, &response)?;
    }
    Ok(())
}

/// The model at `path`, provided it is the pinned file.
fn load(path: &Path, bytes: u64, sha256: &str) -> Result<Loaded, String> {
    // Check size and stream-hash through Rust's filesystem API (which takes any Windows path)
    // before transcribe.cpp opens the file, without loading the ~1.31 GiB model into RAM.
    verify_file(path, bytes, sha256)?;
    let model = Model::load_with(
        path,
        &ModelOptions {
            backend: Backend::Cpu,
            ..Default::default()
        },
    )
    .map_err(|e| format!("Could not load the model: {e}"))?;
    if model.arch() != ARCHITECTURE {
        return Err(format!("Not a Cohere Transcribe model: {}", model.arch()));
    }
    Ok(Loaded {
        model,
        session: None,
    })
}

/// Check the file's length first, then stream it into SHA-256 in 64 KiB chunks so an oversized
/// or corrupt file is rejected without allocating a multi-hundred-megabyte buffer.
fn verify_file(path: &Path, bytes: u64, sha256: &str) -> Result<(), String> {
    let mut file =
        std::fs::File::open(path).map_err(|e| format!("Could not read the model: {e}"))?;
    let len = file
        .metadata()
        .map_err(|e| format!("Could not read the model: {e}"))?
        .len();
    if len != bytes {
        return Err("Cohere model integrity check failed".into());
    }
    let mut hasher = Sha256::new();
    let mut total = 0u64;
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Could not read the model: {e}"))?;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        if total > bytes {
            return Err("Cohere model integrity check failed".into());
        }
        hasher.update(&buf[..n]);
    }
    if total != bytes || hex(&hasher.finalize()) != sha256 {
        return Err("Cohere model integrity check failed".into());
    }
    Ok(())
}

impl Loaded {
    /// One window as segments in the Vulkan helper's terms.
    fn decode(&mut self, decode: &Decode, samples: &[f32]) -> Result<Vec<RawSegment>, String> {
        if decode.translate {
            return Err("Cohere Transcribe does not translate".into());
        }
        let threads = decode.threads.max(1);
        if self.session.as_ref().is_none_or(|(n, _)| *n != threads) {
            self.session = None;
            let session = self
                .model
                .session_with(&SessionOptions {
                    n_threads: threads,
                    ..Default::default()
                })
                .map_err(|e| format!("Could not prepare the model: {e}"))?;
            self.session = Some((threads, session));
        }
        let Some((_, session)) = self.session.as_mut() else {
            return Err("No session".into());
        };
        let transcript = session
            .run(
                samples,
                &RunOptions {
                    language: decode.language.clone(),
                    // Word times, to split the window into sentences: aligning them costs
                    // little beside the decoding itself.
                    timestamps: TimestampKind::Word,
                    ..Default::default()
                },
            )
            .map_err(|e| format!("Cohere failed: {e}"))?;
        Ok(segments(&transcript, samples.len()))
    }
}

/// The transcript as segments, in centiseconds from the window's start: one a sentence, timed by
/// its words, as whisper.cpp gives them. The app drops a sentence that ends inside what the
/// previous window already captioned and trims the words of one that straddles it, so sentences
/// rather than whole windows keep the second of overlap between windows from being doubled.
/// Each sentence's text is the transcript's own, spaces included: the words come without them.
/// Without word times, or with words the text does not hold in order, the whole text is one
/// segment over the whole window, which the app trims by its words.
fn segments(transcript: &Transcript, samples: usize) -> Vec<RawSegment> {
    let end_cs = i64::try_from(samples / 160).unwrap_or(i64::MAX);
    let sentences = sentences(transcript, end_cs);
    if !sentences.is_empty() {
        return sentences;
    }
    let text = transcript.text.trim();
    if text.is_empty() {
        return Vec::new();
    }
    vec![RawSegment {
        text: text.to_owned(),
        start_cs: 0,
        end_cs,
        no_speech: 0.0,
        mean_logprob: 0.0,
    }]
}

/// The transcript's sentences timed by their words; empty when the words cannot be placed.
fn sentences(transcript: &Transcript, end_cs: i64) -> Vec<RawSegment> {
    let text = transcript.text.as_str();
    // Each word's place in the text, in order: (start, end) in bytes, and its times.
    let mut placed = Vec::new();
    let mut cursor = 0;
    for word in &transcript.words {
        let found = word.text.trim();
        if found.is_empty() {
            continue;
        }
        let Some(at) = text[cursor..].find(found) else {
            return Vec::new();
        };
        let start = cursor + at;
        cursor = start + found.len();
        placed.push((start, cursor, word.t0_ms, word.t1_ms));
    }
    let mut sentences = Vec::new();
    let mut first = 0;
    for (i, &(start, end, _, t1_ms)) in placed.iter().enumerate() {
        let last = i + 1 == placed.len();
        if !ends_sentence(&text[start..end]) && !last {
            continue;
        }
        let (from, _, t0_ms, _) = placed[first];
        // The last sentence keeps whatever the text holds after its last word.
        let to = if last { text.len() } else { end };
        // A word timed past the window, as the model sometimes does, is held to its end.
        let start_cs = (t0_ms / 10).min(end_cs);
        sentences.push(RawSegment {
            text: text[from..to].trim().to_owned(),
            start_cs,
            end_cs: (t1_ms / 10).min(end_cs).max(start_cs),
            no_speech: 0.0,
            mean_logprob: 0.0,
        });
        first = i + 1;
    }
    sentences
}

/// Whether a word closes its sentence: a full stop, question or exclamation mark, in Latin,
/// Greek, Arabic or East Asian punctuation, with any closing quote after it.
fn ends_sentence(word: &str) -> bool {
    word.trim_end()
        .trim_end_matches(['"', '\'', '»', '”', '’', '」', '』', ')'])
        .ends_with(['.', '?', '!', '…', ';', '。', '？', '！', '؟'])
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Requests that need no model, through the real loop: decoding before any model is loaded
    /// fails and leaves the helper running for the next request, and the prompt is refused.
    #[test]
    fn requests_before_a_model_is_loaded_are_answered_not_fatal() {
        let mut input = Vec::new();
        protocol::send(&mut input, &Request::Decode(Decode::default())).unwrap();
        protocol::write_frame(&mut input, &protocol::samples_to_bytes(&[0.0; 16])).unwrap();
        protocol::send(
            &mut input,
            &Request::Tokenize {
                text: "IWAC".into(),
            },
        )
        .unwrap();
        let mut output = Vec::new();
        serve(&mut input.as_slice(), &mut output).unwrap();
        let mut answers = output.as_slice();
        assert!(matches!(
            protocol::receive::<Response>(&mut answers).unwrap(),
            Some(Response::Failed { .. })
        ));
        assert_eq!(
            protocol::receive::<Response>(&mut answers).unwrap(),
            Some(Response::Tokens { tokens: None })
        );
        assert_eq!(protocol::receive::<Response>(&mut answers).unwrap(), None);
    }

    #[test]
    fn a_model_that_is_not_the_pinned_file_is_refused_before_transcribe_reads_it() {
        let dir = std::env::temp_dir().join(format!("transcribe-helper-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("model.gguf");
        std::fs::write(&path, b"not a model").unwrap();
        let wrong_size = load(&path, 999, "0000").err().unwrap();
        assert!(wrong_size.contains("integrity"), "{wrong_size}");
        let refused = load(&path, 11, "0000").err().unwrap();
        assert!(refused.contains("integrity"), "{refused}");
        // The right digest of a file that is not a model reaches transcribe.cpp, which refuses it.
        let digest = hex(&Sha256::digest(b"not a model"));
        assert!(load(&path, 11, &digest).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_transcript_is_one_segment_over_the_window() {
        let transcript = Transcript {
            text: " Bonjour à tous. ".into(),
            ..Default::default()
        };
        let one = segments(&transcript, 32_000);
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].text, "Bonjour à tous.");
        assert_eq!((one[0].start_cs, one[0].end_cs), (0, 200));
        assert!(segments(&Transcript::default(), 32_000).is_empty());
    }

    #[test]
    fn timed_words_become_one_segment_a_sentence_with_the_text_s_own_spaces() {
        let word = |text: &str, t0_ms: i64, t1_ms: i64| transcribe_cpp::Word {
            text: text.into(),
            t0_ms,
            t1_ms,
            ..Default::default()
        };
        let transcript = Transcript {
            text: "Bonjour à tous. Ça va ? Oui".into(),
            words: vec![
                word("Bonjour", 100, 500),
                word("à", 500, 600),
                word("tous.", 600, 1_000),
                word("Ça", 1_500, 1_700),
                word("va", 1_700, 1_900),
                word("?", 1_900, 2_000),
                word("Oui", 2_000, 2_600),
            ],
            ..Default::default()
        };
        let timed = segments(&transcript, 32_000);
        let spans: Vec<(&str, i64, i64)> = timed
            .iter()
            .map(|s| (s.text.as_str(), s.start_cs, s.end_cs))
            .collect();
        // The last word's end is held to the window's two seconds.
        assert_eq!(
            spans,
            [
                ("Bonjour à tous.", 10, 100),
                ("Ça va ?", 150, 200),
                ("Oui", 200, 200)
            ]
        );
        // A sentence timed wholly past the window is held to its end too.
        let mut late = transcript.clone();
        for (word, t0_ms) in late
            .words
            .iter_mut()
            .skip(3)
            .zip([2_100, 2_200, 2_300, 2_400])
        {
            (word.t0_ms, word.t1_ms) = (t0_ms, t0_ms + 100);
        }
        let held: Vec<(i64, i64)> = segments(&late, 32_000)
            .iter()
            .map(|s| (s.start_cs, s.end_cs))
            .collect();
        assert_eq!(held, [(10, 100), (200, 200), (200, 200)]);
        // Words the text does not hold, in order: the whole text over the window.
        let mut shuffled = transcript.clone();
        shuffled.words.swap(0, 2);
        let whole = segments(&shuffled, 32_000);
        assert_eq!(whole.len(), 1);
        assert_eq!((whole[0].start_cs, whole[0].end_cs), (0, 200));
        // Greek's question mark is a semicolon; Arabic's and Chinese's have their own.
        assert!(ends_sentence("τι;") && ends_sentence("كيف؟") && ends_sentence("好。"));
        assert!(ends_sentence("«oui.»") && !ends_sentence("M,"));
    }

    /// The model on a recording, when a test machine has it: `TRANSCRIBE_HELPER_MODEL` names the
    /// pinned Cohere file. Run with `--ignored`; CI runs it with the cached model.
    #[test]
    #[ignore = "needs the Cohere model (TRANSCRIBE_HELPER_MODEL)"]
    fn cohere_decodes_the_french_rehearsal() {
        let model = std::env::var_os("TRANSCRIBE_HELPER_MODEL").expect("TRANSCRIBE_HELPER_MODEL");
        let data = std::fs::read(&model).unwrap();
        let sha256 = hex(&Sha256::digest(&data));
        let mut loaded = load(Path::new(&model), data.len() as u64, &sha256).unwrap();
        drop(data);
        let samples = rehearsal("rehearsal-fr.wav");
        let decode = Decode {
            language: Some("fr".into()),
            threads: 4,
            ..Decode::default()
        };
        let segments = loaded
            .decode(&decode, &samples[..samples.len().min(16_000 * 10)])
            .unwrap();
        eprintln!("{segments:?}");
        let text: String = segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        assert!(text.contains("enregistrement de répétition"), "{text}");
        assert!(segments.iter().all(|s| s.end_cs <= 1_000), "{segments:?}");
        assert!(
            loaded
                .decode(
                    &Decode {
                        translate: true,
                        ..decode
                    },
                    &samples
                )
                .is_err()
        );
    }

    /// A rehearsal fixture's samples: 16 kHz mono 16-bit WAV, from its `data` chunk on.
    fn rehearsal(name: &str) -> Vec<f32> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../resources/fixtures")
            .join(name);
        let bytes = std::fs::read(path).unwrap();
        let data = bytes.windows(4).position(|w| w == b"data").unwrap() + 8;
        let (samples, _) = bytes[data..].as_chunks::<2>();
        samples
            .iter()
            .map(|s| f32::from(i16::from_le_bytes(*s)) / 32_768.0)
            .collect()
    }
}
