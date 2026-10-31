//! Persistent rack-note identities, histories, validation, and mutations.

use bevy_ecs::prelude::{Message, Resource};
use bevy_ecs::world::World;
use serde::{Deserialize, Serialize};

use crate::{ChangeSource, CoreError, LabelChanged, LabelKind, LabelValue, PatchHandle};

/// Stable, patch-local identity for a rack note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NoteId(pub u64);

impl NoteId {
    /// Returns the numeric note identity.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// One authored version of a note, or its deletion tombstone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteRevision {
    /// One-based position in this note's history.
    pub revision: u64,
    /// Explicit author, if supplied.
    pub author: Option<String>,
    /// Text for a live revision; `None` marks deletion.
    pub text: Option<String>,
}

/// A note and its complete retained revision history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteRecord {
    /// Stable patch-local identity.
    pub id: NoteId,
    /// Ordered history, beginning at revision one.
    pub revisions: Vec<NoteRevision>,
}

/// Serialized journal representation for persistent rack notes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteJournal {
    /// Next stable identity to allocate.
    pub next_id: u64,
    /// Notes in creation order, including deleted notes.
    pub notes: Vec<NoteRecord>,
}

/// Errors from note validation and operations.
#[non_exhaustive]
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum NoteError {
    /// An explicit author is empty or whitespace-only.
    #[error("author must contain a non-whitespace character")]
    InvalidAuthor,
    /// The note identity does not exist.
    #[error("unknown note id {0:?}")]
    UnknownNote(NoteId),
    /// The note is already deleted.
    #[error("note id {0:?} is deleted")]
    DeletedNote(NoteId),
    /// No representable next note identity remains.
    #[error("note identity counter is exhausted")]
    IdExhausted,
    /// No representable next revision remains for the note.
    #[error("revision counter is exhausted for note id {0:?}")]
    RevisionExhausted(NoteId),
    /// The legacy representation cannot be migrated from this schema version.
    #[error("note migration is unsupported for patch version '{version}'")]
    UnsupportedMigration { version: String },
    /// A journal must use schema version 1.1.
    #[error("note journal requires patch version 1.1, got '{version}'")]
    WrongJournalVersion { version: String },
    /// Legacy notes and a journal both contain data.
    #[error("legacy notes and note journal cannot both contain data")]
    MixedRepresentations,
    /// The journal violates its serialized invariants.
    #[error("invalid note journal: {reason}")]
    InvalidJournal { reason: String },
}

/// One schema-version authority for the currently loaded patch.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct PatchVersion(String);

impl Default for PatchVersion {
    fn default() -> Self {
        Self("1.0".to_owned())
    }
}

impl PatchVersion {
    /// Returns the active patch schema version.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub(crate) fn set(&mut self, version: impl Into<String>) {
        self.0 = version.into();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum NoteRepresentation {
    Legacy(Vec<String>),
    Journal(NoteJournal),
}

/// The single canonical runtime representation of rack notes.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct NoteStore(NoteRepresentation);

impl Default for NoteStore {
    fn default() -> Self {
        Self(NoteRepresentation::Legacy(Vec::new()))
    }
}

impl From<Vec<String>> for NoteStore {
    fn from(notes: Vec<String>) -> Self {
        Self::legacy(notes)
    }
}

impl NoteStore {
    /// Creates a legacy list-backed note store.
    #[must_use]
    pub fn legacy(notes: Vec<String>) -> Self {
        Self(NoteRepresentation::Legacy(notes))
    }

    /// Returns the active note texts in stable creation order.
    #[must_use]
    pub fn active_texts(&self) -> Vec<String> {
        match &self.0 {
            NoteRepresentation::Legacy(notes) => notes.clone(),
            NoteRepresentation::Journal(journal) => journal
                .notes
                .iter()
                .filter_map(|note| {
                    note.revisions
                        .last()
                        .and_then(|revision| revision.text.clone())
                })
                .collect(),
        }
    }

