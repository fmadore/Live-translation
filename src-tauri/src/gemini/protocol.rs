//! Wire types for the two Gemini Live models this app speaks to over the one
//! `BidiGenerateContent` socket: Live Translate (translated captions) and Transcribe Live
//! (same-language subtitles). They share the endpoint, the audio frame and the server
//! envelope, and differ only in the setup message and which transcription fields come back.

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct SetupMessage {
    pub setup: Setup,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Setup {
    pub model: String,
    /// Setup-time terminology guidance (`glossary_instruction`), omitted when the operator has
    /// no names and terms. Top-level on `BidiGenerateContentSetup`, never under
    /// `generationConfig`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_instruction: Option<SystemInstruction>,
    pub generation_config: GenerationConfig,
    // Transcription sidecars are `BidiGenerateContentSetup` fields, not
    // `generationConfig` ones; the server rejects the whole setup if they are nested.
    pub input_audio_transcription: Empty,
    pub output_audio_transcription: Empty,
}

#[derive(Debug, Serialize)]
pub struct SystemInstruction {
    pub parts: Vec<TextPart>,
}

#[derive(Debug, Serialize)]
pub struct TextPart {
    pub text: String,
}

#[derive(Debug, Serialize)]
pub struct Empty {}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationConfig {
    pub response_modalities: Vec<String>,
    pub translation_config: TranslationConfig,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranslationConfig {
    pub target_language_code: String,
    pub echo_target_language: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RealtimeInputMessage {
    pub realtime_input: RealtimeInput,
}

#[derive(Debug, Serialize)]
pub struct RealtimeInput {
    pub audio: AudioBlob,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioBlob {
    pub mime_type: &'static str,
    pub data: String,
}

/// Build `setup.systemInstruction` from the operator's **Names and terms** list.
///
/// Omitted when the list has no non-empty entries so a glossary-free session sends the exact
/// minimal setup. Verified live against `gemini-4-live-translate` on 11 December 2026: preserves
/// proper nouns and acronyms (e.g. `IWAC`, `Université Joseph Ki-Zerbo`) without commentary or
/// interfering with `echoTargetLanguage: true`.
fn glossary_instruction(terms: &[String]) -> Option<SystemInstruction> {
    let entries: Vec<&str> = terms
        .iter()
        .map(|term| term.trim())
        .filter(|term| !term.is_empty())
        .collect();
    if entries.is_empty() {
        return None;
    }
    let text = format!(
        "Use these exact spellings for names, institutions, acronyms, and terms when they appear in the speech. Output only the translation with no commentary or explanations:\n{}",
        entries.join("\n")
    );
    Some(SystemInstruction {
        parts: vec![TextPart { text }],
    })
}

impl SetupMessage {
    pub fn live_translate(model: &str, target_language_code: &str, glossary: &[String]) -> Self {
        Self {
            setup: Setup {
                model: format!("models/{model}"),
                system_instruction: glossary_instruction(glossary),
                generation_config: GenerationConfig {
                    // The current translate guide documents AUDIO output only. We discard
                    // audio payloads and use outputAudioTranscription for captions.
                    response_modalities: vec!["AUDIO".to_string()],
                    translation_config: TranslationConfig {
                        target_language_code: target_language_code.to_string(),
                        // Keep captions continuous in bilingual meetings: when speech is
                        // already in the target language, Gemini should transcribe it into
                        // the output sidecar instead of deliberately staying silent.
                        echo_target_language: true,
                    },
                },
                input_audio_transcription: Empty {},
                output_audio_transcription: Empty {},
            },
        }
    }
}

/// Setup for `gemini-transcribe-live-1`. Same socket as live translate, different shape:
/// TEXT out instead of AUDIO, no `translationConfig`, no output sidecar, and the input
/// sidecar carries configuration instead of being an empty marker.
#[derive(Debug, Serialize)]
pub struct TranscribeSetupMessage {
    pub setup: TranscribeSetup,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscribeSetup {
    pub model: String,
    pub generation_config: TranscribeGenerationConfig,
    // Same placement rule as live translate: a `BidiGenerateContentSetup` field, never a
    // `generationConfig` one.
    pub input_audio_transcription: AudioTranscriptionConfig,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscribeGenerationConfig {
    pub response_modalities: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioTranscriptionConfig {
    /// Empty enables automatic language identification across utterances, including
    /// code-switching — which is what a bilingual room needs. Otherwise the codes of the one
    /// language the operator chose (`super::transcribe::language_codes`), which bias
    /// recognition toward it.
    pub language_codes: Vec<String>,
    /// `VERBATIM`, Google's default, or `SMART`; see [`MODE_VERBATIM`].
    pub mode: &'static str,
    /// The session's names and terms (`crate::glossary`), which bias recognition toward their
    /// spelling. Up to 1,000 documented; left out when empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub custom_vocabulary: Vec<String>,
}

/// A literal transcript, one final per speech segment, punctuated and cased. `SMART`, used
/// through 1.15.0, is a dictation mode: each final is the whole session's text so far, spoken
/// instructions edit it, repeated speech is cleaned away, and on 23 November 2026 its finals
/// came 15 to 30 seconds late (`docs/gemini-live-api.md`). The overlay's own Hide filler
/// words filter takes the fillers out.
pub const MODE_VERBATIM: &str = "VERBATIM";

impl TranscribeSetupMessage {
    pub fn live_transcribe(
        model: &str,
        language_codes: &[&str],
        custom_vocabulary: &[String],
    ) -> Self {
        Self {
            setup: TranscribeSetup {
                model: format!("models/{model}"),
                generation_config: TranscribeGenerationConfig {
                    // Streaming text, not a speaking agent: the transcription model returns
                    // its transcript as TEXT and generates no audio to discard.
                    response_modalities: vec!["TEXT".to_string()],
                },
                input_audio_transcription: AudioTranscriptionConfig {
                    language_codes: language_codes.iter().map(|&code| code.to_owned()).collect(),
                    mode: MODE_VERBATIM,
                    custom_vocabulary: custom_vocabulary.to_vec(),
                },
            },
        }
    }
}

/// Flushes audio the server has buffered but not yet transcribed, so a final segment can
/// still arrive during the shared runner's close drain.
pub const AUDIO_STREAM_END: &str = r#"{"realtimeInput":{"audioStreamEnd":true}}"#;

impl RealtimeInputMessage {
    pub fn pcm16(base64_data: String) -> Self {
        Self {
            realtime_input: RealtimeInput {
                audio: AudioBlob {
                    mime_type: "audio/pcm;rate=16000",
                    data: base64_data,
                },
            },
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerMessage {
    #[serde(default)]
    pub setup_complete: Option<serde_json::Value>,
    #[serde(default)]
    pub server_content: Option<ServerContent>,
    #[serde(default)]
    pub go_away: Option<serde_json::Value>,
    #[serde(default)]
    pub error: Option<serde_json::Value>,
    /// Transcribe Live's voice activity: `ACTIVITY_START` and `ACTIVITY_END` around each speech
    /// segment, beside an empty `serverContent`. Observed on the wire, not in the guide.
    #[serde(default)]
    pub voice_activity: Option<VoiceActivity>,
    /// Cumulative token counts for the current WebSocket session, reset on a new connection.
    #[serde(default)]
    pub usage_metadata: Option<UsageMetadata>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageMetadata {
    #[serde(default)]
    pub prompt_token_count: Option<u64>,
    #[serde(default)]
    pub response_token_count: Option<u64>,
}

#[derive(Debug, Default, Deserialize)]
pub struct VoiceActivity {
    #[serde(rename = "type", default)]
    pub kind: String,
}

pub const ACTIVITY_START: &str = "ACTIVITY_START";
pub const ACTIVITY_END: &str = "ACTIVITY_END";

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerContent {
    /// Live Translate: source-language monitor text, arriving as deltas to append.
    /// Transcribe Live: the *finalized* transcript for one speech segment, which replaces
    /// whatever interim hypothesis preceded it. The two clients read it accordingly.
    #[serde(default)]
    pub input_transcription: Option<Transcription>,
    /// Transcribe Live only: a speculative partial hypothesis, revised as the speaker
    /// talks. Each one supersedes the last rather than extending it.
    #[serde(default)]
    pub interim_input_transcription: Option<Transcription>,
    /// Transcribe Live's end-of-segment marker, and the counterpart to Live Translate's
    /// `turnComplete`. Undocumented — observed on the wire by `transcribe::live_probe`,
    /// which sees it after every finalized segment.
    #[serde(default)]
    pub generation_complete: Option<bool>,
    #[serde(default)]
    pub output_transcription: Option<Transcription>,
    #[serde(default)]
    pub turn_complete: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transcription {
    #[serde(default)]
    pub text: String,
    /// BCP 47 locale identified by Transcribe Live (`fr-FR`, `ar-EG`, `cmn-Hans-CN`, …).
    #[serde(default)]
    pub language_code: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_translate_setup_matches_current_documented_shape() {
        let value = serde_json::to_value(SetupMessage::live_translate(
            "gemini-4-live-translate",
            "en",
            &[],
        ))
        .unwrap();
        let setup = &value["setup"];
        let generation = &setup["generationConfig"];
        assert_eq!(generation["responseModalities"][0], "AUDIO");
        assert_eq!(generation["translationConfig"]["targetLanguageCode"], "en");
        assert_eq!(generation["translationConfig"]["echoTargetLanguage"], true);
        // No names and terms, no systemInstruction field.
        assert!(setup.get("systemInstruction").is_none());

        // The transcription sidecars sit on setup itself. Nesting them under
        // generationConfig makes the server reject setup with "Cannot find field".
        assert!(setup["inputAudioTranscription"].is_object());
        assert!(setup["outputAudioTranscription"].is_object());
        assert!(generation.get("inputAudioTranscription").is_none());
        assert!(generation.get("outputAudioTranscription").is_none());
    }

    #[test]
    fn the_glossary_goes_in_live_translate_setup_as_system_instruction() {
        let terms = ["IWAC".to_string(), "Université Joseph Ki-Zerbo".to_string()];
        let value = serde_json::to_value(SetupMessage::live_translate(
            "gemini-4-live-translate",
            "en",
            &terms,
        ))
        .unwrap();
        let setup = &value["setup"];
        assert!(setup["generationConfig"].get("systemInstruction").is_none());
        let text = setup["systemInstruction"]["parts"][0]["text"]
            .as_str()
            .expect("systemInstruction text part");
        assert!(text.contains("IWAC\nUniversité Joseph Ki-Zerbo"), "{text}");
    }

    #[test]
    fn live_transcribe_setup_matches_current_documented_shape() {
        let value = serde_json::to_value(TranscribeSetupMessage::live_transcribe(
            "gemini-transcribe-live-1",
            &[],
            &[],
        ))
        .unwrap();
        let setup = &value["setup"];
        assert_eq!(setup["model"], "models/gemini-transcribe-live-1");
        // Streaming text, not a speaking agent — the distinction the Live API draws between
        // a live agent and the live transcription pipeline.
        assert_eq!(setup["generationConfig"]["responseModalities"][0], "TEXT");

        // Same placement rule as live translate: the sidecar is a setup field.
        assert_eq!(setup["inputAudioTranscription"]["mode"], "VERBATIM");
        assert!(
            setup["inputAudioTranscription"]["languageCodes"]
                .as_array()
                .is_some_and(|codes| codes.is_empty())
        );
        assert!(
            setup["generationConfig"]
                .get("inputAudioTranscription")
                .is_none()
        );
        // No names and terms, no field.
        assert!(
            setup["inputAudioTranscription"]
                .get("customVocabulary")
                .is_none()
        );

        // Transcription has no translation target and generates no audio to transcribe back.
        assert!(setup["generationConfig"].get("translationConfig").is_none());
        assert!(setup.get("outputAudioTranscription").is_none());
    }

    #[test]
    fn the_glossary_goes_in_the_input_sidecar_as_custom_vocabulary() {
        let terms = ["IWAC".to_string(), "Université Joseph Ki-Zerbo".to_string()];
        let value = serde_json::to_value(TranscribeSetupMessage::live_transcribe(
            "gemini-transcribe-live-1",
            &[],
            &terms,
        ))
        .unwrap();
        assert_eq!(
            value["setup"]["inputAudioTranscription"]["customVocabulary"],
            serde_json::json!(["IWAC", "Université Joseph Ki-Zerbo"])
        );
    }

    #[test]
    fn a_chosen_spoken_language_goes_in_the_input_sidecar_as_language_codes() {
        let value = serde_json::to_value(TranscribeSetupMessage::live_transcribe(
            "gemini-transcribe-live-1",
            &["pt-BR", "pt-PT"],
            &[],
        ))
        .unwrap();
        let sidecar = &value["setup"]["inputAudioTranscription"];
        assert_eq!(
            sidecar["languageCodes"],
            serde_json::json!(["pt-BR", "pt-PT"])
        );
        assert_eq!(sidecar["mode"], "VERBATIM");
        assert!(
            value["setup"]["generationConfig"]
                .get("languageCodes")
                .is_none()
        );
    }

    #[test]
    fn parses_interim_and_final_transcriptions() {
        let message: ServerMessage = serde_json::from_str(
            r#"{"serverContent":{"interimInputTranscription":{"text":"the confe"}}}"#,
        )
        .unwrap();
        let content = message.server_content.unwrap();
        assert_eq!(
            content.interim_input_transcription.unwrap().text,
            "the confe"
        );
        assert!(content.input_transcription.is_none());
    }

    // Captured verbatim from `transcribe::live_probe`. Transcribe Live closes a segment with
    // `generationComplete`, not the `turnComplete` the translate path uses, and the guide
    // documents neither — so this frame is pinned from the wire rather than from the docs.
    #[test]
    fn parses_the_undocumented_segment_close() {
        let message: ServerMessage =
            serde_json::from_str(r#"{"serverContent":{"generationComplete":true}}"#).unwrap();
        let content = message.server_content.unwrap();
        assert_eq!(content.generation_complete, Some(true));
        assert!(content.turn_complete.is_none());
        assert!(content.input_transcription.is_none());
    }

    // Empty `serverContent` frames arrive between segments and must not be mistaken for a
    // close: acting on one would cut a caption in half mid-utterance.
    #[test]
    fn an_empty_server_content_frame_closes_nothing() {
        let message: ServerMessage = serde_json::from_str(r#"{"serverContent":{}}"#).unwrap();
        let content = message.server_content.unwrap();
        assert!(content.generation_complete.is_none());
        assert!(content.turn_complete.is_none());
        assert!(content.interim_input_transcription.is_none());
    }

    #[test]
    fn realtime_input_uses_current_audio_blob_shape() {
        let value = serde_json::to_value(RealtimeInputMessage::pcm16("AAA=".into())).unwrap();
        assert_eq!(
            value["realtimeInput"]["audio"]["mimeType"],
            "audio/pcm;rate=16000"
        );
        assert_eq!(value["realtimeInput"]["audio"]["data"], "AAA=");
    }

    #[test]
    fn parses_transcription_and_turn_complete() {
        let message: ServerMessage = serde_json::from_str(
            r#"{"serverContent":{"inputTranscription":{"text":"Hello"},"outputTranscription":{"text":"Bonjour"},"turnComplete":true}}"#,
        )
        .unwrap();
        let content = message.server_content.unwrap();
        assert_eq!(content.input_transcription.unwrap().text, "Hello");
        assert_eq!(content.output_transcription.unwrap().text, "Bonjour");
        assert_eq!(content.turn_complete, Some(true));
    }
}
