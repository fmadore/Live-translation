//! Original speech that gets no translation. An engine that sends the two apart shows what it
//! heard at once, and the translation joins it in the same line a few seconds later. OpenAI does
//! not translate speech that is already in the caption language, and says nothing of it: a passage
//! of that stayed in the open line until the next sentence that was translated, which then carried
//! all of it as its own original and began when the passage did, minutes early. So a sentence that
//! has waited too long for its translation is let go of, and what was said after it begins a line
//! of its own. Pure, like `turn_timer`: it is told the times, in ms since the session started.
//!
//! Only for text that is never revised (`RealtimeProtocol::APPENDS`).

use super::long_line::sentence_ends;

/// How long after a sentence its translation may still begin. OpenAI and Gemini follow by one to
/// three seconds, Qwen by three and a half.
const PATIENCE: u64 = 5_000;
/// The same for a translation that begins after speech was let go of. That speaker was using the
/// caption language, so it can only be of what was said last.
const PATIENCE_AFTER_NONE: u64 = 1_500;

/// The original speech of a line that has no caption yet, and when each piece of it was heard.
#[derive(Debug, Default)]
pub(super) struct Untranslated {
    /// Where each piece begins in the original, and when it came.
    pieces: Vec<(usize, u64)>,
    /// How much of the original they cover.
    len: usize,
    /// Whether the line follows speech that was let go of.
    let_go: bool,
}

impl Untranslated {
    /// The line has changed: `original` is its original speech, and `captioned` whether it has a
    /// caption by now. The answer is where to divide the original and when the rest of it was
    /// heard, if there is any before that to let go of.
    pub fn changed(&mut self, original: &str, captioned: bool, now: u64) -> Option<(usize, u64)> {
        if captioned && self.pieces.is_empty() {
            return None;
        }
        if original.len() > self.len {
            self.pieces.push((self.len, now));
            self.len = original.len();
        }
        let patience = if captioned && self.let_go {
            PATIENCE_AFTER_NONE
        } else {
            PATIENCE
        };
        let rest = self.overdue(original, patience, now).map(|end| {
            let at = original.len() - original[end..].trim_start().len();
            (at, self.heard_at(at))
        });
        if captioned {
            // Its translation has begun, and the line is no longer waiting for one.
            *self = Self::default();
        } else if let Some((at, heard)) = rest {
            self.pieces.retain(|&(from, _)| from > at);
            self.pieces.insert(0, (at, heard));
            for (from, _) in &mut self.pieces {
                *from -= at;
            }
            self.len -= at;
            self.let_go = true;
        }
        rest
    }

    /// Where the original ends that has waited for `patience`: after the last sentence that was
    /// over by then, or at a pause of `PATIENCE`, for speech without punctuation. Never after the
    /// newest sentence, which a translation that arrives is of at the least.
    fn overdue(&self, original: &str, patience: u64, now: u64) -> Option<usize> {
        let sentences = sentence_ends(original.trim_end())
            .into_iter()
            .filter(|&end| self.heard_at(end - 1) + patience <= now);
        let pauses = self
            .pieces
            .windows(2)
            .filter(|pair| pair[0].1 + PATIENCE <= pair[1].1)
            .map(|pair| pair[1].0);
        sentences.chain(pauses).max()
    }

