//! Where a line closes when the speaker does not pause. An engine that closes its lines at a
//! pause makes one line of a minute of fluent speech, whose sentences follow each other within
//! half a second: a subtitle that long fills the overlay and is one cue in SRT and VTT. So once a
//! line is long, it closes where a sentence has ended and the next has begun. Pure, like
//! `turn_timer`, so every rule is tested on plain text.
//!
//! Only for text that is never revised (`RealtimeProtocol::APPENDS`).

use super::wire::{CLOSING_MARKS, SENTENCE_ENDERS};

/// How long a line is before the end of a sentence closes it, in `columns`: two or three short
/// sentences, about ten seconds of speech.
const LONG_LINE: usize = 160;

/// The sentence enders of scripts written without spaces. Chinese and Japanese put no space
/// after them, so any following character confirms the sentence has ended. Every other ender
/// ends one only when whitespace follows, so `3.5` and `e.g` inside a word do not.
const FULL_WIDTH_TERMINATORS: [char; 3] = ['。', '！', '？'];

/// Where to close `line`, as a byte offset: after the first sentence to end past `LONG_LINE`,
/// once a new one follows it. `None` while the line is short or its sentence goes on.
pub(super) fn long_line_end(line: &str) -> Option<usize> {
    // Never fewer bytes than columns, and the only step for the short lines most are.
    if line.len() < LONG_LINE {
        return None;
    }
    sentence_ends(line).into_iter().find(|&end| {
        let (said, next) = line.split_at(end);
        columns(said) >= LONG_LINE && begins_sentence(next) && !may_go_on(said)
    })
}

/// A length that compares across scripts: a Chinese, Japanese or Korean character takes the room
/// of two letters, and says at least as much.
fn columns(text: &str) -> usize {
    text.chars()
        .map(|c| if c >= '\u{2E80}' { 2 } else { 1 })
        .sum()
}

/// Whether `next` can begin a sentence. A small letter goes on with the last one (`U.S. policy`),
/// and so may a number (`p. 12`). A script without capitals has only its punctuation to go by.
fn begins_sentence(next: &str) -> bool {
    next.chars()
        .find(|c| c.is_alphanumeric())
        .is_some_and(|c| !c.is_lowercase() && !c.is_numeric())
}

/// Whether the mark that ends `said` may stand inside a sentence, even before a capital: an
/// ellipsis, or the full stop of an abbreviation (`Dr.`, `U.S.`), an initial (`J.`) or an ordinal
/// (`3. Oktober`). Told by a short word, so `Bob.` counts too, and the line then closes at the next
/// sentence instead.
fn may_go_on(said: &str) -> bool {
    let said = said.trim_end_matches(CLOSING_MARKS);
    let Some(said) = said.strip_suffix('.') else {
        return said.ends_with('…');
    };
    let word = said.rsplit(char::is_whitespace).next().unwrap_or_default();
    let letters: Vec<char> = word.chars().filter(|c| c.is_alphanumeric()).collect();
    let [first, rest @ ..] = letters.as_slice() else {
        return true;
    };
    word.contains('.')
        || rest.is_empty()
        || rest.len() < 4 && (first.is_uppercase() || first.is_numeric())
}

