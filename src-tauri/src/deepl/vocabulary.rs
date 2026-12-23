//! The glossaries and spoken terms in the operator's DeepL account, for the setup to offer by
//! name. DeepL takes no word list with a session, as the other engines do: a session names these
//! by id, and they are made and edited on DeepL's website.

use std::time::Duration;

use reqwest::header::AUTHORIZATION;
use serde::Deserialize;

use super::protocol::deepl_target_code;
use super::session::{self, Refusal};
use crate::types::{DeepLGlossary, DeepLSpokenTerms, DeepLVocabulary, TargetLanguage};

/// How long the operator waits for the lists: a small answer, from a server that is up.
const ANSWER_WITHIN: Duration = Duration::from_secs(15);

/// `GET /v3/glossaries`.
#[derive(Deserialize)]
struct Glossaries {
    glossaries: Vec<Glossary>,
}

#[derive(Deserialize)]
struct Glossary {
    glossary_id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    dictionaries: Vec<Dictionary>,
}

#[derive(Deserialize)]
struct Dictionary {
    /// A language without its country: DeepL applies a French dictionary to `fr-CA` as well.
    target_lang: String,
}

/// `GET /v3/spoken-terms`.
#[derive(Deserialize)]
struct SpokenTerms {
    spoken_terms: Vec<Collection>,
}

#[derive(Deserialize)]
struct Collection {
    spoken_terms_id: String,
    #[serde(default)]
    name: String,
}

/// Ask DeepL what the account holds: names and ids, never what is in them.
pub async fn vocabulary(api_base: &str, api_key: &str) -> anyhow::Result<DeepLVocabulary> {
    let auth = session::auth_header(api_key)?;
    let http = session::client()?;
    let ask = |path: &str| {
        http.get(format!("{api_base}{path}"))
            .header(AUTHORIZATION, auth.clone())
            .timeout(ANSWER_WITHIN)
    };
    let (glossaries, terms) = tokio::join!(
        session::exchange::<Glossaries>(ask("/v3/glossaries"), "list of glossaries"),
        session::exchange::<SpokenTerms>(ask("/v3/spoken-terms"), "list of spoken terms"),
    );
    let mut glossaries: Vec<_> = glossaries?
        .glossaries
        .into_iter()
        .map(|glossary| DeepLGlossary {
            into: captions_into(&glossary.dictionaries),
            name: named(&glossary.name, &glossary.glossary_id),
            id: glossary.glossary_id,
        })
        .collect();
    // Spoken terms came later, and a plan can be without them: the glossaries are offered all
    // the same.
    let terms = match terms {
        Ok(terms) => terms.spoken_terms,
        Err(Refusal::Status {
            status: 403 | 404, ..
        }) => Vec::new(),
        Err(refusal) => return Err(refusal.into()),
    };
    let mut spoken_terms: Vec<_> = terms
        .into_iter()
        .map(|collection| DeepLSpokenTerms {
            name: named(&collection.name, &collection.spoken_terms_id),
            id: collection.spoken_terms_id,
        })
        .collect();
    glossaries.sort_by_key(|glossary| glossary.name.to_lowercase());
    spoken_terms.sort_by_key(|collection| collection.name.to_lowercase());
    Ok(DeepLVocabulary {
        glossaries,
        spoken_terms,
    })
}

/// The caption languages these dictionaries translate into.
fn captions_into(dictionaries: &[Dictionary]) -> Vec<TargetLanguage> {
    let covered = |language: &TargetLanguage| {
        deepl_target_code(*language).is_some_and(|code| {
            let root = code.split('-').next().unwrap_or(code);
            dictionaries
                .iter()
                .any(|dictionary| dictionary.target_lang.eq_ignore_ascii_case(root))
        })
    };
    TargetLanguage::ALL.into_iter().filter(covered).collect()
}

/// A name to choose by, on one line. DeepL does not say that a name cannot be empty.
fn named(name: &str, id: &str) -> String {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        id.to_string()
    } else {
        name
    }
}

/// The glossary and spoken terms a session asks for, as the setup saved them. DeepL's ids are
/// UUIDs; anything else did not come from its lists.
pub fn validate(
    glossary: Option<&DeepLGlossary>,
    spoken_terms: Option<&DeepLSpokenTerms>,
) -> anyhow::Result<()> {
    let ids = glossary
        .map(|glossary| &glossary.id)
        .into_iter()
        .chain(spoken_terms.map(|terms| &terms.id));
    for id in ids {
        anyhow::ensure!(
            (1..=64).contains(&id.len())
                && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'),
            "The saved DeepL glossary or spoken terms cannot be used; choose them again"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn into(targets: &[&str]) -> Vec<TargetLanguage> {
        let dictionaries: Vec<_> = targets
            .iter()
            .map(|target| Dictionary {
                target_lang: (*target).into(),
            })
            .collect();
        captions_into(&dictionaries)
    }

    #[test]
    fn a_dictionary_serves_every_variant_of_its_language() {
        use TargetLanguage as L;
        assert_eq!(into(&["FR", "de"]), [L::Fr, L::FrCa, L::De]);
        assert_eq!(into(&["ZH"]), [L::ZhHans, L::ZhHant]);
        // DeepL's codes for them are not the catalog's.
        assert_eq!(into(&["NB", "TL"]), [L::Fil, L::No]);
        assert!(into(&["XX", ""]).is_empty());
        assert!(into(&[]).is_empty());
    }

    #[test]
    fn a_name_is_one_line_and_never_empty() {
        assert_eq!(named("  Board\n 2026 ", "id-1"), "Board 2026");
        assert_eq!(named(" ", "id-1"), "id-1");
    }

    #[test]
    fn only_an_id_as_deepl_gives_them_is_sent() {
        let glossary = |id: &str| DeepLGlossary {
            id: id.into(),
            name: "Board".into(),
            into: vec![TargetLanguage::Fr],
        };
        let terms = |id: &str| DeepLSpokenTerms {
            id: id.into(),
            name: "Names".into(),
        };
        let uuid = "def3a26b-3e84-45b3-84ae-0c0aaf3525f7";
        assert!(validate(None, None).is_ok());
        assert!(validate(Some(&glossary(uuid)), Some(&terms(uuid))).is_ok());
        for id in ["", "a b", "\"", "é", &"a".repeat(65)] {
            assert!(validate(Some(&glossary(id)), None).is_err(), "{id}");
            assert!(validate(None, Some(&terms(id))).is_err(), "{id}");
        }
    }
}