    /// Projects the runtime store into the compatible patch wire fields.
    #[must_use]
    pub fn wire_fields(&self) -> (Vec<String>, Option<NoteJournal>) {
        match &self.0 {
            NoteRepresentation::Legacy(notes) => (notes.clone(), None),
            NoteRepresentation::Journal(journal) => (Vec::new(), Some(journal.clone())),
        }
    }

    pub(crate) fn from_config(
        notes: Vec<String>,
        journal: Option<NoteJournal>,
    ) -> Result<Self, NoteError> {
        if journal.is_some() && !notes.is_empty() {
            return Err(NoteError::MixedRepresentations);
        }
        Ok(match journal {
            Some(journal) => Self(NoteRepresentation::Journal(journal)),
            None => Self::legacy(notes),
        })
    }

    fn records(&self) -> Vec<NoteRecord> {
        match &self.0 {
            NoteRepresentation::Legacy(texts) => texts
                .iter()
                .enumerate()
                .map(|(index, text)| NoteRecord {
                    id: NoteId((index as u64) + 1),
                    revisions: vec![NoteRevision {
                        revision: 1,
                        author: None,
                        text: Some(text.clone()),
                    }],
                })
                .collect(),
            NoteRepresentation::Journal(journal) => journal.notes.clone(),
        }
    }

