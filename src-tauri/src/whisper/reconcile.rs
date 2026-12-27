//! What each recognised segment adds to the transcript. Pure: no model, no audio, so the
//! decisions at window boundaries can be tested directly.

pub use super::engine::RawSegment;
use crate::realtime::TurnCounter;

/// A caption ready for the transcript.
#[derive(Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: u64,
    pub turn: u64,
}

// whisper.cpp's own defaults (`no_speech_thold` 0.6, `logprob_thold` -1.0, as in OpenAI's
// reference implementation). whisper.cpp applies them to a whole decoding pass, averaging the
// log-probability over every token in the window, so one confident sentence can carry a weak
// trailing segment past it — the "Thank you." that Whisper invents over room noise. Applying the
// same pair to each segment drops that tail and nothing else: confident speech has a mean
// log-probability well above -1 however noisy the window is judged to be, so the window's
// no-speech score alone (the filter this replaces) can no longer drop it.
//
// With a chosen language the score is not this window's: whisper.cpp 1.8.3 reads it from a decoder
// output that it computes only to detect the language, and finds what the last window left, mostly 0.
const NO_SPEECH_THRESHOLD: f32 = 0.6;
const LOGPROB_THRESHOLD: f32 = -1.0;

fn is_silence(segment: &RawSegment) -> bool {
    segment.no_speech > NO_SPEECH_THRESHOLD && segment.mean_logprob < LOGPROB_THRESHOLD
}

/// Carries the last caption across windows, so the second of overlap between two windows is
/// captioned once and caption times only ever move forward.
pub struct Reconciler {
    /// Where each line's turn id comes from: the source's, so ids continue from the engine the
    /// source had before (`realtime::TurnCounter`).
    turns: TurnCounter,
    /// The turn a preview was shown under, which the next line replaces it in.
    shown: Option<u64>,
    previous_text: String,
    previous_end: u64,
    /// The words of the last line captioned, and how many lines in a row have said them since.
    last_said: Vec<String>,
    repeats: usize,
}

impl Default for Reconciler {
    /// A source's first engine: its first line is turn 1.
    fn default() -> Self {
        Self::continuing(TurnCounter::starting_at(1))
    }
}

impl Reconciler {
    /// Lines numbered from `turns`.
    pub fn continuing(turns: TurnCounter) -> Self {
        Self {
            turns,
            shown: None,
            previous_text: String::new(),
            previous_end: 0,
            last_said: Vec::new(),
            repeats: 0,
        }
    }

    /// `window_start_ms` is the window's capture time and `duration_ms` its real length; Whisper
    /// sees short windows padded, and timestamps in the padding are clamped back to the audio.
    #[cfg(test)]
    pub fn accept(
        &mut self,
        window_start_ms: u64,
        duration_ms: u64,
        segment: &RawSegment,
    ) -> Option<Line> {
        // A negative timestamp counts as the window's start.
        let at = |cs: i64| {
            let ms = u64::try_from(cs).unwrap_or(0).saturating_mul(10);
            window_start_ms + ms.min(duration_ms)
        };
        self.accept_timed(at(segment.start_cs), at(segment.end_cs), segment)
    }

    /// Reconcile a segment whose start and end times have already been mapped onto the
    /// session timeline (for example, through [`super::vad::Speech::original_start_ms`]). One
    /// that ends before it starts is taken to end where it starts.
    pub fn accept_timed(&mut self, start: u64, end: u64, segment: &RawSegment) -> Option<Line> {
        let end = end.max(start);
        let text = self.new_words(start, end, segment)?;
        // The same line a third time running is Whisper looping over noise, not a speaker:
        // people repeat themselves, but rarely three windows in a row.
        let said = words(&text);
        if said == self.last_said {
            self.repeats += 1;
        } else {
            self.last_said = said;
            self.repeats = 0;
        }
        if self.repeats >= 2 {
            self.previous_end = end;
            return None;
        }
        let turn = self.shown.take().unwrap_or_else(|| self.turns.next());
        let start = start.max(self.previous_end);
        let line = Line {
            text,
            start_ms: start,
            end_ms: end.max(start),
            turn,
        };
        self.previous_text = line.text.clone();
        self.previous_end = line.end_ms;
        Some(line)
    }

