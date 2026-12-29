//! A Whisper model small enough to make in a test: no encoder layer, one decoder layer, eight
//! values wide, its weights drawn from a fixed sequence. What it writes means nothing, but it
//! follows from the audio, the language and the words before it, through whisper.cpp's own code
//! and with nothing to download.

use whisper_rs::{WhisperContext, WhisperContextParameters};
use whisper_rs_sys::ggml_fp32_to_fp16;

const WIDTH: i32 = 8;
const VOCABULARY: i32 = 51_865;
const AUDIO_CONTEXT: i32 = 1_500;
const TEXT_CONTEXT: i32 = 64;
const MELS: i32 = 80;
const SPECTRUM: i32 = 201;

/// A model file as whisper.cpp reads it, being written.
struct ModelFile {
    bytes: Vec<u8>,
    sequence: u32,
}

impl ModelFile {
    fn put(&mut self, numbers: &[i32]) {
        for number in numbers {
            self.bytes.extend(number.to_le_bytes());
        }
    }

    /// The next weight of the sequence, between -1 and 1.
    fn draw(&mut self) -> f32 {
        self.sequence = self
            .sequence
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        f32::from((self.sequence >> 16) as u16) / 32_768.0 - 1.0
    }

    fn tensor(&mut self, name: &str, shape: &[i32], mut value: impl FnMut(&mut Self, i32) -> f32) {
        // Half precision for the matrices, as in the real models.
        let half = name.ends_with(".weight") && shape.len() > 1;
        for length in [shape.len(), name.len()] {
            self.put(&[i32::try_from(length).unwrap()]);
        }
        self.put(&[i32::from(half)]);
        self.put(shape);
        self.bytes.extend(name.as_bytes());
        for index in 0..shape.iter().product() {
            let value = value(self, index);
            if half {
                // SAFETY: converts one number.
                self.bytes
                    .extend(unsafe { ggml_fp32_to_fp16(value) }.to_le_bytes());
            } else {
                self.bytes.extend(value.to_le_bytes());
            }
        }
    }
}

pub fn tiny_model() -> WhisperContext {
    model(30.0)
}

/// The same, but sure of nothing: all that it could say next stays likely enough to be measured.
pub fn unsure_model() -> WhisperContext {
    model(1.0)
}

/// `apart` is how far the scores of two tokens can be from one another.
fn model(apart: f32) -> WhisperContext {
    let mut file = ModelFile {
        bytes: Vec::new(),
        sequence: 3,
    };
    file.put(&[0x6767_6d6c]);
    file.put(&[VOCABULARY, AUDIO_CONTEXT, WIDTH, 2, 0]);
    file.put(&[TEXT_CONTEXT, WIDTH, 2, 1, MELS, 1]);
    // Each filter hears two values of the spectrum.
    file.put(&[MELS, SPECTRUM]);
    for index in 0..MELS * SPECTRUM {
        let heard = index % SPECTRUM / 2 == index / SPECTRUM;
        file.bytes.extend(f32::from(u8::from(heard)).to_le_bytes());
    }
    // A vocabulary of one word, the one whisper.cpp looks up; it names the others itself.
    file.put(&[1, 1]);
    file.bytes.push(b' ');

    for (name, shape) in [
        ("encoder.positional_embedding", &[WIDTH, AUDIO_CONTEXT][..]),
        ("encoder.conv1.weight", &[3, MELS, WIDTH]),
        ("encoder.conv1.bias", &[1, WIDTH]),
        ("encoder.conv2.weight", &[3, WIDTH, WIDTH]),
        ("encoder.conv2.bias", &[1, WIDTH]),
        ("decoder.positional_embedding", &[WIDTH, TEXT_CONTEXT]),
        ("decoder.blocks.0.mlp.0.weight", &[WIDTH, 4 * WIDTH]),
        ("decoder.blocks.0.mlp.0.bias", &[4 * WIDTH]),
        ("decoder.blocks.0.mlp.2.weight", &[4 * WIDTH, WIDTH]),
        ("decoder.blocks.0.mlp.2.bias", &[WIDTH]),
    ] {
        file.tensor(name, shape, |file, _| file.draw());
    }
    for attention in ["attn", "cross_attn"] {
        for part in ["query", "key", "value", "out"] {
            let name = format!("decoder.blocks.0.{attention}.{part}");
            let matrix = [WIDTH, WIDTH];
            file.tensor(&format!("{name}.weight"), &matrix, |file, _| {
                2.0 * file.draw()
            });
            if part != "key" {
                file.tensor(&format!("{name}.bias"), &[WIDTH], |file, _| file.draw());
            }
        }
    }
    for norm in [
        "encoder.ln_post",
        "decoder.blocks.0.attn_ln",
        "decoder.blocks.0.cross_attn_ln",
        "decoder.blocks.0.mlp_ln",
    ] {
        file.tensor(&format!("{norm}.weight"), &[WIDTH], |_, _| 1.0);
        file.tensor(&format!("{norm}.bias"), &[WIDTH], |_, _| 0.0);
    }
    // Forty words, whisper.cpp's own tokens, and the times that end a ten-second window. The first
    // value lifts these above the rest of the vocabulary, and the others tell them well apart, so
    // that whisper.cpp takes its first reading and never one drawn at random.
    let vocabulary = [WIDTH, VOCABULARY];
    file.tensor("decoder.token_embedding.weight", &vocabulary, |file, i| {
        let used = [1_000..1_040, 50_257..50_364, 50_864..50_884];
        match i % WIDTH {
            _ if !used.iter().any(|tokens| tokens.contains(&(i / WIDTH))) => 0.0,
            0 => 1.0,
            _ => file.draw(),
        }
    });
    let first = |i: i32, first: f32, others: f32| if i == 0 { first } else { others };
    file.tensor("decoder.ln.weight", &[WIDTH], |_, i| first(i, 0.0, apart));
    file.tensor("decoder.ln.bias", &[WIDTH], |_, i| first(i, 100.0, 0.0));

    let mut params = WhisperContextParameters::default();
    params.use_gpu(false);
    WhisperContext::new_from_buffer_with_params(&file.bytes, params).unwrap()
}
