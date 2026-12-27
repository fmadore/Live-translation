//! The 99 Whisper multilingual languages in exact `whisper.cpp` / OpenAI Whisper token order.
//!
//! Language id `i` (returned in `Response::Decoded.language`, matching `whisper_rs::get_lang_str`)
//! corresponds to Whisper token `LANG_BASE + i` (`50259 + i`).

pub const LANG_BASE: u32 = 50_259;

/// Exact table of the 99 languages shared by Whisper Tiny, Base and Small.
/// Matches `g_lang` in whisper.cpp 1.8.3 (`0..99`).
pub const LANGUAGES: [&str; 99] = [
    "en", "zh", "de", "es", "ru", "ko", "fr", "ja", "pt", "tr", "pl", "ca", "nl", "ar", "sv", "it",
    "id", "hi", "fi", "vi", "he", "uk", "el", "ms", "cs", "ro", "da", "hu", "ta", "no", "th", "ur",
    "hr", "bg", "lt", "la", "mi", "ml", "cy", "sk", "te", "fa", "lv", "bn", "sr", "az", "sl", "kn",
    "et", "mk", "br", "eu", "is", "hy", "ne", "mn", "bs", "kk", "sq", "sw", "gl", "mr", "pa", "si",
    "km", "sn", "yo", "so", "af", "oc", "ka", "be", "tg", "sd", "gu", "am", "yi", "lo", "uz", "fo",
    "ht", "ps", "tk", "nn", "mt", "sa", "lb", "my", "bo", "tl", "mg", "as", "tt", "haw", "ln",
    "ha", "ba", "jw", "su",
];

/// Map a Whisper language code (e.g. `"en"`, `"fr"`) to its whisper.cpp language id (`0..99`).
pub fn id_of(code: &str) -> Option<i32> {
    LANGUAGES
        .iter()
        .position(|&lang| lang == code)
        .and_then(|idx| i32::try_from(idx).ok())
}

/// Whisper token id for language id `0..99`.
pub fn token_of(lang_id: i32) -> Option<u32> {
    let idx = u32::try_from(lang_id).ok()?;
    (usize::try_from(idx).ok()? < LANGUAGES.len()).then_some(LANG_BASE + idx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_known_whisper_language_ids_and_tokens() {
        assert_eq!(id_of("en"), Some(0));
        assert_eq!(token_of(0), Some(50_259));
        assert_eq!(id_of("fr"), Some(6));
        assert_eq!(token_of(6), Some(50_265));
        assert_eq!(id_of("de"), Some(2));
        assert_eq!(token_of(2), Some(50_261));
        assert_eq!(id_of("su"), Some(98));
        assert_eq!(token_of(98), Some(50_357));
        assert_eq!(id_of("yue"), None);
        assert_eq!(id_of("unknown"), None);
        assert_eq!(token_of(-1), None);
        assert_eq!(token_of(99), None);
    }
}