    /// What a segment says that has not been captioned yet, and from when, read as
    /// [`Self::accept_timed`] reads it but with nothing changed by it: of a window that is still
    /// being spoken, which will be read again.
    pub fn preview(&self, start: u64, end: u64, segment: &RawSegment) -> Option<(String, u64)> {
        let text = self.new_words(start, end.max(start), segment)?;
        Some((text, start.max(self.previous_end)))
    }

    /// The turn the window being spoken is shown under: the one its first line will have.
    pub fn turn_shown(&mut self) -> u64 {
        *self.shown.get_or_insert_with(|| self.turns.next())
    }

    /// The turn of a window that was shown but had no line in the end. Nothing else will replace
    /// what is on screen.
    pub fn turn_left(&mut self) -> Option<u64> {
        self.shown.take()
    }

    /// What of a segment is speech that no caption has yet.
    fn new_words(&self, start: u64, end: u64, segment: &RawSegment) -> Option<String> {
        if is_silence(segment) {
            return None;
        }
        // The last words of a window can have no length left: clamped to the audio, they start
        // and end where the line before them ended. They are still words nobody has read yet.
        let trailing = start == end && end == self.previous_end;
        if end <= self.previous_end && !trailing {
            return None;
        }
        // U+FFFD is what lossy decoding leaves of a broken byte sequence: nothing to read.
        let cleaned = segment.text.replace('\u{FFFD}', "");
        if is_credit(&cleaned) {
            return None;
        }
        let collapsed = collapse_repeats(cleaned.trim());
        let overlaps = start < self.previous_end || trailing;
        let text = trim_overlap(&self.previous_text, &collapsed, overlaps);
        (!text.is_empty()).then(|| text.to_owned())
    }
}

/// How near the end of a window its last word ends when the speaker was cut off in a sentence. With
/// Cohere Nano such a word ended within 20 ms of it, and one that did end its sentence, 100 ms before.
const CUT_OFF_MS: u64 = 50;

/// `text` without the full stop at its end, for the last line of a window cut while somebody was
/// speaking. Cohere closes whatever it is given as a sentence, so one cut in two read "what was.
/// left out". One that ended well before the cut keeps its own.
pub fn without_invented_stop(text: &str, end_ms: u64, window_end_ms: u64) -> &str {
    if end_ms + CUT_OFF_MS < window_end_ms || text.ends_with("..") {
        return text;
    }
    text.strip_suffix(['.', '。']).unwrap_or(text)
}

/// How many times running a word, or a group of words, is repeated before it counts as a loop:
/// Whisper's known failure on noise and silence, which people saying "non, non, non" do not reach.
const LOOP_WORD: usize = 6;
const LOOP_GROUP: usize = 4;
/// The longest group compared, in words. A word of a script written without spaces is often two
/// characters, so there a group may hold twice as many.
const LOOP_SPAN: usize = 8;

/// The text with a word said over and over, or a group of up to eight words, kept once. Words
/// repeated a few times, as people do, are left. In scripts written without spaces each character
/// counts as a word, as in `echo.rs`: "谢谢谢谢谢谢谢谢" is a loop. Ported from Kalamu's
/// `whisper.rs`.
fn collapse_repeats(text: &str) -> String {
    let all = tokens(text);
    let keys: Vec<String> = all.iter().map(|token| normalise(token.text)).collect();
    let span = if text.chars().any(unspaced) {
        2 * LOOP_SPAN
    } else {
        LOOP_SPAN
    };
    let mut out: Vec<&Token> = Vec::new();
    let mut i = 0;
    'words: while i < all.len() {
        for n in 1..=span {
            let needed = if n == 1 { LOOP_WORD } else { LOOP_GROUP };
            if i + n * needed > all.len() || keys[i..i + n].iter().all(String::is_empty) {
                continue;
            }
            let mut times = 1;
            while i + (times + 1) * n <= all.len()
                && keys[i + times * n..i + (times + 1) * n] == keys[i..i + n]
            {
                times += 1;
            }
            if times >= needed {
                out.extend(&all[i..i + n]);
                i += times * n;
                continue 'words;
            }
        }
        out.push(&all[i]);
        i += 1;
    }
    join(out)
}

/// A word as `collapse_repeats` compares it, with the punctuation that follows it.
pub(super) struct Token<'a> {
    pub(super) text: &'a str,
    /// Whether a space came before it; the words of an unspaced script join up again without.
    spaced: bool,
}

