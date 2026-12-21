//! The program around a helper's engine: the requests it answers over its standard input and
//! output, one at a time, until the app closes its input. Both helpers run this loop; each brings
//! only its [`Engine`].

use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

use crate::protocol::{self, Decode, RawSegment, Request, Response};

/// A loaded model, and what the app may ask of it. An error is the sentence the app gets in
/// `Failed`; the helper goes on to the next request.
pub trait Engine: Sized {
    /// The model at `path`, provided it is `bytes` long with this SHA-256. `allow_software` is
    /// for an engine that chooses a graphics processor.
    fn load(path: &Path, bytes: u64, sha256: &str, allow_software: bool) -> Result<Self, String>;

    /// Where it decodes, as the device's driver names it.
    fn device(&self) -> &str;

    /// How many tokens of prompt and text the model takes; zero without a prompt.
    fn text_context(&self) -> i32;

    /// `text` as the model's tokens, for the names-and-terms prompt; `None` when it takes none.
    fn tokenize(&self, text: &str) -> Option<Vec<i32>>;

    /// One window's segments, and the language it was decoded in.
    fn decode(
        &mut self,
        decode: &Decode,
        samples: &[f32],
    ) -> Result<(Vec<RawSegment>, i32), String>;
}

/// The helper's `main`: serve the app over the standard streams. What broke them goes to
/// standard error after `program`'s name, where the app looks for the reason.
pub fn run<E: Engine>(program: &str) -> ExitCode {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    match serve::<E>(&mut input, &mut output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{program}: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Answer requests until the input ends. An error here is the stream itself breaking; a request
/// that fails is answered with `Failed`.
fn serve<E: Engine>(input: &mut impl Read, output: &mut impl Write) -> io::Result<()> {
    let mut loaded: Option<E> = None;
    while let Some(request) = protocol::receive::<Request>(input)? {
        let response = match request {
            Request::Load {
                path,
                bytes,
                sha256,
                allow_software,
            } => {
                // Release the previous model first: two may not fit on the device.
                loaded = None;
                match E::load(&path, bytes, &sha256, allow_software) {
                    Ok(model) => {
                        let response = Response::Loaded {
                            device: model.device().to_owned(),
                            text_context: model.text_context(),
                        };
                        loaded = Some(model);
                        response
                    }
                    Err(message) => Response::Failed { message },
                }
            }
            Request::Tokenize { text } => Response::Tokens {
                tokens: loaded.as_ref().and_then(|model| model.tokenize(&text)),
            },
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
                        Ok((segments, language)) => Response::Decoded { segments, language },
                        Err(message) => Response::Failed { message },
                    },
                }
            }
        };
        protocol::send(output, &response)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::path::PathBuf;

    use super::*;

    thread_local! {
        /// How many of this thread's models are loaded at once.
        static LOADED: Cell<u32> = const { Cell::new(0) };
    }

    /// Loads any file but an empty one, takes a token a byte and refuses to translate.
    struct Fake(String);

    impl Drop for Fake {
        fn drop(&mut self) {
            LOADED.set(LOADED.get() - 1);
        }
    }

    impl Engine for Fake {
        fn load(path: &Path, bytes: u64, _: &str, _: bool) -> Result<Self, String> {
            if bytes == 0 {
                return Err("an empty model".into());
            }
            assert_eq!(LOADED.get(), 0, "the previous model was still loaded");
            LOADED.set(1);
            Ok(Self(path.display().to_string()))
        }
        fn device(&self) -> &str {
            &self.0
        }
        fn text_context(&self) -> i32 {
            448
        }
        fn tokenize(&self, text: &str) -> Option<Vec<i32>> {
            Some(text.bytes().map(i32::from).collect())
        }
        fn decode(
            &mut self,
            decode: &Decode,
            samples: &[f32],
        ) -> Result<(Vec<RawSegment>, i32), String> {
            if decode.translate {
                return Err("cannot translate".into());
            }
            let segment = RawSegment {
                text: format!("{} samples", samples.len()),
                start_cs: 0,
                end_cs: 1,
                no_speech: 0.0,
                mean_logprob: 0.0,
            };
            Ok((vec![segment], 7))
        }
    }

    fn load(name: &str, bytes: u64) -> Request {
        Request::Load {
            path: PathBuf::from(name),
            bytes,
            sha256: String::new(),
            allow_software: false,
        }
    }

    /// The answers to `requests`, each `Decode` followed by a window of 16 samples.
    fn answers(requests: &[Request]) -> Vec<Response> {
        let mut input = Vec::new();
        for request in requests {
            protocol::send(&mut input, request).unwrap();
            if matches!(request, Request::Decode(_)) {
                let samples = protocol::samples_to_bytes(&[0.0; 16]);
                protocol::write_frame(&mut input, &samples).unwrap();
            }
        }
        let mut output = Vec::new();
        serve::<Fake>(&mut input.as_slice(), &mut output).unwrap();
        let mut output = output.as_slice();
        std::iter::from_fn(|| protocol::receive(&mut output).unwrap()).collect()
    }

    fn failed(message: &str) -> Response {
        Response::Failed {
            message: message.into(),
        }
    }

    #[test]
    fn requests_before_a_model_is_loaded_are_answered_not_fatal() {
        let tokenize = Request::Tokenize {
            text: "IWAC".into(),
        };
        assert_eq!(
            answers(&[Request::Decode(Decode::default()), tokenize]),
            [
                failed("No model is loaded"),
                Response::Tokens { tokens: None }
            ]
        );
    }

    #[test]
    fn a_model_answers_until_another_replaces_it_and_a_failure_ends_nothing() {
        let translate = Decode {
            translate: true,
            ..Decode::default()
        };
        let responses = answers(&[
            load("first", 1),
            Request::Tokenize { text: "A".into() },
            Request::Decode(translate),
            Request::Decode(Decode::default()),
            // The first model is dropped before the second loads, as `Fake::load` checks.
            load("second", 1),
            load("empty", 0),
            Request::Decode(Decode::default()),
        ]);
        assert_eq!(
            responses[0],
            Response::Loaded {
                device: "first".into(),
                text_context: 448
            }
        );
        assert_eq!(
            responses[1],
            Response::Tokens {
                tokens: Some(vec![65])
            }
        );
        assert_eq!(responses[2], failed("cannot translate"));
        assert!(matches!(
            &responses[3],
            Response::Decoded { segments, language: 7 } if segments[0].text == "16 samples"
        ));
        assert!(matches!(&responses[4], Response::Loaded { device, .. } if device == "second"));
        assert_eq!(responses[5], failed("an empty model"));
        // A load that failed leaves no model, not the one before it.
        assert_eq!(responses[6], failed("No model is loaded"));
        assert_eq!(responses.len(), 7);
    }

    #[test]
    fn a_window_whose_samples_never_come_is_a_broken_stream() {
        let mut input = Vec::new();
        protocol::send(&mut input, &Request::Decode(Decode::default())).unwrap();
        assert!(serve::<Fake>(&mut input.as_slice(), &mut Vec::new()).is_err());
    }
}
