//! Context-sensitive completion for the private rack-live terminal.
//!
//! Snapshots cross the parent/editor process boundary as bounded owned data.
//! This module deliberately has no access to the live rack.

use reedline::{CompletionResult, Span, Suggestion};

use super::protocol::{CableRow, ModuleRow, NoteRow, bounded_text};

pub(super) const MAX_MODULES: usize = 32;
pub(super) const MAX_MODULE_ITEMS: usize = 128;
pub(super) const MAX_CABLES: usize = 64;
pub(super) const MAX_NOTES: usize = 64;
pub(super) const MAX_SUGGESTIONS: usize = 64;
pub(super) const MAX_TOKEN_CHARS: usize = 128;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct CompletionSnapshot {
    pub(super) generation: u64,
    pub(super) commands: Vec<String>,
    pub(super) modules: Vec<ModuleRow>,
    pub(super) cables: Vec<CableRow>,
    pub(super) notes: Vec<NoteRow>,
    pub(super) truncated: bool,
}

impl CompletionSnapshot {
    fn module(&self, name: &str) -> Option<&ModuleRow> {
        self.modules.iter().find(|module| module.name == name)
    }

    fn module_names_with(&self, ports: impl Fn(&ModuleRow) -> &[String]) -> Vec<String> {
        self.modules
            .iter()
            .filter(|module| !ports(module).is_empty())
            .map(|module| module.name.clone())
            .collect()
    }

    fn routes(
        &self,
        source: &str,
        source_port: &str,
        target: &str,
        target_port: &str,
    ) -> Vec<usize> {
        self.cables
            .iter()
            .filter(|route| {
                route.source_module == source
                    && route.source_port == source_port
                    && route.target_module == target
                    && route.target_port == target_port
            })
            .map(|route| route.occurrence)
            .collect()
    }