/// The words `tokens` split a text into, or those that are left of them, as text again.
pub(super) fn join<'a>(words: impl IntoIterator<Item = &'a Token<'a>>) -> String {
    let mut joined = String::new();
    for token in words {
        if token.spaced && !joined.is_empty() {
            joined.push(' ');
        }
        joined.push_str(token.text);
    }
    joined
}

/// The words of `text`: what lies between spaces, except that each letter of a script written
/// without spaces is a word of its own. Punctuation stays with the word before it, so text in
/// other scripts splits exactly as on whitespace.
pub(super) fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    for word in text.split_whitespace() {
        let mut start = 0;
        // Whether the word being read has a letter yet, and whether that letter belongs to an
        // unspaced script, so that only punctuation may follow it.
        let (mut lettered, mut closed) = (false, false);
        for (index, c) in word.char_indices() {
            if !c.is_alphanumeric() {
                continue;
            }
            if closed || (lettered && unspaced(c)) {
                out.push(Token {
                    text: &word[start..index],
                    spaced: start == 0,
                });
                start = index;
            }
            lettered = true;
            closed = unspaced(c);
        }
        out.push(Token {
            text: &word[start..],
            spaced: start == 0,
        });
    }
    out
}

/// Subtitle credits Whisper learnt from its training data and writes over silence or music.
fn is_credit(text: &str) -> bool {
    let text = text.trim().to_lowercase();
    text.contains("amara.org")
        || ["sous-titres réalisés", "sous-titrage st", "subtitles by"]
            .iter()
            .any(|credit| text.starts_with(credit))
}

/// A line's words as compared for a loop: case and punctuation dropped.
fn words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(normalise)
        .filter(|w| !w.is_empty())
        .collect()
}

/// Scripts written without spaces between words, where the only boundaries to compare on are
/// characters: Chinese, Japanese, Thai, Lao, Khmer, Myanmar and Tibetan. Korean uses spaces.
pub(crate) fn unspaced(c: char) -> bool {
    matches!(c,
        '\u{0E00}'..='\u{0EFF}' // Thai, Lao
        | '\u{0F00}'..='\u{0FFF}' // Tibetan
        | '\u{1000}'..='\u{109F}' // Myanmar
        | '\u{1780}'..='\u{17FF}' // Khmer
        | '\u{3000}'..='\u{30FF}' // CJK punctuation, Hiragana, Katakana
        | '\u{3100}'..='\u{312F}' // Bopomofo
        | '\u{31F0}'..='\u{31FF}' // Katakana extensions
        | '\u{3400}'..='\u{4DBF}' // CJK extension A
        | '\u{4E00}'..='\u{9FFF}' // CJK unified ideographs
        | '\u{F900}'..='\u{FAFF}' // CJK compatibility ideographs
        | '\u{FF66}'..='\u{FF9F}' // Half-width Katakana
        | '\u{20000}'..='\u{2FA1F}' // CJK extensions B onwards
    )
}

/// A word as compared across the boundary: case-folded, punctuation dropped, so "We," at the
/// start of one window matches "we" at the end of the last.
pub(super) fn normalise(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Remove from the start of `current` what `previous` already ended with. Only reconciles an
/// actual time overlap; a repeated phrase later in a meeting is valid.
pub fn trim_overlap<'a>(previous: &str, current: &'a str, overlaps: bool) -> &'a str {
    if !overlaps {
        return current;
    }
    // On the first letter: an opening "「" or "…" says nothing about the script.
    if current
        .chars()
        .find(|c| c.is_alphanumeric())
        .is_some_and(unspaced)
    {
        trim_characters(previous, current)
    } else {
        trim_words(previous, current)
    }
}

