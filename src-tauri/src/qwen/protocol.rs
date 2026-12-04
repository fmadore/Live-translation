//! Wire types for Alibaba Cloud Model Studio's Qwen3.8-LiveTranslate Realtime WebSocket
//! (`wss://dashscope-intl.aliyuncs.com/api-ws/v1/realtime`, model
//! `qwen3.8-livetranslate-flash-realtime`).
//! See `docs/qwen-livetranslate-api.md` for the verified schema and references.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::types::TargetLanguage;

/// The wire language code `qwen3.8-livetranslate-flash-realtime` expects in
/// `session.translation.language`. Matches the catalog's BCP-47 code except Norwegian, which
/// Alibaba Cloud lists as `nb`.
pub fn wire_code(target: TargetLanguage) -> &'static str {
    match target {
        TargetLanguage::No => "nb",
        other => other.bcp47(),
    }
}

// ---- Outgoing ------------------------------------------------------------

/// `session.update` — sent once after connect to request text-only output, 16 kHz mono PCM16
/// input, the target language, and (when provided) glossary phrases.
///
/// For `qwen3.8-livetranslate-flash-realtime`, source speech recognition is always on and
/// streamed via `conversation.item.input_audio_transcription.delta`, so no
/// `input_audio_transcription` field is sent (that field is for `qwen3.5`).
#[derive(Debug, Serialize)]
pub struct SessionUpdate {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub session: SessionConfig,
}

#[derive(Debug, Serialize)]
pub struct SessionConfig {
    pub input_modalities: &'static [&'static str],
    pub output_modalities: &'static [&'static str],
    pub audio: AudioConfig,
    pub translation: TranslationConfig,
}

#[derive(Debug, Serialize)]
pub struct AudioConfig {
    pub input: AudioInput,
}

#[derive(Debug, Serialize)]
pub struct AudioInput {
    pub format: AudioFormat,
}

#[derive(Debug, Serialize)]
pub struct AudioFormat {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub sample_rate: u32,
}

#[derive(Debug, Serialize)]
pub struct TranslationConfig {
    pub language: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corpus: Option<TranslationCorpus>,
}

#[derive(Debug, Serialize)]
pub struct TranslationCorpus {
    pub phrases: BTreeMap<String, String>,
}

impl SessionUpdate {
    pub fn translate(target: TargetLanguage, glossary: &[String]) -> Self {
        let phrases: BTreeMap<String, String> = glossary
            .iter()
            .map(|term| term.trim())
            .filter(|term| !term.is_empty())
            .map(|term| (term.to_string(), term.to_string()))
            .collect();
        let corpus = (!phrases.is_empty()).then_some(TranslationCorpus { phrases });
        Self {
            kind: "session.update",
            session: SessionConfig {
                input_modalities: &["audio"],
                output_modalities: &["text"],
                audio: AudioConfig {
                    input: AudioInput {
                        format: AudioFormat {
                            kind: "pcm",
                            sample_rate: 16_000,
                        },
                    },
                },
                translation: TranslationConfig {
                    language: wire_code(target).to_string(),
                    corpus,
                },
            },
        }
    }
}

/// `input_audio_buffer.append` — one base64 PCM-16 (16 kHz mono) chunk.
#[derive(Debug, Serialize)]
pub struct InputAudioAppend {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub audio: String,
}

impl InputAudioAppend {
    pub fn pcm16(base64_data: String) -> Self {
        Self {
            kind: "input_audio_buffer.append",
            audio: base64_data,
        }
    }
}

// ---- Incoming ------------------------------------------------------------

/// A server event from `qwen3.8-livetranslate-flash-realtime`. All payload fields are optional
/// so undocumented or reshaped events are logged and ignored rather than ending a session.
#[derive(Debug, Default, Deserialize)]
pub struct ServerEvent {
    #[serde(rename = "type", default)]
    pub kind: String,
    /// Incremental text on `response.text.delta` and
    /// `conversation.item.input_audio_transcription.delta`.
    #[serde(default)]
    pub delta: Option<String>,
    /// Final translated text on `response.text.done`.
    #[serde(default)]
    pub text: Option<String>,
    /// Final source transcript on `conversation.item.input_audio_transcription.completed`.
    #[serde(default)]
    pub transcript: Option<String>,
    /// Present on `error` (and `conversation.item.input_audio_transcription.failed`) events.
    #[serde(default)]
    pub error: Option<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_update_requests_text_only_16khz_pcm_and_target_language() {
        let v = serde_json::to_value(SessionUpdate::translate(TargetLanguage::En, &[])).unwrap();
        assert_eq!(v["type"], "session.update");
        assert_eq!(
            v["session"]["input_modalities"],
            serde_json::json!(["audio"])
        );
        assert_eq!(
            v["session"]["output_modalities"],
            serde_json::json!(["text"])
        );
        assert_eq!(v["session"]["audio"]["input"]["format"]["type"], "pcm");
        assert_eq!(
            v["session"]["audio"]["input"]["format"]["sample_rate"],
            16_000
        );
        assert_eq!(v["session"]["translation"]["language"], "en");
        assert!(v["session"]["translation"].get("corpus").is_none());
    }

    #[test]
    fn norwegian_maps_to_nb_and_glossary_maps_to_translation_corpus_phrases() {
        let glossary = vec!["IWAC".to_string(), "  Bayreuth  ".to_string()];
        let v =
            serde_json::to_value(SessionUpdate::translate(TargetLanguage::No, &glossary)).unwrap();
        assert_eq!(v["session"]["translation"]["language"], "nb");
        assert_eq!(
            v["session"]["translation"]["corpus"]["phrases"],
            serde_json::json!({
                "Bayreuth": "Bayreuth",
                "IWAC": "IWAC"
            })
        );
    }

    #[test]
    fn audio_append_carries_base64_and_type() {
        let v = serde_json::to_value(InputAudioAppend::pcm16("AAA=".into())).unwrap();
        assert_eq!(v["type"], "input_audio_buffer.append");
        assert_eq!(v["audio"], "AAA=");
    }
}
