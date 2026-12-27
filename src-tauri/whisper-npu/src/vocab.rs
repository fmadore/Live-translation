//! Whisper multilingual byte-level BPE vocabulary (`multilingual.tiktoken`).
//!
//! Embedded compressed (MIT-licensed from OpenAI Whisper) so `whisper-npu` needs no runtime file
//! lookup to tokenize names-and-terms prompts or decode token sequences back to UTF-8 text.

use std::collections::HashMap;
use std::io::Read;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use flate2::read::GzDecoder;

const TIKTOKEN_GZ: &[u8] = include_bytes!("../data/multilingual.tiktoken.gz");

/// Number of base BPE tokens (`0..50257`); `50257` is `<|endoftext|>`.
pub const BASE_VOCAB_SIZE: usize = 50_257;

pub struct Vocabulary {
    /// Bytes for each base token `0..50257`.
    tokens: Vec<Vec<u8>>,
    /// Reverse lookup from byte piece to rank, for BPE encoding of prompts.
    ranks: HashMap<Vec<u8>, u32>,
}

impl Vocabulary {
    /// Decompress and parse the embedded `multilingual.tiktoken` vocabulary.
    pub fn load() -> Result<Self, String> {
        let mut decoder = GzDecoder::new(TIKTOKEN_GZ);
        let mut raw = String::new();
        decoder
            .read_to_string(&mut raw)
            .map_err(|e| format!("Could not read Whisper vocabulary: {e}"))?;
        Self::parse(&raw)
    }

    fn parse(raw: &str) -> Result<Self, String> {
        let mut tokens = Vec::with_capacity(BASE_VOCAB_SIZE);
        let mut ranks = HashMap::with_capacity(BASE_VOCAB_SIZE);
        for line in raw.lines() {
            let Some((encoded, rank_str)) = line.split_once(' ') else {
                continue;
            };
            let rank: u32 = rank_str
                .parse()
                .map_err(|e| format!("Invalid vocabulary rank: {e}"))?;
            // OpenAI's multilingual.tiktoken encodes the empty token (50256) as `=`.
            let bytes = if encoded == "=" {
                Vec::new()
            } else {
                STANDARD
                    .decode(encoded)
                    .map_err(|e| format!("Invalid vocabulary token: {e}"))?
            };
            let idx = usize::try_from(rank).map_err(|e| e.to_string())?;
            if idx != tokens.len() {
                return Err(format!(
                    "Vocabulary rank out of order: expected {}, got {idx}",
                    tokens.len()
                ));
            }
            ranks.insert(bytes.clone(), rank);
            tokens.push(bytes);
        }
        if tokens.len() != BASE_VOCAB_SIZE {
            return Err(format!(
                "Expected {BASE_VOCAB_SIZE} Whisper tokens, got {}",
                tokens.len()
            ));
        }
        Ok(Self { tokens, ranks })
    }

