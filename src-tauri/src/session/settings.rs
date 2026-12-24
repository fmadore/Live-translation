//! The client each caption lane gets: its engine's endpoint and model, and what the operator
//! chose for it.

use std::sync::Arc;

use anyhow::{Context, Result};
use tauri::async_runtime::JoinHandle as AsyncJoinHandle;

use super::builder::ClientIo;
use crate::deepl::{DEFAULT_DEEPL_HOST, DeepLConfig};
use crate::gemini::{
    DEFAULT_HOST, DEFAULT_TRANSCRIBE_MODEL, DEFAULT_TRANSLATE_MODEL, GeminiConfig,
    GeminiTranscribeConfig,
};
use crate::mistral::{
    DEFAULT_MISTRAL_HOST, DEFAULT_MISTRAL_MODEL, DEFAULT_TARGET_STREAMING_DELAY_MS, MistralConfig,
};
use crate::ondevice::{self, OnDeviceConfig};
use crate::openai::{
    DEFAULT_OPENAI_HOST, DEFAULT_OPENAI_LIVE_TRANSCRIBE_MODEL, DEFAULT_OPENAI_TRANSCRIBE_MODEL,
    DEFAULT_OPENAI_TRANSLATE_MODEL, OpenAiConfig, OpenAiTranscribeConfig,
};
use crate::qwen::{DEFAULT_QWEN_HOST, DEFAULT_QWEN_MODEL, QwenConfig};
use crate::types::{Origin, Provider, StartOptions, TargetLanguage};
use crate::whisper::vad::Vad;

/// Reads an environment variable. The tests hand in their own.
type Var = fn(&str) -> Option<String>;

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// Pointing a client at another server is a development tool. In a release build a stray
/// variable, or a `.env` in some parent directory, would otherwise be enough to send the
/// operator's API key somewhere else.
fn server(var: Var, name: &str, default: &str) -> String {
    var(name)
        .filter(|_| cfg!(debug_assertions))
        .unwrap_or_else(|| default.to_string())
}

/// Always the paid host: `api-free.deepl.com` has no Voice API, and a Free key is refused before
/// a session starts (`secrets::check_plan`).
fn deepl_base(var: Var) -> String {
    format!(
        "https://{}",
        server(var, "DEEPL_API_HOST", DEFAULT_DEEPL_HOST)
    )
}

/// Where DeepL is asked for sessions, and for what the operator's account holds.
pub fn deepl_api_base() -> String {
    deepl_base(env)
}

/// What a client is made from. Each engine's configuration is written once, below, and reads
/// only that engine's variables, so a malformed override for one (say
/// `MISTRAL_TARGET_STREAMING_DELAY_MS`) cannot stop another from starting.
struct Lane<'a> {
    options: &'a StartOptions,
    origin: Origin,
    target: TargetLanguage,
    api_key: &'a str,
    vad: Option<&'a Arc<Vad>>,
    var: Var,
}

