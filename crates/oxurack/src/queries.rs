//! Deterministic current-rack query helpers.

use std::collections::BTreeSet;

use oxurack_core::Tag;

use crate::{TagMatch, TagScope};

pub(super) fn valid_hierarchical_path(path: &str) -> bool {
    !path.is_empty()
        && path.split('/').all(|segment| {
            !segment.is_empty()
                && segment.trim() == segment
                && !segment.chars().any(char::is_control)
        })
}

pub(super) fn tags_match(
    actual: &BTreeSet<Tag>,
    wanted: &BTreeSet<Tag>,
    mode: TagMatch,
    scope: TagScope,
) -> bool {
    let matches = |stored: &Tag, query: &Tag| match scope {
        TagScope::Exact => stored == query,
        TagScope::Subtree => {
            valid_hierarchical_path(stored.as_str())
                && (stored.as_str() == query.as_str()
                    || stored
                        .as_str()
                        .strip_prefix(query.as_str())
                        .is_some_and(|tail| tail.starts_with('/')))
        }
    };
    match mode {
        TagMatch::Any => actual
            .iter()
            .any(|tag| wanted.iter().any(|query| matches(tag, query))),
        TagMatch::All => wanted
            .iter()
            .all(|query| actual.iter().any(|tag| matches(tag, query))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtree_matching_respects_slashes_case_and_any_all() {
        let actual = ["voice", "voice/lead", "voiceover/lead", "Voice/lead"]
            .into_iter()
            .map(|value| Tag::new(value).unwrap())
            .collect::<BTreeSet<_>>();
        let voice = [Tag::new("voice").unwrap()].into_iter().collect();
        assert!(tags_match(&actual, &voice, TagMatch::Any, TagScope::Exact));
        assert!(tags_match(
            &actual,
            &voice,
            TagMatch::Any,
            TagScope::Subtree
        ));
        let descendant = [Tag::new("voice/lead").unwrap()].into_iter().collect();
        assert!(!tags_match(
            &descendant,
            &voice,
            TagMatch::Any,
            TagScope::Exact
        ));
        assert!(tags_match(
            &descendant,
            &voice,
            TagMatch::Any,
            TagScope::Subtree
        ));
        let voice_lead = [Tag::new("voice").unwrap(), Tag::new("voice/lead").unwrap()]
            .into_iter()
            .collect();
        assert!(tags_match(
            &actual,
            &voice_lead,
            TagMatch::All,
            TagScope::Exact
        ));
        let absent = [
            Tag::new("voice/lead").unwrap(),
            Tag::new("Voice/LEAD").unwrap(),
        ]
        .into_iter()
        .collect();
        assert!(!tags_match(
            &actual,
            &absent,
            TagMatch::All,
            TagScope::Subtree
        ));
        let boundary = [Tag::new("voice").unwrap()].into_iter().collect();
        assert!(!tags_match(
            &[Tag::new("voiceover/lead").unwrap()].into_iter().collect(),
            &boundary,
            TagMatch::Any,
            TagScope::Subtree
        ));
    }

    #[test]
    fn subtree_excludes_invalid_stored_paths_but_exact_keeps_legacy_values() {
        let legacy = [Tag::new("voice//lead").unwrap()].into_iter().collect();
        let voice = [Tag::new("voice").unwrap()].into_iter().collect();
        assert!(tags_match(&legacy, &legacy, TagMatch::Any, TagScope::Exact));
        assert!(!tags_match(
            &legacy,
            &voice,
            TagMatch::Any,
            TagScope::Subtree
        ));
    }
}