    /// When the piece that holds this byte of the original came.
    fn heard_at(&self, byte: usize) -> u64 {
        let begun = self.pieces.partition_point(|&(from, _)| from <= byte);
        self.pieces[..begun].last().map_or(0, |&(_, heard)| heard)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{RealtimeProtocol, TurnAccumulator, TurnCounter, apply_caption};
    use crate::gemini::GeminiConfig;
    use crate::openai::OpenAiConfig;
    use crate::qwen::QwenConfig;
    use crate::timing::SessionClock;
    use crate::types::{Origin, TargetLanguage};

    /// The engines that send the original speech apart from its translation, and never revise it.
    #[derive(Clone, Copy, Debug)]
    enum Engine {
        OpenAi,
        Qwen,
        Gemini,
    }

    /// What the engine's server sends.
    enum Message<'a> {
        Heard(&'a str),
        Translated(&'a str),
    }
    use Message::{Heard, Translated};

    /// One caption as the windows get it.
    #[derive(Debug, PartialEq, Eq)]
    struct Shown {
        turn: u64,
        start_ms: u64,
        text: String,
        original: String,
    }

    impl Engine {
        fn message(self, message: &Message<'_>) -> String {
            match (self, message) {
                (Self::OpenAi, Heard(words)) => {
                    format!(r#"{{"type":"session.input_transcript.delta","delta":"{words}"}}"#)
                }
                (Self::OpenAi, Translated(words)) => {
                    format!(r#"{{"type":"session.output_transcript.delta","delta":"{words}"}}"#)
                }
                (Self::Qwen, Heard(words)) => format!(
                    r#"{{"type":"conversation.item.input_audio_transcription.delta","delta":"{words}"}}"#
                ),
                (Self::Qwen, Translated(words)) => {
                    format!(r#"{{"type":"response.text.delta","delta":"{words}"}}"#)
                }
                (Self::Gemini, Heard(words)) => {
                    format!(r#"{{"serverContent":{{"inputTranscription":{{"text":"{words}"}}}}}}"#)
                }
                (Self::Gemini, Translated(words)) => {
                    format!(r#"{{"serverContent":{{"outputTranscription":{{"text":"{words}"}}}}}}"#)
                }
            }
        }

        /// The captions its client makes of `messages`, each at its session time in ms.
        fn captions(self, messages: &[(u64, Message<'_>)]) -> Vec<Shown> {
            let (api_key, model, host) = ("key".into(), "model".into(), "host".into());
            let (origin, glossary) = (Origin::Microphone, Vec::new());
            let messages: Vec<(u64, String)> = messages
                .iter()
                .map(|(at, message)| (*at, self.message(message)))
                .collect();
            match self {
                Self::OpenAi => captions(
                    OpenAiConfig {
                        api_key,
                        model,
                        transcribe_model: "transcribe".into(),
                        host,
                        target_language_code: "en".into(),
                        origin,
                    },
                    &messages,
                ),
                Self::Qwen => captions(
                    QwenConfig {
                        api_key,
                        model,
                        host,
                        target: TargetLanguage::En,
                        glossary,
                        origin,
                    }
                    .into_client(),
                    &messages,
                ),
                Self::Gemini => captions(
                    GeminiConfig {
                        api_key,
                        model,
                        host,
                        target_language_code: "en".into(),
                        glossary,
                        origin,
                    }
                    .into_client(),
                    &messages,
                ),
            }
        }
    }

    fn captions<P: RealtimeProtocol>(mut client: P, messages: &[(u64, String)]) -> Vec<Shown> {
        let mut acc = TurnAccumulator::new(SessionClock::start(), 0, TurnCounter::default());
        let mut shown = Vec::new();
        for (at, message) in messages {
            acc.clock = SessionClock::at(*at);
            let mut outcome = client.handle_message(message, &mut acc);
            apply_caption::<P>(&mut outcome, &mut acc, |acc, _| {
                shown.push(Shown {
                    turn: acc.id,
                    // As `emit_caption` does. The clock runs on, so to the nearest second.
                    start_ms: *acc.started_ms.get_or_insert(*at) / 1_000 * 1_000,
                    text: acc.text.trim().to_string(),
                    original: acc.source.trim().to_string(),
                });
            });
        }
        shown
    }

    /// Two minutes of speech in the caption language, as OpenAI treats it: transcribed and not
    /// translated. Then a French sentence, whose translation has that sentence for its original
    /// and starts when it was spoken, not two minutes earlier.
    #[test]
    fn speech_that_needs_no_translation_does_not_pile_up_under_the_next_that_does() {
        for engine in [Engine::OpenAi, Engine::Qwen, Engine::Gemini] {
            // OpenAI writes the space before a word and Qwen after it. Gemini sends a second of
            // speech at a time, so one piece can end a sentence and begin the next.
            let (english, french) = match engine {
                Engine::OpenAi => (
                    [" This", " is in", " our", " English."],
                    [" Il", " faut voter."],
                ),
                Engine::Qwen => (
                    ["This ", "is in ", "our ", "English. "],
                    ["Il ", "faut voter. "],
                ),
                Engine::Gemini => (
                    [" is", " in the", " room's", " English. This"],
                    [" Il", " faut voter."],
                ),
            };
            // Four pieces in 3.6 seconds, then a pause of 1.4.
            let mut messages = Vec::new();
            for sentence in 0..24 {
                for (piece, words) in (0..).zip(english) {
                    messages.push((sentence * 5_000 + piece * 1_200, Heard(words)));
                }
            }
            let passage = messages.len();
            messages.push((120_000, Heard(french[0])));
            messages.push((121_000, Heard(french[1])));
            messages.push((121_500, Translated("We must")));
            messages.push((122_500, Translated(" vote")));
            let shown = engine.captions(&messages);

            for (caption, (at, _)) in shown.iter().zip(&messages[..passage]) {
                assert!(caption.original.len() < 80, "at {at} ms: {caption:?}");
                assert!(caption.start_ms + 11_000 > *at, "at {at} ms: {caption:?}");
            }
            assert!(shown.is_sorted_by_key(|caption| (caption.turn, caption.start_ms)));
            let last = shown.last().unwrap();
            let (original, start_ms) = match engine {
                Engine::Gemini => ("This Il faut voter.", 118_000),
                _ => ("Il faut voter.", 120_000),
            };
            assert_eq!((&*last.text, &*last.original), ("We must vote", original));
            assert_eq!(last.start_ms, start_ms, "{engine:?}");
        }
    }

    /// The rule must not touch speech that is translated, however slow the translation is.
    #[test]
    fn an_original_waits_for_a_slow_translation() {
        let shown = Engine::OpenAi.captions(&[
            (1_000, Heard(" Oui.")),
            (3_000, Heard(" Il faut voter")),
            (5_500, Heard(" demain. Et")),
            (5_900, Translated("Yes.")),
            // What is heard from now on stays in the line, as long as it is open.
            (20_000, Heard(" puis on")),
            (30_000, Heard(" verra.")),
            (30_100, Translated(" We must vote")),
        ]);
        let last = shown.last().unwrap();
        assert_eq!(last.text, "Yes. We must vote");
        assert_eq!(
            last.original,
            "Oui. Il faut voter demain. Et puis on verra."
        );
        assert_eq!((last.turn, last.start_ms), (0, 1_000));
    }

    /// A sentence is one however long it takes, and nothing follows the last one that could be
    /// what the translation is of.
    #[test]
    fn a_long_sentence_and_the_last_one_are_never_let_go_of() {
        let words = " et puis encore";
        let mut messages: Vec<_> = (0..20).map(|n| (n * 1_000, Heard(words))).collect();
        messages.push((20_000, Heard(" voilà.")));
        messages.push((60_000, Translated("And so on.")));
        let last = Engine::OpenAi.captions(&messages).pop().unwrap();
        assert_eq!(last.start_ms, 0);
        assert_eq!(last.original.len(), 20 * words.len() + " voilà.".len() - 1);
    }

    /// Speech that trails off has no full stop, and some scripts have none at all: a long pause
    /// says as much.
    #[test]
    fn a_long_pause_divides_speech_without_punctuation() {
        let last = Engine::OpenAi
            .captions(&[
                (0, Heard(" So I would")),
                (4_000, Heard(" say that")),
                (9_500, Heard(" Il faut voter")),
                (11_000, Translated("We must vote")),
            ])
            .pop()
            .unwrap();
        assert_eq!((last.start_ms, &*last.original), (9_000, "Il faut voter"));
    }
}