impl Lane<'_> {
    fn host(&self, name: &str, default: &str) -> String {
        server(self.var, name, default)
    }

    fn model(&self, name: &str, default: &str) -> String {
        (self.var)(name).unwrap_or_else(|| default.to_string())
    }

    /// The first of the session's names and terms, as many as `engine` takes. OpenAI translation
    /// and DeepL take none.
    fn terms(&self, engine: Provider) -> Vec<String> {
        crate::glossary::for_engine(engine, &self.options.glossary)
    }

    /// The spoken language the operator chose, for the engines that take it as a hint; `None`
    /// has them detect it, as the others do themselves. `options::validate_start` has already
    /// refused a language the engine cannot name.
    fn spoken(&self) -> Option<&str> {
        self.options.spoken_language.as_deref()
    }

    fn gemini(&self) -> GeminiConfig {
        GeminiConfig {
            api_key: self.api_key.to_string(),
            model: self.model("GEMINI_TRANSLATE_MODEL", DEFAULT_TRANSLATE_MODEL),
            host: self.host("GEMINI_WS_HOST", DEFAULT_HOST),
            target_language_code: self.target.bcp47().to_string(),
            glossary: self.terms(Provider::Gemini),
            origin: self.origin,
        }
    }

    fn gemini_transcribe(&self) -> GeminiTranscribeConfig {
        GeminiTranscribeConfig {
            api_key: self.api_key.to_string(),
            model: self.model("GEMINI_TRANSCRIBE_MODEL", DEFAULT_TRANSCRIBE_MODEL),
            host: self.host("GEMINI_WS_HOST", DEFAULT_HOST),
            language_codes: self
                .spoken()
                .and_then(crate::gemini::transcribe::language_codes)
                .unwrap_or_default(),
            custom_vocabulary: self.terms(Provider::GeminiTranscribe),
            vad: self.vad.cloned(),
            origin: self.origin,
        }
    }

    fn openai(&self) -> OpenAiConfig {
        OpenAiConfig {
            api_key: self.api_key.to_string(),
            model: self.model("OPENAI_TRANSLATE_MODEL", DEFAULT_OPENAI_TRANSLATE_MODEL),
            transcribe_model: self
                .model("OPENAI_TRANSCRIBE_MODEL", DEFAULT_OPENAI_TRANSCRIBE_MODEL),
            host: self.host("OPENAI_WS_HOST", DEFAULT_OPENAI_HOST),
            target_language_code: self.target.bcp47().to_string(),
            origin: self.origin,
        }
    }

    fn openai_transcribe(&self) -> OpenAiTranscribeConfig {
        OpenAiTranscribeConfig {
            api_key: self.api_key.to_string(),
            model: self.model(
                "OPENAI_LIVE_TRANSCRIBE_MODEL",
                DEFAULT_OPENAI_LIVE_TRANSCRIBE_MODEL,
            ),
            host: self.host("OPENAI_WS_HOST", DEFAULT_OPENAI_HOST),
            keywords: self.terms(Provider::OpenAiTranscribe),
            language: self.spoken().map(str::to_string),
            origin: self.origin,
        }
    }

    fn mistral(&self) -> Result<MistralConfig> {
        Ok(MistralConfig {
            api_key: self.api_key.to_string(),
            model: self.model("MISTRAL_TRANSCRIBE_MODEL", DEFAULT_MISTRAL_MODEL),
            host: self.host("MISTRAL_WS_HOST", DEFAULT_MISTRAL_HOST),
            target_streaming_delay_ms: (self.var)("MISTRAL_TARGET_STREAMING_DELAY_MS")
                .map(|delay| delay.parse::<u32>())
                .transpose()
                .context("MISTRAL_TARGET_STREAMING_DELAY_MS must be an integer")?
                .unwrap_or(DEFAULT_TARGET_STREAMING_DELAY_MS),
            context_bias: self.terms(Provider::Mistral),
            language: self
                .spoken()
                .and_then(crate::mistral::language_code)
                .map(str::to_string),
            origin: self.origin,
        })
    }

    /// With the glossary and the spoken terms chosen from the operator's account, which
    /// `options::validate_start` has checked.
    fn deepl(&self) -> DeepLConfig {
        let glossary = self.options.deepl_glossary.as_ref();
        let spoken_terms = self.options.deepl_spoken_terms.as_ref();
        DeepLConfig {
            api_key: self.api_key.to_string(),
            api_base: deepl_base(self.var),
            target: self.target,
            // Of two caption languages, only the one the glossary has entries for gets it.
            glossary_id: glossary
                .filter(|glossary| glossary.into.contains(&self.target))
                .map(|glossary| glossary.id.clone()),
            spoken_terms_id: spoken_terms.map(|terms| terms.id.clone()),
            origin: self.origin,
        }
    }

    fn qwen(&self) -> QwenConfig {
        QwenConfig {
            api_key: self.api_key.to_string(),
            model: self.model("QWEN_TRANSLATE_MODEL", DEFAULT_QWEN_MODEL),
            host: self.host("QWEN_WS_HOST", DEFAULT_QWEN_HOST),
            target: self.target,
            glossary: self.terms(Provider::Qwen),
            origin: self.origin,
        }
    }
}