    /// Decode base tokens (`< 50257`) leniently into UTF-8 text; special tokens are skipped.
    pub fn decode(&self, ids: &[u32]) -> String {
        let mut bytes = Vec::new();
        for &id in ids {
            if let Ok(idx) = usize::try_from(id)
                && let Some(piece) = self.tokens.get(idx)
            {
                bytes.extend_from_slice(piece);
            }
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// Encode UTF-8 text into Whisper BPE tokens for `Request::Tokenize`.
    pub fn encode(&self, text: &str) -> Vec<i32> {
        let mut out = Vec::new();
        for chunk in split_gpt2(text) {
            for rank in self.bpe(chunk.as_bytes()) {
                if let Ok(token) = i32::try_from(rank) {
                    out.push(token);
                }
            }
        }
        out
    }

    fn bpe(&self, piece: &[u8]) -> Vec<u32> {
        if piece.is_empty() {
            return Vec::new();
        }
        if let Some(&rank) = self.ranks.get(piece) {
            return vec![rank];
        }
        // Start with single bytes and greedily merge the lowest-ranked adjacent pair.
        let mut parts: Vec<usize> = (0..=piece.len()).collect();
        loop {
            let mut best_rank = u32::MAX;
            let mut best_idx = None;
            for i in 0..parts.len().saturating_sub(2) {
                let candidate = &piece[parts[i]..parts[i + 2]];
                if let Some(&rank) = self.ranks.get(candidate)
                    && rank < best_rank
                {
                    best_rank = rank;
                    best_idx = Some(i);
                }
            }
            match best_idx {
                Some(i) => {
                    parts.remove(i + 1);
                }
                None => break,
            }
        }
        parts
            .windows(2)
            .filter_map(|span| self.ranks.get(&piece[span[0]..span[1]]).copied())
            .collect()
    }
}

/// GPT-2 / Whisper pre-tokenization splitter:
/// `'s|'t|'re|'ve|'m|'ll|'d| ?\p{L}+| ?\p{N}+| ?[^\s\p{L}\p{N}]+|\s+(?!\S)|\s+`
fn split_gpt2(text: &str) -> Vec<&str> {
    let mut chunks = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let len = next_gpt2_chunk(rest);
        chunks.push(&rest[..len]);
        rest = &rest[len..];
    }
    chunks
}

fn next_gpt2_chunk(s: &str) -> usize {
    // English contractions: 's, 't, 're, 've, 'm, 'll, 'd.
    for contraction in ["'s", "'t", "'re", "'ve", "'m", "'ll", "'d"] {
        if s.starts_with(contraction) {
            return contraction.len();
        }
    }

    let mut chars = s.char_indices().peekable();
    let Some((_, first)) = chars.next() else {
        return 0;
    };

    // Optional single ASCII space followed by letters, digits, or punctuation.
    if first == ' '
        && let Some(&(_, second)) = chars.peek()
        && !second.is_whitespace()
    {
        return take_class(s, 1, char_class(second));
    }

    if !first.is_whitespace() {
        return take_class(s, 0, char_class(first));
    }

    // Whitespace run: `\s+(?!\S)|\s+` — keep trailing space before a non-space for the next chunk
    // when there are 2+ spaces in a row.
    let mut end = first.len_utf8();
    let mut prev_end = 0;
    for (idx, ch) in chars {
        if !ch.is_whitespace() {
            // Followed by non-whitespace: if we saw more than one whitespace char, leave the last
            // whitespace char for the next chunk.
            return if prev_end > 0 { prev_end } else { end };
        }
        prev_end = end;
        end = idx + ch.len_utf8();
    }
    end
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Letter,
    Number,
    Other,
}

fn char_class(c: char) -> Class {
    if c.is_alphabetic() {
        Class::Letter
    } else if c.is_numeric() {
        Class::Number
    } else {
        Class::Other
    }
}

fn take_class(s: &str, start: usize, class: Class) -> usize {
    for (offset, ch) in s[start..].char_indices() {
        if ch.is_whitespace() || char_class(ch) != class {
            return start + offset;
        }
    }
    s.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_vocabulary_loads_and_round_trips_multilingual_text() {
        let vocab = Vocabulary::load().unwrap();
        for text in [
            "Hello, world!",
            "Université Joseph Ki-Zerbo, Frédérick Madore, IWAC",
            "It's a test — don't stop.",
            "こんにちは世界",
            "مرحبا بالعالم",
            "",
        ] {
            let encoded = vocab.encode(text);
            let ids: Vec<u32> = encoded.iter().map(|&t| u32::try_from(t).unwrap()).collect();
            assert_eq!(vocab.decode(&ids), text, "round-trip failed for {text:?}");
        }
    }

    #[test]
    fn skips_special_tokens_when_decoding() {
        let vocab = Vocabulary::load().unwrap();
        let mut ids: Vec<u32> = vocab
            .encode("Bonjour")
            .into_iter()
            .map(|t| u32::try_from(t).unwrap())
            .collect();
        ids.insert(0, 50_364); // <|0.00|>
        ids.push(50_257); // <|endoftext|>
        assert_eq!(vocab.decode(&ids), "Bonjour");
    }
}
