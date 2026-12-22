//! A folder under a domain that is not a content type holds pages nothing
//! indexes. Reported per folder, so a corpus laid out by another convention
//! hears why its pages are missing instead of seeing them vanish.

use super::{Corpus, CorpusRule, corpus_violation};
use crate::collection_mask::CONTENT_TYPES;
use crate::lint::Violation;
use crate::trust;

pub(crate) struct ContentTypeFoldersRule;

impl CorpusRule for ContentTypeFoldersRule {
    fn id(&self) -> &'static str {
        "content-type-folders"
    }

    fn check(&self, corpus: &Corpus) -> Vec<Violation> {
        corpus
            .untyped_folders
            .iter()
            .map(|folder| {
                let folder = trust::strip_control_chars(folder);
                let name = folder.rsplit('/').next().unwrap_or(&folder);
                corpus_violation(
                    self,
                    &format!("{folder}/"),
                    format!(
                        "holds markdown pages that are not indexed: {name:?} is not a content type ({})",
                        CONTENT_TYPES.join(", ")
                    ),
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lint::rules::corpus_of;

    #[test]
    fn each_untyped_folder_is_reported_once_with_the_known_types() {
        let mut corpus = corpus_of(&[]);
        corpus.untyped_folders = vec!["concepts/guides".to_string()];
        let out = ContentTypeFoldersRule.check(&corpus);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].path, "concepts/guides/");
        assert!(out[0].message.contains("\"guides\""));
        assert!(out[0].message.contains("explanation"));
    }

    #[test]
    fn a_corpus_without_untyped_folders_is_clean() {
        assert!(ContentTypeFoldersRule.check(&corpus_of(&[])).is_empty());
    }
}