/// Start `engine`'s client for one source and caption language of the session.
pub(super) fn spawn_client(
    engine: Provider,
    io: ClientIo,
    options: &StartOptions,
    target: TargetLanguage,
    api_key: &str,
    vad: Option<&Arc<Vad>>,
) -> Result<AsyncJoinHandle<()>> {
    let lane = Lane {
        options,
        origin: io.origin,
        target,
        api_key,
        vad,
        var: env,
    };
    Ok(match engine {
        Provider::Gemini => io.spawn_realtime(lane.gemini().into_client()),
        Provider::GeminiTranscribe => io.spawn_realtime(lane.gemini_transcribe().into_client()),
        Provider::OpenAi => io.spawn_realtime(lane.openai()),
        Provider::OpenAiTranscribe => io.spawn_realtime(lane.openai_transcribe().into_client()),
        Provider::Mistral => io.spawn_realtime(lane.mistral()?.into_client()),
        Provider::DeepL => io.spawn_realtime(lane.deepl().into_client()),
        Provider::Qwen => io.spawn_realtime(lane.qwen().into_client()),
        Provider::OnDevice => {
            let config = OnDeviceConfig {
                origin: io.origin,
                language: target.try_into()?,
            };
            tauri::async_runtime::spawn(ondevice::run_session(
                io.events,
                config,
                io.audio_rx,
                io.cancel,
                io.clock,
                io.pause,
            ))
        }
        Provider::Whisper | Provider::WhisperTranslate => {
            anyhow::bail!("Whisper requires the local audio pipeline")
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glossary::SHORT_LIST_TERMS;
    use crate::types::{DeepLGlossary, DeepLSpokenTerms};

    fn options() -> StartOptions {
        serde_json::from_value(serde_json::json!({
            "source": "microphone",
            "targetLanguage": "fr",
        }))
        .unwrap()
    }

    fn lane(options: &StartOptions) -> Lane<'_> {
        Lane {
            options,
            origin: Origin::Microphone,
            target: options.target_language,
            api_key: "key",
            vad: None,
            var: |_| None,
        }
    }

    #[test]
    fn a_streaming_delay_that_is_no_number_is_an_error() {
        let options = options();
        let set = Lane {
            var: |name| (name == "MISTRAL_TARGET_STREAMING_DELAY_MS").then(|| "soon".into()),
            ..lane(&options)
        };
        assert!(set.mistral().is_err());
        assert_eq!(
            lane(&options).mistral().unwrap().target_streaming_delay_ms,
            DEFAULT_TARGET_STREAMING_DELAY_MS
        );
    }

    #[test]
    fn model_overrides_apply_and_defaults_fill_the_rest() {
        let options = options();
        let config = Lane {
            var: |name| (name == "OPENAI_TRANSLATE_MODEL").then(|| "pinned".into()),
            ..lane(&options)
        }
        .openai();
        assert_eq!(config.model, "pinned");
        assert_eq!(config.transcribe_model, DEFAULT_OPENAI_TRANSCRIBE_MODEL);
    }

    #[test]
    fn host_overrides_are_honoured_only_in_debug_builds() {
        let options = options();
        let elsewhere = Lane {
            var: |name| name.ends_with("_HOST").then(|| "localhost:9000".into()),
            ..lane(&options)
        };
        let (gemini, deepl) = if cfg!(debug_assertions) {
            ("localhost:9000", "https://localhost:9000")
        } else {
            (DEFAULT_HOST, "https://api.deepl.com")
        };
        assert_eq!(elsewhere.gemini().host, gemini);
        assert_eq!(elsewhere.deepl().api_base, deepl);
        // DeepL's paid host: a Free key's has no Voice API.
        assert_eq!(lane(&options).deepl().api_base, "https://api.deepl.com");
    }

    #[test]
    fn deepl_gets_the_vocabulary_chosen_from_the_account() {
        let mut options = options();
        options.deepl_glossary = Some(DeepLGlossary {
            id: "g-1".into(),
            name: "Board".into(),
            into: vec![TargetLanguage::Fr, TargetLanguage::FrCa],
        });
        options.deepl_spoken_terms = Some(DeepLSpokenTerms {
            id: "t-1".into(),
            name: "Speakers".into(),
        });
        for (target, glossary) in [
            (TargetLanguage::Fr, Some("g-1")),
            (TargetLanguage::FrCa, Some("g-1")),
            (TargetLanguage::De, None),
        ] {
            let config = Lane {
                target,
                ..lane(&options)
            }
            .deepl();
            assert_eq!(config.glossary_id.as_deref(), glossary, "{target:?}");
            assert_eq!(config.spoken_terms_id.as_deref(), Some("t-1"));
        }
    }

    #[test]
    fn a_long_glossary_goes_whole_to_gemini_transcribe_and_in_part_to_the_others() {
        let mut options = options();
        options.glossary = (0..crate::glossary::MAX_TERMS)
            .map(|i| format!("term {i}"))
            .collect();
        let lane = lane(&options);
        assert_eq!(lane.gemini_transcribe().custom_vocabulary, options.glossary);
        let first = &options.glossary[..SHORT_LIST_TERMS];
        assert_eq!(lane.gemini().glossary, first);
        assert_eq!(lane.openai_transcribe().keywords, first);
        assert_eq!(lane.mistral().unwrap().context_bias, first);
        assert_eq!(lane.qwen().glossary, first);
    }

    #[test]
    fn the_spoken_language_goes_to_each_engine_in_its_own_codes() {
        let mut options = options();
        for (spoken, gemini, openai, mistral) in [
            (None, &[] as &[&str], None, None),
            (Some("fr"), &["fr-FR"], Some("fr"), Some("fr")),
            (Some("pt"), &["pt-BR", "pt-PT"], Some("pt"), Some("pt")),
            // Whisper's code for Javanese, which ISO 639-1 calls `jv`.
            (Some("jw"), &["jv-ID"], Some("jw"), Some("jv")),
        ] {
            options.spoken_language = spoken.map(str::to_string);
            let lane = lane(&options);
            assert_eq!(lane.gemini_transcribe().language_codes, gemini);
            assert_eq!(lane.openai_transcribe().language.as_deref(), openai);
            assert_eq!(lane.mistral().unwrap().language.as_deref(), mistral);
        }
    }
}