/// The byte offset just past each confirmed sentence end in `text`, in order: a run of
/// terminators and closing marks followed by whitespace, or by anything at all when the run
/// holds a full-width terminator. A terminator at the very end confirms nothing yet.
pub(crate) fn sentence_ends(text: &str) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if !SENTENCE_ENDERS.contains(&c) {
            continue;
        }
        let mut full_width = FULL_WIDTH_TERMINATORS.contains(&c);
        // `?!`, `...` and `.”` are one sentence end, after their last mark.
        let mut end = at + c.len_utf8();
        while let Some(&(next_at, next)) = chars.peek() {
            if !(SENTENCE_ENDERS.contains(&next) || CLOSING_MARKS.contains(&next)) {
                break;
            }
            full_width |= FULL_WIDTH_TERMINATORS.contains(&next);
            end = next_at + next.len_utf8();
            chars.next();
        }
        if chars
            .peek()
            .is_some_and(|&(_, next)| full_width || next.is_whitespace())
        {
            ends.push(end);
        }
    }
    ends
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sentence long enough to close on.
    fn long() -> String {
        let sentence = format!("{}and on.", "and so we went on ".repeat(9));
        assert!((LONG_LINE..LONG_LINE + 20).contains(&sentence.len()));
        sentence
    }

    #[test]
    fn a_short_line_is_left_whole_whatever_it_holds() {
        for line in [
            "Dr. Smith is here. He speaks next. Then we vote. Any questions?",
            "It grew by 3.5 percent. Not bad.",
            "U.S. policy has changed. We all know that. It",
            "I thought… Well, never mind. Go on.",
            "始めましょう。次に予算を見ます。そのあと質問を受けます。では",
            "هل أنتم مستعدون؟ حسنا. لنبدأ الآن. أولا",
        ] {
            assert_eq!(long_line_end(line), None, "{line}");
        }
    }

    #[test]
    fn a_long_line_closes_after_its_sentence_once_the_next_begins() {
        let long = long();
        for going_on in ["", " "] {
            let line = format!("{long}{going_on}");
            assert_eq!(long_line_end(&line), None, "nothing follows yet");
        }
        for next in [" Then", " “Then", " ¿Qué", " Ça", " मैं"] {
            let line = format!("{long}{next}");
            assert_eq!(long_line_end(&line), Some(long.len()), "{next}");
        }
        for ended in [
            "Really?",
            "Stop!",
            "He said \"stop.\"",
            "It ended in Berlin.",
        ] {
            let said = format!("{long} {ended}");
            // Past the first of the two, which is long enough on its own.
            assert_eq!(long_line_end(&format!("{said} So")), Some(long.len()));
            let first = format!("{} {ended}", &long[..long.len() - 1]);
            assert_eq!(long_line_end(&format!("{first} So")), Some(first.len()));
        }
    }

    /// A mark in the middle of a sentence does not close even a long line.
    #[test]
    fn a_long_line_is_not_closed_inside_a_sentence() {
        let long = long();
        let going_on = long.strip_suffix('.').unwrap();
        for rest in [
            "with Dr. Smith",
            "with (Mr. Jones)",
            "with Prof. Weber",
            "by J. K. Rowling",
            "on U.S. policy",
            "in the U.S. Congress",
            "e.g. Paris",
            "on page p. 12",
            "am 3. Oktober",
            "3.5 percent",
            "but… Alice",
            "but... Alice",
            "yes?' he said",
        ] {
            let line = format!("{going_on} {rest}");
            assert_eq!(long_line_end(&line), None, "{rest}");
        }
    }

    /// Eighty characters of Chinese are as long as 160 letters, and end without a space.
    #[test]
    fn a_line_in_wide_characters_is_long_at_half_as_many() {
        let sentence = format!("{}。", "我们继续讨论预算问题".repeat(4));
        let (short, long) = (sentence.clone(), sentence.repeat(2));
        assert_eq!(long_line_end(&format!("{short}接下来")), None);
        assert_eq!(long_line_end(&format!("{long}接下来")), Some(long.len()));
    }

    /// A closing corner bracket after a full stop belongs to the sentence, which ends after it
    /// with no space needed.
    #[test]
    fn a_full_stop_inside_corner_brackets_ends_the_sentence_after_them() {
        assert_eq!(
            sentence_ends("「始めましょう。」次に"),
            ["「始めましょう。」".len()]
        );
        // Without a space after it, a Latin full stop confirms nothing.
        assert!(sentence_ends("「Start.」Next").is_empty());
    }

    #[test]
    fn the_unspaced_terminators_are_sentence_enders() {
        for c in FULL_WIDTH_TERMINATORS {
            assert!(SENTENCE_ENDERS.contains(&c), "{c}");
        }
    }
}