fn trim_words<'a>(previous: &str, current: &'a str) -> &'a str {
    let before: Vec<String> = previous
        .split_whitespace()
        .map(normalise)
        .filter(|w| !w.is_empty())
        .collect();
    // Each comparable word of `current` with the byte offset just past it; pure punctuation
    // ("—", "…") has nothing to compare and is skipped.
    let mut words = Vec::new();
    let mut rest = current;
    while let Some(start) = rest.find(|c: char| !c.is_whitespace()) {
        let word_len = rest[start..]
            .find(char::is_whitespace)
            .unwrap_or(rest.len() - start);
        let end = start + word_len;
        let word = normalise(&rest[start..end]);
        let offset = current.len() - rest.len() + end;
        if !word.is_empty() {
            words.push((word, offset));
        }
        rest = &rest[end..];
    }
    // Longest match first: with "yes yes" on both sides a one-word match would leave a "yes".
    for k in (1..=before.len().min(words.len())).rev() {
        let suffix = &before[before.len() - k..];
        if words[..k].iter().map(|(w, _)| w).eq(suffix.iter()) {
            let remainder = &current[words[k - 1].1..];
            // Drop punctuation left dangling at the cut: ", and then" reads as "and then".
            return remainder
                .trim_start_matches(|c: char| c.is_whitespace() || !c.is_alphanumeric());
        }
    }
    current
}