    fn candidates(&self, prior: &[&str]) -> Vec<String> {
        const LABEL_OPS: &[&str] = &["get", "set", "clear"];
        const LABEL_TARGETS: &[&str] = &["rack", "module", "cable"];
        const LABEL_FIELDS: &[&str] = &["display_name", "description", "tags", "notes"];
        const NOTE_OPS: &[&str] = &["list", "add", "edit", "delete", "history"];
        match prior {
            [] => self.commands.clone(),
            ["remove"] | ["get"] | ["set"] => self.modules.iter().map(|m| m.name.clone()).collect(),
            ["get", module] | ["set", module] => self
                .module(module)
                .map_or_else(Vec::new, |row| row.parameters.clone()),
            ["watch"] => vec!["on".into(), "off".into()],
            ["controller"] => vec!["status".into()],
            ["find"] => vec!["exact".into(), "subtree".into(), "any".into(), "all".into()],
            ["find", "exact"] | ["find", "subtree"] => vec!["any".into(), "all".into()],
            ["patch"] | ["unpatch"] => self.module_names_with(|m| &m.outputs),
            ["patch", source] | ["unpatch", source] => self
                .module(source)
                .map_or_else(Vec::new, |m| m.outputs.clone()),
            ["patch", source, source_port] | ["unpatch", source, source_port] => {
                if self
                    .module(source)
                    .is_some_and(|m| m.outputs.iter().any(|p| p == source_port))
                {
                    self.module_names_with(|m| &m.inputs)
                } else {
                    Vec::new()
                }
            }
            ["patch", source, source_port, target] => {
                self.module(target).map_or_else(Vec::new, |m| {
                    if self
                        .module(source)
                        .is_some_and(|s| s.outputs.iter().any(|p| p == source_port))
                    {
                        m.inputs.clone()
                    } else {
                        Vec::new()
                    }
                })
            }
            ["unpatch", source, source_port, target] => {
                self.module(target).map_or_else(Vec::new, |m| {
                    if self
                        .module(source)
                        .is_some_and(|s| s.outputs.iter().any(|p| p == source_port))
                    {
                        m.inputs.clone()
                    } else {
                        Vec::new()
                    }
                })
            }
            ["unpatch", source, source_port, target, target_port] => self
                .routes(source, source_port, target, target_port)
                .into_iter()
                .map(|v| v.to_string())
                .collect(),
            ["label"] => LABEL_OPS.iter().map(|v| (*v).to_owned()).collect(),
            ["label", op] if LABEL_OPS.contains(op) => {
                LABEL_TARGETS.iter().map(|v| (*v).to_owned()).collect()
            }
            ["label", op, "rack"] if LABEL_OPS.contains(op) => {
                LABEL_FIELDS.iter().map(|v| (*v).to_owned()).collect()
            }
            ["label", op, "module"] if LABEL_OPS.contains(op) => {
                self.modules.iter().map(|m| m.name.clone()).collect()
            }
            ["label", op, "module", module]
                if LABEL_OPS.contains(op) && self.module(module).is_some() =>
            {
                LABEL_FIELDS.iter().map(|v| (*v).to_owned()).collect()
            }
            ["label", op, "cable"] if LABEL_OPS.contains(op) => {
                self.module_names_with(|m| &m.outputs)
            }
            ["label", op, "cable", source] if LABEL_OPS.contains(op) => self
                .module(source)
                .map_or_else(Vec::new, |m| m.outputs.clone()),
            ["label", op, "cable", source, source_port] if LABEL_OPS.contains(op) => {
                if self
                    .module(source)
                    .is_some_and(|m| m.outputs.iter().any(|p| p == source_port))
                {
                    self.module_names_with(|m| &m.inputs)
                } else {
                    Vec::new()
                }
            }
            ["label", op, "cable", source, source_port, target] if LABEL_OPS.contains(op) => {
                self.module(target).map_or_else(Vec::new, |m| {
                    if self
                        .module(source)
                        .is_some_and(|s| s.outputs.iter().any(|p| p == source_port))
                    {
                        m.inputs.clone()
                    } else {
                        Vec::new()
                    }
                })
            }
            [
                "label",
                op,
                "cable",
                source,
                source_port,
                target,
                target_port,
            ] if LABEL_OPS.contains(op) => self
                .routes(source, source_port, target, target_port)
                .into_iter()
                .map(|v| v.to_string())
                .collect(),
            [
                "label",
                op,
                "cable",
                source,
                source_port,
                target,
                target_port,
                occurrence,
            ] if LABEL_OPS.contains(op)
                && self
                    .routes(source, source_port, target, target_port)
                    .iter()
                    .any(|v| v.to_string() == *occurrence) =>
            {
                LABEL_FIELDS.iter().map(|v| (*v).to_owned()).collect()
            }
            ["note"] => NOTE_OPS.iter().map(|v| (*v).to_owned()).collect(),
            ["note", "edit"] | ["note", "delete"] => self
                .notes
                .iter()
                .filter(|n| n.active)
                .map(|n| n.id.to_string())
                .collect(),
            ["note", "history"] => self.notes.iter().map(|n| n.id.to_string()).collect(),
            ["scope-select"] => self
                .modules
                .iter()
                .flat_map(|m| {
                    m.scope_ports.iter().map(move |p| {
                        ron::to_string(&vec![(m.name.clone(), p.clone())]).unwrap_or_default()
                    })
                })
                .filter(|s| !s.is_empty())
                .collect(),
            ["scope"] => ["freeze", "live", "off", "resume", "status", "text"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            _ => Vec::new(),
        }
    }
}

pub(super) fn complete(snapshot: &CompletionSnapshot, line: &str, pos: usize) -> CompletionResult {
    if pos > line.len() || !line.is_char_boundary(pos) {
        return CompletionResult::fresh(Vec::new());
    }
    let prefix = &line[..pos];
    let start = prefix
        .char_indices()
        .rev()
        .find(|(_, ch)| ch.is_whitespace())
        .map_or(0, |(index, ch)| index + ch.len_utf8());
    let suffix = &line[pos..];
    let end = suffix
        .char_indices()
        .find(|(_, ch)| ch.is_whitespace())
        .map(|(index, _)| index)
        .map_or(line.len(), |index| pos + index);
    let cursor_prefix = &line[start..pos];
    if line[start..end].chars().count() > MAX_TOKEN_CHARS {
        return CompletionResult::fresh(Vec::new());
    }
    let prior = prefix[..start].split_whitespace().collect::<Vec<_>>();
    let mut candidates = snapshot.candidates(&prior);
    if matches!(
        prior.as_slice(),
        ["note", "edit"]
            | ["note", "delete"]
            | ["note", "history"]
            | ["unpatch", _, _, _, _]
            | ["label", _, "cable", _, _, _, _]
    ) {
        candidates.sort_by_key(|candidate| candidate.parse::<u64>().unwrap_or(u64::MAX));
    } else {
        candidates.sort();
    }
    candidates.dedup();
    let mut matching = candidates
        .into_iter()
        .filter(|candidate| candidate.starts_with(cursor_prefix))
        .collect::<Vec<_>>();
    let mut omitted =
        snapshot.truncated || matching.iter().any(|candidate| !valid_token(candidate));
    matching.retain(|candidate| valid_token(candidate));
    if matching.len() > MAX_SUGGESTIONS {
        omitted = true;
    }
    let description = omitted.then(|| bounded_text("completion data is truncated; use status, cables, or note list to inspect current state", 160));
    let suggestions: Vec<Suggestion> = matching
        .into_iter()
        .take(MAX_SUGGESTIONS)
        .map(|value| Suggestion {
            value,
            span: Span { start, end },
            description: description.clone(),
            append_whitespace: end == line.len()
                || !line[end..].chars().next().is_some_and(char::is_whitespace),
            ..Suggestion::default()
        })
        .collect();
    CompletionResult::fresh(suggestions)
}

fn valid_token(value: &str) -> bool {
    !value.is_empty()
        && value.chars().count() <= MAX_TOKEN_CHARS
        && !value.chars().any(char::is_whitespace)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> CompletionSnapshot {
        CompletionSnapshot {
            generation: 3,
            commands: [
                "help",
                "get",
                "set",
                "remove",
                "patch",
                "unpatch",
                "label",
                "note",
                "watch",
                "scope",
                "find",
                "scope-select",
                "save",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
            modules: vec![
                ModuleRow {
                    name: "clock_main".into(),
                    kind: "clock".into(),
                    parameters: vec!["bpm".into()],
                    inputs: vec![],
                    outputs: vec!["pulse".into()],
                    scope_ports: vec![],
                },
                ModuleRow {
                    name: "λfo.main".into(),
                    kind: "lfo".into(),
                    parameters: vec!["frequency_hz".into(), "inversion_probability".into()],
                    inputs: vec!["freq_in".into()],
                    outputs: vec!["bipolar_out".into()],
                    scope_ports: vec!["bipolar_out".into()],
                },
                ModuleRow {
                    name: "tm_main".into(),
                    kind: "turing_machine".into(),
                    parameters: vec!["inversion_probability".into()],
                    inputs: vec!["clock".into()],
                    outputs: vec!["gate".into()],
                    scope_ports: vec!["gate".into()],
                },
            ],
            cables: vec![CableRow {
                source_module: "clock_main".into(),
                source_port: "pulse".into(),
                target_module: "tm_main".into(),
                target_port: "clock".into(),
                occurrence: 0,
            }],
            notes: vec![
                NoteRow {
                    id: 1,
                    active: false,
                },
                NoteRow {
                    id: 2,
                    active: true,
                },
            ],
            truncated: false,
        }
    }

    fn values(snapshot: &CompletionSnapshot, line: &str, pos: usize) -> Vec<String> {
        complete(snapshot, line, pos)
            .suggestions()
            .iter()
            .map(|s| s.value.clone())
            .collect()
    }

    #[test]
    fn completion_uses_exact_context_and_never_falls_back_to_verbs() {
        let snapshot = sample();
        let line = "get λfo.main inversion_p";
        assert_eq!(
            values(&snapshot, line, line.len()),
            vec!["inversion_probability"]
        );
        let line = "patch clock_main pu";
        assert_eq!(values(&snapshot, line, line.len()), vec!["pulse"]);
        let line = "patch clock_main pulse ";
        assert_eq!(
            values(&snapshot, line, line.len()),
            vec!["tm_main", "λfo.main"]
        );
        let line = "patch clock_main pulse tm_main c";
        assert_eq!(values(&snapshot, line, line.len()), vec!["clock"]);
        let line = "unpatch clock_main pulse tm_main clock ";
        assert_eq!(values(&snapshot, line, line.len()), vec!["0"]);
        let line = "label set cable clock_main pulse tm_main clock 0 ";
        assert_eq!(
            values(&snapshot, line, line.len()),
            vec!["description", "display_name", "notes", "tags"]
        );
        let line = "note history ";
        assert_eq!(values(&snapshot, line, line.len()), vec!["1", "2"]);
        let line = "note edit ";
        assert_eq!(values(&snapshot, line, line.len()), vec!["2"]);
        let line = "save /tmp/";
        assert!(values(&snapshot, line, line.len()).is_empty());
        let line = "set tm_main inversion_probability ";
        assert!(values(&snapshot, line, line.len()).is_empty());
        let line = "garbage ";
        assert!(values(&snapshot, line, line.len()).is_empty());
    }

    #[test]
    fn spans_replace_the_full_utf8_token_and_preserve_suffix() {
        let snapshot = sample();
        let line = "get λfo.main inversion_probability 0.5";
        let cursor = line.find("inversion_probability").unwrap() + 8;
        let result = complete(&snapshot, line, cursor);
        let suggestion = result.suggestions().first().unwrap();
        assert_eq!(suggestion.span, Span { start: 14, end: 35 });
        let mut line = line.to_owned();
        line.replace_range(
            suggestion.span.start..suggestion.span.end,
            &suggestion.value,
        );
        assert_eq!(line, "get λfo.main inversion_probability 0.5");
        let unicode = complete(
            &snapshot,
            "get λfo.main inversion_p suffix",
            "get λfo.main inversion_p".len(),
        );
        assert_eq!(unicode.suggestions()[0].span.start, "get λfo.main ".len());
        assert!(complete(&snapshot, "λ get", 1).suggestions().is_empty());
    }

    #[test]
    fn current_state_filters_directions_and_deleted_note_ids() {
        let mut snapshot = sample();
        assert!(
            values(
                &snapshot,
                "patch clock_main clock",
                "patch clock_main clock".len()
            )
            .is_empty()
        );
        assert!(values(&snapshot, "patch clock_main pulse tm_main gate", 36).is_empty());
        assert!(values(&snapshot, "unpatch clock_main pulse tm_main clock 1", 40).is_empty());
        snapshot.modules.retain(|module| module.name != "λfo.main");
        assert!(values(&snapshot, "remove lfo", 10).is_empty());
    }

    #[test]
    fn unpatch_completes_only_modules_with_input_ports_at_the_target_position() {
        let snapshot = sample();
        assert_eq!(
            values(
                &snapshot,
                "unpatch clock_main pulse ",
                "unpatch clock_main pulse ".len()
            ),
            vec!["tm_main", "λfo.main"]
        );
        assert!(
            values(
                &snapshot,
                "unpatch clock_main clock",
                "unpatch clock_main clock".len()
            )
            .is_empty()
        );
        assert!(
            values(
                &snapshot,
                "unpatch clock_main pulse tm_main gate",
                "unpatch clock_main pulse tm_main gate".len()
            )
            .is_empty()
        );
    }

    #[test]
    fn unicode_whitespace_delimiters_keep_valid_byte_boundaries() {
        let snapshot = sample();
        for delimiter in ['\u{00a0}', '\u{2003}', '\u{3000}'] {
            let line = format!("get{delimiter}tm_m");
            assert_eq!(
                values(&snapshot, &line, line.len()),
                vec!["tm_main"],
                "{delimiter:?}"
            );
            let line = format!("get{delimiter}tm_main{delimiter}inv");
            assert_eq!(
                values(&snapshot, &line, line.len()),
                vec!["inversion_probability"],
                "{delimiter:?}"
            );
            let invalid = line.find(delimiter).unwrap() + 1;
            assert!(complete(&snapshot, &line, invalid).suggestions().is_empty());
        }
    }

    #[test]
    fn same_token_right_suffix_is_filtered_by_cursor_prefix_and_replaced_whole() {
        let snapshot = sample();
        let get = "get tm_main invZZ";
        let cursor = get.find("ZZ").unwrap();
        let suggestion = complete(&snapshot, get, cursor).suggestions()[0].clone();
        assert_eq!(suggestion.value, "inversion_probability");
        assert_eq!(
            suggestion.span,
            Span {
                start: 12,
                end: get.len()
            }
        );
        let mut applied = get.to_owned();
        applied.replace_range(
            suggestion.span.start..suggestion.span.end,
            &suggestion.value,
        );
        if suggestion.append_whitespace {
            applied.insert_str(suggestion.span.start + suggestion.value.len(), " ");
        }
        assert_eq!(applied, "get tm_main inversion_probability ");

        let set = "set tm_main invZZ 0.375";
        let cursor = set.find("ZZ").unwrap();
        let suggestion = complete(&snapshot, set, cursor).suggestions()[0].clone();
        assert_eq!(suggestion.value, "inversion_probability");
        assert_eq!(suggestion.span, Span { start: 12, end: 17 });
        assert!(!suggestion.append_whitespace);
        let mut applied = set.to_owned();
        applied.replace_range(
            suggestion.span.start..suggestion.span.end,
            &suggestion.value,
        );
        assert_eq!(applied, "set tm_main inversion_probability 0.375");
    }

    #[test]
    fn every_finite_argument_family_and_raw_boundary_is_explicit() {
        let snapshot = sample();
        let cases = [
            ("he", vec!["help"]),
            ("remove λ", vec!["λfo.main"]),
            ("get tm_main inv", vec!["inversion_probability"]),
            ("set clock_main b", vec!["bpm"]),
            ("watch o", vec!["off", "on"]),
            ("find a", vec!["all", "any"]),
            ("label ", vec!["clear", "get", "set"]),
            ("label set ", vec!["cable", "module", "rack"]),
            (
                "label set rack ",
                vec!["description", "display_name", "notes", "tags"],
            ),
            (
                "label set module ",
                vec!["clock_main", "tm_main", "λfo.main"],
            ),
            (
                "label get module tm_main ",
                vec!["description", "display_name", "notes", "tags"],
            ),
            ("label set cable clock_main pulse tm_main clock ", vec!["0"]),
            (
                "label set cable clock_main pulse tm_main clock 0 ",
                vec!["description", "display_name", "notes", "tags"],
            ),
            ("note ", vec!["add", "delete", "edit", "history", "list"]),
            ("note delete ", vec!["2"]),
            ("note history ", vec!["1", "2"]),
        ];
        for (line, expected) in cases {
            assert_eq!(values(&snapshot, line, line.len()), expected, "{line:?}");
        }
        let scope = values(&snapshot, "scope-select ", "scope-select ".len());
        assert_eq!(scope.len(), 2);
        assert!(scope.contains(&"[(\"λfo.main\",\"bipolar_out\")]".to_owned()));
        assert!(scope.contains(&"[(\"tm_main\",\"gate\")]".to_owned()));
        assert_eq!(
            values(&snapshot, "scope ", "scope ".len()),
            vec!["freeze", "live", "off", "resume", "status", "text"]
        );
        for line in [
            "load /tmp/",
            "save /tmp/",
            "scope-save /tmp/",
            "set tm_main inversion_probability 0.5",
            "label set rack tags [\"raw\"]",
            "note add (\"payload\", None)",
            "scope-select [(\"tm_main\", \"gate\"),",
            "status ",
            "help ",
            "unknown argument ",
        ] {
            assert!(values(&snapshot, line, line.len()).is_empty(), "{line:?}");
        }
    }

    #[test]
    fn truncation_is_explained_and_candidate_list_is_capped() {
        let mut snapshot = sample();
        snapshot.commands = (0..100).map(|index| format!("verb{index:03}")).collect();
        let result = complete(&snapshot, "", 0);
        assert_eq!(result.suggestions().len(), MAX_SUGGESTIONS);
        assert!(result.suggestions().iter().all(|item| {
            item.description
                .as_deref()
                .is_some_and(|text| text.contains("truncated"))
        }));
    }

    #[test]
    fn omitted_unrepresentable_candidate_is_explained() {
        let mut snapshot = sample();
        snapshot.commands.push("x".repeat(MAX_TOKEN_CHARS + 1));
        let result = complete(&snapshot, "", 0);
        assert!(result.suggestions().iter().all(|item| {
            item.description
                .as_deref()
                .is_some_and(|text| text.contains("truncated"))
        }));
    }
}
