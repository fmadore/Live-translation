//! One definition of sentence-ending punctuation, shared by the core (`realtime::wire`,
//! `zoom::publish`) and the Cohere helper (`transcribe-helper`).

/// The marks that end a sentence: Latin, Chinese and Japanese (full width), Arabic, Devanagari
/// and the Unicode Greek question mark (`;`, U+037E). One table for every caller, so where the
/// realtime engines close a turn (`ends_sentence`), where the Cohere helper splits sentences,
/// and where Zoom captions are cut (`zoom::publish`) cannot disagree.
pub const SENTENCE_ENDERS: [char; 10] =
    ['.', '?', '!', '…', '。', '？', '！', '؟', '।', '\u{037E}'];

/// Closing quotes and brackets, which belong to the sentence they close: `He said "Stop."`
/// and `「始めましょう。」` end where their last mark does.
pub const CLOSING_MARKS: [char; 11] = ['"', '\'', '”', '’', '»', ')', ']', '」', '』', '）', '】'];

/// Whether `text` contains a Greek letter (Basic Greek or Greek Extended). Greek keyboards and
/// models typically emit ASCII `;` rather than U+037E as the question mark, while in Latin
/// scripts `;` is a semicolon and must not cut a sentence.
fn has_greek(text: &str) -> bool {
    text.chars()
        .any(|c| matches!(c, '\u{0370}'..='\u{03FF}' | '\u{1F00}'..='\u{1FFF}'))
}

/// Whether the text ends a sentence, closing quotes and brackets aside, and the (often
/// non-breaking) space French sets before them. Mistral holds a line open until one ends;
/// DeepL closes a line when its concluded translation reaches one; `transcribe-helper` splits
/// word-timed transcripts into sentences on the same rule.
pub fn ends_sentence(text: &str) -> bool {
    let trimmed = text.trim_end_matches(|c: char| c.is_whitespace() || CLOSING_MARKS.contains(&c));
    trimmed.ends_with(SENTENCE_ENDERS) || (trimmed.ends_with(';') && has_greek(trimmed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greek_semicolon_ends_sentence_but_latin_semicolon_does_not() {
        assert!(ends_sentence("Τι κάνεις;"));
        assert!(ends_sentence("Τι\u{037E}"));
        assert!(ends_sentence("« Bonjour !\u{a0}»"));
        assert!(!ends_sentence("Bonjour ;"));
        assert!(!ends_sentence("however;"));
    }
}