fn trim_characters<'a>(previous: &str, current: &'a str) -> &'a str {
    // Letters and digits only, as `trim_words` compares them: Whisper ends nearly every window
    // in these scripts with "。", "、" or "？", which no start of the next window would match.
    // Each letter comes with the byte offset just past it.
    fn letters(text: &str) -> Vec<(char, usize)> {
        text.char_indices()
            .filter(|(_, c)| c.is_alphanumeric())
            .flat_map(|(at, c)| {
                c.to_lowercase()
                    .map(move |lower| (lower, at + c.len_utf8()))
            })
            .collect()
    }
    let before: Vec<char> = letters(previous).into_iter().map(|(c, _)| c).collect();
    let after = letters(current);
    // Longest match first, all of `current` included: repeated characters such as "你好你好"
    // otherwise leave an extra "你好" at the next window boundary. Two characters is a word in
    // these scripts; one is too often a coincidence.
    for k in (2..=before.len().min(after.len())).rev() {
        if after[..k]
            .iter()
            .map(|(c, _)| c)
            .eq(&before[before.len() - k..])
        {
            // Drop punctuation left dangling at the cut: "、ですね" reads as "ですね".
            return current[after[k - 1].1..]
                .trim_start_matches(|c: char| c.is_whitespace() || !c.is_alphanumeric());
        }
    }
    current
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sentence_cut_in_two_loses_the_full_stop_nobody_said() {
        let at_the_cut = |text| without_invented_stop(text, 9_980, 10_000);
        assert_eq!(at_the_cut("and what was."), "and what was");
        assert_eq!(at_the_cut("说的话。"), "说的话");
        // What says more than that the text ended stays, and so does a sentence that had ended.
        assert_eq!(at_the_cut("and what was?"), "and what was?");
        assert_eq!(at_the_cut("and what was..."), "and what was...");
        assert_eq!(without_invented_stop("It was.", 9_900, 10_000), "It was.");
    }

    fn segment(text: &str, start_cs: i64, end_cs: i64) -> RawSegment {
        RawSegment {
            text: text.to_owned(),
            start_cs,
            end_cs,
            no_speech: 0.1,
            mean_logprob: -0.3,
        }
    }

    /// The first line of a window takes the place of what was shown of it, and the others follow.
    #[test]
    fn a_window_s_first_line_has_the_turn_its_preview_was_shown_under() {
        let mut reconciler = Reconciler::default();
        let first = reconciler.accept(0, 10_000, &segment("Good morning.", 0, 200));
        assert_eq!(first.map(|line| line.turn), Some(1));
        let so_far = segment("Welcome to", 250, 400);
        assert_eq!(
            reconciler.preview(2_500, 4_000, &so_far),
            Some(("Welcome to".to_owned(), 2_500))
        );
        assert_eq!((reconciler.turn_shown(), reconciler.turn_shown()), (2, 2));
        let turns: Vec<u64> = ["Welcome to the meeting.", "Please sit down."]
            .into_iter()
            .zip([(250, 500), (500, 700)])
            .filter_map(|(text, (from, to))| reconciler.accept(0, 10_000, &segment(text, from, to)))
            .map(|line| line.turn)
            .collect();
        assert_eq!(turns, [2, 3]);
        assert_eq!(reconciler.turn_left(), None);
        // Shown, but nothing was said in the end: its turn is given up, never given again.
        assert_eq!(reconciler.turn_shown(), 4);
        assert_eq!(reconciler.turn_left(), Some(4));
        let next = reconciler.accept(10_000, 10_000, &segment("Shall we?", 0, 100));
        assert_eq!(next.map(|line| line.turn), Some(5));
    }

    /// The second of overlap between two windows is in the preview of the later one as well.
    #[test]
    fn a_preview_leaves_out_what_is_captioned_already_and_changes_nothing() {
        let mut reconciler = Reconciler::default();
        reconciler.accept(0, 10_000, &segment("and then we went", 0, 1_000));
        let so_far = segment("we went to the sea", 0, 300);
        for _ in 0..2 {
            assert_eq!(
                reconciler.preview(9_000, 12_000, &so_far),
                Some(("to the sea".to_owned(), 10_000))
            );
        }
        let line = reconciler.accept_timed(9_000, 12_000, &so_far).unwrap();
        assert_eq!((line.text.as_str(), line.start_ms), ("to the sea", 10_000));
        // Silence and credits are no more shown than captioned.
        let quiet = RawSegment {
            no_speech: 0.9,
            mean_logprob: -1.4,
            ..segment("Thank you.", 0, 100)
        };
        assert_eq!(reconciler.preview(12_000, 13_000, &quiet), None);
        let credit = segment("Sous-titres réalisés par la communauté", 0, 100);
        assert_eq!(reconciler.preview(12_000, 13_000, &credit), None);
    }

    #[test]
    fn overlap_is_unicode_safe_and_does_not_remove_later_repetitions() {
        assert_eq!(
            trim_overlap("bonjour tout le monde", "tout le monde et bienvenue", true),
            "et bienvenue"
        );
        assert_eq!(trim_overlap("你好世界朋友", "世界朋友再见", true), "再见");
        assert_eq!(trim_overlap("yes yes", "yes yes", false), "yes yes");
    }

    #[test]
    fn complete_overlap_wins_over_a_repeated_partial_suffix() {
        assert_eq!(trim_overlap("yes yes", "yes yes", true), "");
        assert_eq!(trim_overlap("il dit oui oui", "oui oui", true), "");
        assert_eq!(trim_overlap("你好你好你好", "你好你好", true), "");
    }

    #[test]
    fn overlap_matches_whole_words_not_fragments_of_them() {
        // Matching characters turned this into "we go": "here" is the end of "there".
        assert_eq!(
            trim_overlap("and then we went there", "here we go", true),
            "here we go"
        );
        assert_eq!(
            trim_overlap("a seaside", "side by side", true),
            "side by side"
        );
    }

    #[test]
    fn overlap_ignores_case_and_punctuation() {
        assert_eq!(
            trim_overlap("and so we", "We will start now.", true),
            "will start now."
        );
        assert_eq!(
            trim_overlap("bonjour tout le monde.", "Monde, et bienvenue", true),
            "et bienvenue"
        );
        assert_eq!(
            trim_overlap("C'est l'heure.", "l’heure — on commence", true),
            "on commence"
        );
        assert_eq!(trim_overlap("Thanks, everyone!", "Everyone.", true), "");
    }

    #[test]
    fn scripts_without_spaces_fall_back_to_characters() {
        assert_eq!(
            trim_overlap("今日はいい天気", "いい天気ですね", true),
            "ですね"
        );
        assert_eq!(trim_overlap("สวัสดีครับ", "ครับวันนี้", true), "วันนี้");
        // One shared character is not enough to call it a repeat.
        assert_eq!(trim_overlap("我们", "们好", true), "们好");
    }

    #[test]
    fn punctuation_does_not_hide_an_overlap_in_scripts_without_spaces() {
        assert_eq!(
            trim_overlap("我们今天讨论预算。", "讨论预算，然后休息", true),
            "然后休息"
        );
        assert_eq!(
            trim_overlap("今日はいい天気。", "いい天気ですね", true),
            "ですね"
        );
        assert_eq!(
            trim_overlap("今日はいい天気。", "「いい天気」、ですね", true),
            "ですね"
        );
        assert_eq!(trim_overlap("สวัสดีครับ!", "ครับ วันนี้", true), "วันนี้");
        assert_eq!(trim_overlap("你好你好。", "你好你好。", true), "");
        // Punctuation does not count towards the two characters either.
        assert_eq!(trim_overlap("我们。", "们，好", true), "们，好");

        let mut reconciler = Reconciler::default();
        reconciler
            .accept(0, 10_000, &segment("今日はいい天気。", 600, 1_000))
            .unwrap();
        let line = reconciler
            .accept(9_000, 10_000, &segment("いい天気ですね。", 0, 300))
            .unwrap();
        assert_eq!(line.text, "ですね。");
    }

    #[test]
    fn character_loops_are_cut_back_in_scripts_without_spaces() {
        // Chinese.
        assert_eq!(collapse_repeats("谢谢谢谢谢谢谢谢谢谢"), "谢");
        assert_eq!(
            collapse_repeats("他说谢谢大家谢谢大家谢谢大家谢谢大家谢谢大家。"),
            "他说谢谢大家"
        );
        assert_eq!(collapse_repeats("好好好，我知道了。"), "好好好，我知道了。");
        // Japanese: a ten-character phrase is a group of five words or so.
        assert_eq!(
            collapse_repeats(
                "ありがとうございますありがとうございますありがとうございますありがとうございます"
            ),
            "ありがとうございます"
        );
        assert_eq!(
            collapse_repeats("はいはいはい、わかりました。"),
            "はいはいはい、わかりました。"
        );
        // Thai.
        assert_eq!(collapse_repeats("ครับครับครับครับครับ"), "ครับ");
        assert_eq!(collapse_repeats("ดีดี ครับครับ ขอบคุณ"), "ดีดี ครับครับ ขอบคุณ");
        // Spaces around words of other scripts are kept as they were.
        assert_eq!(collapse_repeats("我用 iPhone 拍照"), "我用 iPhone 拍照");
    }

    #[test]
    fn segment_times_are_clamped_to_the_audio_and_never_go_backwards() {
        let mut reconciler = Reconciler::default();
        // Padding: a 600 ms window reports a segment running to 1 s.
        let line = reconciler
            .accept(5_000, 600, &segment("short phrase", 0, 100))
            .unwrap();
        assert_eq!((line.start_ms, line.end_ms, line.turn), (5_000, 5_600, 1));
        // Negative timestamps are read as the window start.
        let line = reconciler
            .accept(6_000, 10_000, &segment("next", -5, 200))
            .unwrap();
        assert_eq!((line.start_ms, line.end_ms, line.turn), (6_000, 8_000, 2));
        // A segment ending before the last caption ended adds nothing.
        assert!(
            reconciler
                .accept(6_500, 10_000, &segment("old", 0, 100))
                .is_none()
        );
        // One that starts inside the last caption is moved to its end.
        let line = reconciler
            .accept(7_000, 10_000, &segment("later", 50, 300))
            .unwrap();
        assert_eq!((line.start_ms, line.end_ms), (8_000, 10_000));
    }

    /// #371: the Cohere helper's own shape, two sentences whose ends are both held to the
    /// window's. The second has no length left, and used to be dropped for it.
    #[test]
    fn a_trailing_segment_clamped_to_the_same_end_keeps_its_words() {
        let mut reconciler = Reconciler::default();
        reconciler
            .accept(0, 2_000, &segment("Ça va ?", 150, 200))
            .unwrap();
        let line = reconciler
            .accept(0, 2_000, &segment("Oui", 200, 200))
            .unwrap();
        assert_eq!(
            (line.text.as_str(), line.start_ms, line.end_ms, line.turn),
            ("Oui", 2_000, 2_000, 2)
        );
        // The same words heard again there are the overlap, not new ones.
        assert!(
            reconciler
                .accept(0, 2_000, &segment("Oui.", 200, 200))
                .is_none()
        );
        // The next window's lines carry on from there.
        let line = reconciler
            .accept(1_000, 10_000, &segment("On commence.", 50, 300))
            .unwrap();
        assert_eq!((line.start_ms, line.end_ms), (2_000, 4_000));
    }

    /// A segment whose end comes before its start cannot pull the next line's start back.
    #[test]
    fn an_inverted_segment_does_not_move_time_backwards() {
        let mut reconciler = Reconciler::default();
        let line = reconciler
            .accept_timed(5_000, 4_000, &segment("inverted", 0, 0))
            .unwrap();
        assert_eq!((line.start_ms, line.end_ms), (5_000, 5_000));
        let line = reconciler
            .accept_timed(4_500, 6_000, &segment("next", 0, 0))
            .unwrap();
        assert_eq!((line.start_ms, line.end_ms), (5_000, 6_000));
    }

    #[test]
    fn the_second_of_overlap_between_windows_is_captioned_once() {
        let mut reconciler = Reconciler::default();
        reconciler
            .accept(0, 10_000, &segment(" and then we went there", 600, 1_000))
            .unwrap();
        // The next window starts a second earlier and hears the same last words.
        let line = reconciler
            .accept(
                9_000,
                10_000,
                &segment(" We went there, and here we go", 0, 300),
            )
            .unwrap();
        assert_eq!(line.text, "and here we go");
        assert_eq!(line.start_ms, 10_000);
        // A segment that is nothing but the overlap is dropped without advancing the turn.
        let mut reconciler = Reconciler::default();
        reconciler.accept(0, 10_000, &segment("yes yes", 800, 1_000));
        assert!(
            reconciler
                .accept(9_000, 10_000, &segment("Yes, yes.", 0, 150))
                .is_none()
        );
        let line = reconciler
            .accept(9_000, 10_000, &segment("no", 150, 200))
            .unwrap();
        assert_eq!(line.turn, 2);
    }

    #[test]
    fn invalid_utf8_leaves_readable_text_and_never_an_empty_caption() {
        let mut reconciler = Reconciler::default();
        let line = reconciler
            .accept(0, 5_000, &segment("caf\u{FFFD} au lait", 0, 100))
            .unwrap();
        assert_eq!(line.text, "caf au lait");
        assert!(
            reconciler
                .accept(0, 5_000, &segment(" \u{FFFD}\u{FFFD} ", 100, 200))
                .is_none()
        );
    }

    #[test]
    fn loops_are_cut_back_and_what_people_say_twice_is_kept() {
        assert_eq!(
            collapse_repeats("Il a dit merci merci merci merci merci merci merci."),
            "Il a dit merci"
        );
        assert_eq!(
            collapse_repeats("on y va, on y va, on y va, on y va, on y va et puis"),
            "on y va, et puis"
        );
        assert_eq!(
            collapse_repeats("non, non, non, je ne crois pas"),
            "non, non, non, je ne crois pas"
        );
        let mut reconciler = Reconciler::default();
        let looped = reconciler
            .accept(
                0,
                5_000,
                &segment("thank you thank you thank you thank you thank you", 0, 100),
            )
            .unwrap();
        assert_eq!(looped.text, "thank you");
    }

    #[test]
    fn subtitle_credits_are_dropped() {
        let mut reconciler = Reconciler::default();
        for credit in [
            "Sous-titres réalisés par la communauté d'Amara.org",
            " Subtitles by the Amara.org community",
            "Sous-titrage ST' 501",
        ] {
            assert!(
                reconciler
                    .accept(0, 5_000, &segment(credit, 0, 100))
                    .is_none()
            );
        }
        assert!(
            reconciler
                .accept(0, 5_000, &segment("Merci à Amara pour son exposé", 0, 100))
                .is_some()
        );
    }

    #[test]
    fn the_same_line_a_third_time_running_is_dropped() {
        let mut reconciler = Reconciler::default();
        let mut shown = Vec::new();
        for (i, text) in ["Merci.", "Merci.", "merci", "Merci !", "Au revoir."]
            .iter()
            .enumerate()
        {
            let start = i as u64 * 10_000;
            if let Some(line) = reconciler.accept(start, 10_000, &segment(text, 0, 100)) {
                shown.push(line.text);
            }
        }
        assert_eq!(shown, ["Merci.", "Merci.", "Au revoir."]);
    }

    #[test]
    fn only_unlikely_text_in_a_window_judged_silent_is_dropped() {
        let mut reconciler = Reconciler::default();
        let judged = |text: &str, no_speech: f32, mean_logprob: f32| RawSegment {
            no_speech,
            mean_logprob,
            ..segment(text, 0, 100)
        };
        // The window looks like noise and the model was unsure: a hallucination.
        assert!(
            reconciler
                .accept(0, 5_000, &judged("Thank you.", 0.9, -1.4))
                .is_none()
        );
        // The same window score with confident text is speech, and kept.
        assert!(
            reconciler
                .accept(0, 5_000, &judged("Merci à tous", 0.9, -0.2))
                .is_some()
        );
        // Unsure text in a window that clearly holds speech is kept too.
        assert!(
            reconciler
                .accept(1_000, 5_000, &judged("mumbled", 0.2, -1.6))
                .is_some()
        );
    }
}