    fn migrate(self, version: &str) -> Result<Self, NoteError> {
        match self.0 {
            NoteRepresentation::Journal(journal) => Ok(Self(NoteRepresentation::Journal(journal))),
            NoteRepresentation::Legacy(texts) if version == "1.0" => {
                let mut notes = Vec::with_capacity(texts.len());
                for (index, text) in texts.into_iter().enumerate() {
                    let id = u64::try_from(index)
                        .ok()
                        .and_then(|i| i.checked_add(1))
                        .ok_or(NoteError::IdExhausted)?;
                    notes.push(NoteRecord {
                        id: NoteId(id),
                        revisions: vec![NoteRevision {
                            revision: 1,
                            author: None,
                            text: Some(text),
                        }],
                    });
                }
                let next_id = u64::try_from(notes.len())
                    .ok()
                    .and_then(|n| n.checked_add(1))
                    .ok_or(NoteError::IdExhausted)?;
                Ok(Self(NoteRepresentation::Journal(NoteJournal {
                    next_id,
                    notes,
                })))
            }
            NoteRepresentation::Legacy(_) => Err(NoteError::UnsupportedMigration {
                version: version.to_owned(),
            }),
        }
    }
}

/// A typed receipt for a newly created note.
#[derive(Message, Debug, Clone, PartialEq)]
pub struct NoteCreated {
    /// New note identity.
    pub id: NoteId,
    /// Initial revision.
    pub revision: NoteRevision,
    /// Mutation provenance.
    pub source: ChangeSource,
}
/// A typed receipt for an appended note revision.
#[derive(Message, Debug, Clone, PartialEq)]
pub struct NoteEdited {
    /// Note identity.
    pub id: NoteId,
    /// Prior active revision.
    pub previous: NoteRevision,
    /// Appended revision.
    pub new: NoteRevision,
    /// Mutation provenance.
    pub source: ChangeSource,
}
/// A typed receipt for a note deletion tombstone.
#[derive(Message, Debug, Clone, PartialEq)]
pub struct NoteDeleted {
    /// Note identity.
    pub id: NoteId,
    /// Prior active revision.
    pub previous: NoteRevision,
    /// Appended tombstone.
    pub new: NoteRevision,
    /// Mutation provenance.
    pub source: ChangeSource,
}
/// A typed load receipt for one complete note record.
#[derive(Message, Debug, Clone, PartialEq)]
pub struct NoteLoaded {
    /// Stored note and full history.
    pub note: NoteRecord,
    /// Load provenance.
    pub source: crate::PatchSource,
}

#[derive(Debug, Clone)]
pub(crate) enum NoteDelta {
    Created(NoteId, NoteRevision),
    Edited(NoteId, NoteRevision, NoteRevision),
    Deleted(NoteId, NoteRevision, NoteRevision),
}

/// Returns every note, including tombstones, for the active patch.
pub fn notes(world: &World) -> Result<Vec<NoteRecord>, CoreError> {
    require_patch(world)?;
    Ok(world
        .get_resource::<crate::RackMeta>()
        .map(|meta| meta.notes.records())
        .unwrap_or_default())
}

/// Returns the full revision history for one note.
pub fn note_history(world: &World, id: NoteId) -> Result<Vec<NoteRevision>, CoreError> {
    let records = notes(world)?;
    records
        .into_iter()
        .find(|note| note.id == id)
        .map(|note| note.revisions)
        .ok_or_else(|| NoteError::UnknownNote(id).into())
}

/// Adds a note and returns its stable identity.
pub fn add_note(
    world: &mut World,
    text: &str,
    author: Option<&str>,
    source: ChangeSource,
) -> Result<NoteId, CoreError> {
    require_patch(world)?;
    validate_author(author)?;
    let version = world.resource::<PatchVersion>().as_str().to_owned();
    let store = world
        .resource::<crate::RackMeta>()
        .notes
        .clone()
        .migrate(&version)?;
    let mut journal = match store.0 {
        NoteRepresentation::Journal(j) => j,
        NoteRepresentation::Legacy(_) => unreachable!(),
    };
    let id = NoteId(journal.next_id);
    let next = journal
        .next_id
        .checked_add(1)
        .ok_or(NoteError::IdExhausted)?;
    let revision = NoteRevision {
        revision: 1,
        author: author.map(str::to_owned),
        text: Some(text.to_owned()),
    };
    journal.next_id = next;
    journal.notes.push(NoteRecord {
        id,
        revisions: vec![revision.clone()],
    });
    let mut new_store = NoteStore(NoteRepresentation::Journal(journal));
    finish_write(
        world,
        &mut new_store,
        vec![NoteDelta::Created(id, revision)],
        source,
    )?;
    Ok(id)
}

/// Appends a new text revision to an active note.
pub fn edit_note(
    world: &mut World,
    id: NoteId,
    text: &str,
    author: Option<&str>,
    source: ChangeSource,
) -> Result<(), CoreError> {
    mutate_existing(world, id, text, author, source, false)
}

/// Appends a deletion tombstone to an active note.
pub fn delete_note(
    world: &mut World,
    id: NoteId,
    author: Option<&str>,
    source: ChangeSource,
) -> Result<(), CoreError> {
    mutate_existing(world, id, "", author, source, true)
}

fn mutate_existing(
    world: &mut World,
    id: NoteId,
    text: &str,
    author: Option<&str>,
    source: ChangeSource,
    delete: bool,
) -> Result<(), CoreError> {
    require_patch(world)?;
    validate_author(author)?;
    let version = world.resource::<PatchVersion>().as_str().to_owned();
    let store = world
        .resource::<crate::RackMeta>()
        .notes
        .clone()
        .migrate(&version)?;
    let mut journal = match store.0 {
        NoteRepresentation::Journal(j) => j,
        NoteRepresentation::Legacy(_) => unreachable!(),
    };
    let note = journal
        .notes
        .iter_mut()
        .find(|note| note.id == id)
        .ok_or(NoteError::UnknownNote(id))?;
    let previous = note
        .revisions
        .last()
        .cloned()
        .ok_or_else(|| NoteError::InvalidJournal {
            reason: format!("note {id:?} has no revisions"),
        })?;
    if previous.text.is_none() {
        return Err(NoteError::DeletedNote(id).into());
    }
    let revision_number = previous
        .revision
        .checked_add(1)
        .ok_or(NoteError::RevisionExhausted(id))?;
    let new = NoteRevision {
        revision: revision_number,
        author: author.map(str::to_owned),
        text: if delete { None } else { Some(text.to_owned()) },
    };
    note.revisions.push(new.clone());
    let delta = if delete {
        NoteDelta::Deleted(id, previous, new)
    } else {
        NoteDelta::Edited(id, previous, new)
    };
    finish_write(
        world,
        &mut NoteStore(NoteRepresentation::Journal(journal)),
        vec![delta],
        source,
    )
}

fn finish_write(
    world: &mut World,
    store: &mut NoteStore,
    deltas: Vec<NoteDelta>,
    source: ChangeSource,
) -> Result<(), CoreError> {
    let old = world.resource::<crate::RackMeta>().notes.active_texts();
    let new = store.active_texts();
    world.resource_mut::<crate::RackMeta>().notes = store.clone();
    if matches!(world.resource::<PatchVersion>().as_str(), "1.0") {
        world.resource_mut::<PatchVersion>().set("1.1");
    }
    emit_deltas(world, deltas, source.clone());
    emit_notes_label(world, old, new, source);
    Ok(())
}

pub(crate) fn replace_notes(
    world: &mut World,
    texts: &[String],
    source: ChangeSource,
) -> Result<(), CoreError> {
    require_patch(world)?;
    let version = world.resource::<PatchVersion>().as_str().to_owned();
    let current = world.resource::<crate::RackMeta>().notes.clone();
    match current.0.clone() {
        NoteRepresentation::Legacy(_) => {
            let old = current.active_texts();
            let new = texts.to_vec();
            world.resource_mut::<crate::RackMeta>().notes = NoteStore::legacy(new.clone());
            emit_notes_label(world, old, new, source);
            Ok(())
        }
        NoteRepresentation::Journal(mut journal) => {
            let mut deltas = Vec::new();
            for note in &mut journal.notes {
                let previous = note
                    .revisions
                    .last()
                    .cloned()
                    .expect("validated journal has revisions");
                if previous.text.is_some() {
                    let next = previous
                        .revision
                        .checked_add(1)
                        .ok_or(NoteError::RevisionExhausted(note.id))?;
                    let tombstone = NoteRevision {
                        revision: next,
                        author: None,
                        text: None,
                    };
                    note.revisions.push(tombstone.clone());
                    deltas.push(NoteDelta::Deleted(note.id, previous, tombstone));
                }
            }
            let count = u64::try_from(texts.len()).map_err(|_| NoteError::IdExhausted)?;
            journal
                .next_id
                .checked_add(count)
                .ok_or(NoteError::IdExhausted)?;
            // The counter represents a usable successor, so MAX itself is not allocatable.
            let mut next_id = journal.next_id;
            for text in texts {
                let id = NoteId(next_id);
                next_id = next_id.checked_add(1).ok_or(NoteError::IdExhausted)?;
                let revision = NoteRevision {
                    revision: 1,
                    author: None,
                    text: Some(text.clone()),
                };
                journal.notes.push(NoteRecord {
                    id,
                    revisions: vec![revision.clone()],
                });
                deltas.push(NoteDelta::Created(id, revision));
            }
            journal.next_id = next_id;
            let new_store = NoteStore(NoteRepresentation::Journal(journal));
            let old = current.active_texts();
            let new = new_store.active_texts();
            world.resource_mut::<crate::RackMeta>().notes = new_store;
            let _ = version;
            emit_deltas(world, deltas, source.clone());
            emit_notes_label(world, old, new, source);
            Ok(())
        }
    }
}

pub(crate) fn validate_config(
    version: &str,
    legacy: &[String],
    journal: Option<&NoteJournal>,
) -> Result<(), NoteError> {
    let Some(journal) = journal else {
        return Ok(());
    };
    if !legacy.is_empty() {
        return Err(NoteError::MixedRepresentations);
    }
    if version != "1.1" {
        return Err(NoteError::WrongJournalVersion {
            version: version.to_owned(),
        });
    }
    if journal.next_id == 0 {
        return invalid("next_id is zero");
    }
    let mut previous_id = 0;
    for note in &journal.notes {
        if note.id.0 == 0 {
            return invalid("note id is zero");
        }
        if note.id.0 <= previous_id {
            return invalid(format!(
                "note ids are not strictly increasing at {:?}",
                note.id
            ));
        }
        previous_id = note.id.0;
        if note.revisions.is_empty() {
            return invalid(format!("note {:?} has no revisions", note.id));
        }
        for (index, revision) in note.revisions.iter().enumerate() {
            let expected = u64::try_from(index)
                .ok()
                .and_then(|n| n.checked_add(1))
                .ok_or(NoteError::RevisionExhausted(note.id))?;
            if revision.revision != expected {
                return invalid(format!(
                    "note {:?} revision {} is not consecutive",
                    note.id, revision.revision
                ));
            }
            if revision
                .author
                .as_deref()
                .is_some_and(|author| author.trim().is_empty())
            {
                return invalid(format!(
                    "note {:?} revision {} has a whitespace-only author",
                    note.id, revision.revision
                ));
            }
            if index == 0 && revision.text.is_none() {
                return invalid(format!("note {:?} starts deleted", note.id));
            }
            if revision.text.is_none() && index + 1 != note.revisions.len() {
                return invalid(format!("note {:?} has a non-final deletion", note.id));
            }
        }
    }
    if journal.next_id <= previous_id {
        return invalid("next_id is not greater than every note id");
    }
    Ok(())
}

pub(crate) fn loaded_records(store: &NoteStore) -> Vec<NoteRecord> {
    store.records()
}

fn invalid<T>(reason: impl Into<String>) -> Result<T, NoteError> {
    Err(NoteError::InvalidJournal {
        reason: reason.into(),
    })
}
fn validate_author(author: Option<&str>) -> Result<(), NoteError> {
    if author.is_some_and(|value| value.trim().is_empty()) {
        Err(NoteError::InvalidAuthor)
    } else {
        Ok(())
    }
}
fn require_patch(world: &World) -> Result<(), CoreError> {
    world
        .get_resource::<PatchHandle>()
        .map(|_| ())
        .ok_or(CoreError::NoPatchLoaded)
}

fn emit_deltas(world: &mut World, deltas: Vec<NoteDelta>, source: ChangeSource) {
    for delta in deltas {
        match delta {
            NoteDelta::Created(id, revision) => {
                world.write_message(NoteCreated {
                    id,
                    revision: revision.clone(),
                    source: source.clone(),
                });
                crate::observation::stage(
                    world,
                    crate::OwnedChange::NoteCreated {
                        id,
                        revision,
                        source: source.clone(),
                    },
                );
            }
            NoteDelta::Edited(id, previous, new) => {
                world.write_message(NoteEdited {
                    id,
                    previous: previous.clone(),
                    new: new.clone(),
                    source: source.clone(),
                });
                crate::observation::stage(
                    world,
                    crate::OwnedChange::NoteEdited {
                        id,
                        previous,
                        new,
                        source: source.clone(),
                    },
                );
            }
            NoteDelta::Deleted(id, previous, new) => {
                world.write_message(NoteDeleted {
                    id,
                    previous: previous.clone(),
                    new: new.clone(),
                    source: source.clone(),
                });
                crate::observation::stage(
                    world,
                    crate::OwnedChange::NoteDeleted {
                        id,
                        previous,
                        new,
                        source: source.clone(),
                    },
                );
            }
        }
    }
}

fn emit_notes_label(
    world: &mut World,
    previous: Vec<String>,
    new: Vec<String>,
    source: ChangeSource,
) {
    world.write_message(LabelChanged {
        entity: None,
        instance_name: String::new(),
        kind: LabelKind::Notes,
        previous: Some(LabelValue::Notes(previous.clone())),
        new: LabelValue::Notes(new.clone()),
        source: source.clone(),
    });
    crate::observation::stage(
        world,
        crate::OwnedChange::LabelChanged {
            target: crate::LogicalTarget::Rack,
            kind: LabelKind::Notes,
            previous: Some(LabelValue::Notes(previous)),
            new: LabelValue::Notes(new),
            source,
        },
    );
}

pub(crate) fn emit_loaded(world: &mut World, store: &NoteStore, source: crate::PatchSource) {
    for note in loaded_records(store) {
        world.write_message(NoteLoaded {
            note: note.clone(),
            source: source.clone(),
        });
        crate::observation::stage(
            world,
            crate::OwnedChange::NoteLoaded {
                note,
                source: source.clone(),
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_app::App;
    use std::collections::HashMap;

    #[test]
    fn wire_projection_retains_duplicates_empty_strings_and_none_distinctions() {
        let legacy = NoteStore::legacy(vec!["same".into(), "same".into(), String::new()]);
        assert_eq!(legacy.active_texts(), vec!["same", "same", ""]);
        let (notes, journal) = legacy.wire_fields();
        assert_eq!(notes.len(), 3);
        assert!(journal.is_none());
        let journal = NoteJournal {
            next_id: 2,
            notes: vec![NoteRecord {
                id: NoteId(1),
                revisions: vec![
                    NoteRevision {
                        revision: 1,
                        author: None,
                        text: Some(String::new()),
                    },
                    NoteRevision {
                        revision: 2,
                        author: Some("A".into()),
                        text: None,
                    },
                ],
            }],
        };
        validate_config("1.1", &[], Some(&journal)).unwrap();
        assert!(
            NoteStore(NoteRepresentation::Journal(journal))
                .active_texts()
                .is_empty()
        );
    }

    #[test]
    fn journal_validation_rejects_nonconsecutive_or_unordered_inputs() {
        let journal = NoteJournal {
            next_id: 3,
            notes: vec![NoteRecord {
                id: NoteId(2),
                revisions: vec![NoteRevision {
                    revision: 2,
                    author: None,
                    text: Some("bad".into()),
                }],
            }],
        };
        assert!(matches!(
            validate_config("1.1", &[], Some(&journal)),
            Err(NoteError::InvalidJournal { .. })
        ));
        assert!(matches!(
            validate_config("1.0", &[], Some(&journal)),
            Err(NoteError::WrongJournalVersion { .. })
        ));
    }

    #[test]
    fn journal_validation_checks_wire_invariants_and_names_bad_author_location() {
        let valid = NoteJournal {
            next_id: 3,
            notes: vec![NoteRecord {
                id: NoteId(2),
                revisions: vec![NoteRevision {
                    revision: 1,
                    author: None,
                    text: Some(String::new()),
                }],
            }],
        };
        validate_config("1.1", &[], Some(&valid)).unwrap();
        assert!(matches!(
            validate_config("1.1", &["legacy".into()], Some(&valid)),
            Err(NoteError::MixedRepresentations)
        ));
        assert!(matches!(
            validate_config("1.0", &[], Some(&valid)),
            Err(NoteError::WrongJournalVersion { .. })
        ));
        let mut invalid = valid.clone();
        invalid.notes[0].revisions[0].author = Some(" \t".into());
        assert!(
            matches!(validate_config("1.1", &[], Some(&invalid)), Err(NoteError::InvalidJournal { reason }) if reason.contains("NoteId(2)") && reason.contains("revision 1"))
        );
        invalid = valid.clone();
        invalid.next_id = 2;
        assert!(matches!(
            validate_config("1.1", &[], Some(&invalid)),
            Err(NoteError::InvalidJournal { .. })
        ));
        invalid = valid.clone();
        invalid.notes[0].revisions.clear();
        assert!(matches!(
            validate_config("1.1", &[], Some(&invalid)),
            Err(NoteError::InvalidJournal { .. })
        ));
        invalid = valid.clone();
        invalid.notes[0].revisions[0].text = None;
        assert!(matches!(
            validate_config("1.1", &[], Some(&invalid)),
            Err(NoteError::InvalidJournal { .. })
        ));
    }

    #[test]
    fn legacy_mutations_migrate_once_and_preserve_identity_and_tombstones() {
        let mut app = App::new();
        app.add_plugins(crate::CorePlugin);
        app.world_mut().insert_resource(PatchHandle {
            modules: HashMap::new(),
        });
        app.world_mut().resource_mut::<crate::RackMeta>().notes =
            vec!["same".into(), "same".into(), String::new()].into();

        assert_eq!(
            notes(app.world())
                .unwrap()
                .iter()
                .map(|record| record.id.get())
                .collect::<Vec<_>>(),
            [1, 2, 3]
        );
        assert_eq!(app.world().resource::<PatchVersion>().as_str(), "1.0");
        edit_note(
            app.world_mut(),
            NoteId(2),
            "B",
            Some("Duncan"),
            ChangeSource::DirectApi,
        )
        .unwrap();
        assert_eq!(app.world().resource::<PatchVersion>().as_str(), "1.1");
        assert_eq!(
            add_note(app.world_mut(), "C", None, ChangeSource::DirectApi).unwrap(),
            NoteId(4)
        );
        delete_note(
            app.world_mut(),
            NoteId(1),
            Some("Marjorie"),
            ChangeSource::DirectApi,
        )
        .unwrap();

        let records = notes(app.world()).unwrap();
        assert_eq!(records[0].revisions[1].text, None);
        assert_eq!(records[1].revisions[1].text.as_deref(), Some("B"));
        assert_eq!(records[2].revisions[0].text.as_deref(), Some(""));
        assert_eq!(records[3].revisions[0].text.as_deref(), Some("C"));
        assert_eq!(
            app.world()
                .resource::<crate::RackMeta>()
                .notes
                .active_texts(),
            ["B", "", "C"]
        );
        assert!(matches!(
            edit_note(
                app.world_mut(),
                NoteId(1),
                "revive",
                None,
                ChangeSource::DirectApi
            ),
            Err(CoreError::Note(NoteError::DeletedNote(NoteId(1))))
        ));
    }

    #[test]
    fn failed_first_write_does_not_publish_migration_or_accept_blank_author() {
        let mut app = App::new();
        app.add_plugins(crate::CorePlugin);
        app.world_mut().insert_resource(PatchHandle {
            modules: HashMap::new(),
        });
        app.world_mut().resource_mut::<crate::RackMeta>().notes = vec!["legacy".into()].into();

        assert!(matches!(
            edit_note(
                app.world_mut(),
                NoteId(99),
                "x",
                None,
                ChangeSource::DirectApi
            ),
            Err(CoreError::Note(NoteError::UnknownNote(NoteId(99))))
        ));
        assert_eq!(app.world().resource::<PatchVersion>().as_str(), "1.0");
        assert!(matches!(
            add_note(app.world_mut(), "x", Some(" \t"), ChangeSource::DirectApi),
            Err(CoreError::Note(NoteError::InvalidAuthor))
        ));
        assert_eq!(app.world().resource::<PatchVersion>().as_str(), "1.0");
        assert_eq!(
            app.world()
                .resource::<crate::RackMeta>()
                .notes
                .wire_fields()
                .0,
            ["legacy"]
        );
    }

    #[test]
    fn exhausted_id_batch_is_atomic_but_existing_deletion_remains_possible() {
        let mut app = App::new();
        app.add_plugins(crate::CorePlugin);
        app.world_mut().insert_resource(PatchHandle {
            modules: HashMap::new(),
        });
        app.world_mut().resource_mut::<PatchVersion>().set("1.1");
        app.world_mut().resource_mut::<crate::RackMeta>().notes =
            NoteStore(NoteRepresentation::Journal(NoteJournal {
                next_id: u64::MAX,
                notes: vec![NoteRecord {
                    id: NoteId(1),
                    revisions: vec![NoteRevision {
                        revision: 1,
                        author: None,
                        text: Some("old".into()),
                    }],
                }],
            }));
        let before = notes(app.world()).unwrap();
        assert!(matches!(
            replace_notes(app.world_mut(), &["new".into()], ChangeSource::DirectApi),
            Err(CoreError::Note(NoteError::IdExhausted))
        ));
        assert_eq!(notes(app.world()).unwrap(), before);
        assert!(matches!(
            add_note(app.world_mut(), "new", None, ChangeSource::DirectApi),
            Err(CoreError::Note(NoteError::IdExhausted))
        ));
        delete_note(app.world_mut(), NoteId(1), None, ChangeSource::DirectApi).unwrap();
        assert_eq!(notes(app.world()).unwrap()[0].revisions[1].text, None);
    }
}
