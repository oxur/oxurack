//! Curated facade access to persistent rack notes.

use crate::Oxurack;
use oxurack_core::{ChangeSource, CoreError, NoteId, NoteRecord, NoteRevision};

impl Oxurack {
    /// Lists every rack note, including deleted notes, in creation order.
    ///
    /// Legacy note lists receive deterministic virtual IDs without migration.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NoPatchLoaded`] if no patch is active.
    pub fn notes(&self) -> Result<Vec<NoteRecord>, CoreError> {
        oxurack_core::notes(self.app.world())
    }

    /// Returns every retained revision for a note.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NoPatchLoaded`] or [`CoreError::Note`] for an unknown ID.
    pub fn note_history(&self, id: NoteId) -> Result<Vec<NoteRevision>, CoreError> {
        oxurack_core::note_history(self.app.world(), id)
    }

    /// Adds one note and returns its stable patch-local ID.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NoPatchLoaded`] or [`CoreError::Note`] for an invalid author,
    /// unsupported migration, or exhausted ID counter.
    pub fn add_note(&mut self, text: &str, author: Option<&str>) -> Result<NoteId, CoreError> {
        let id =
            oxurack_core::add_note(self.app.world_mut(), text, author, ChangeSource::DirectApi)?;
        self.flush_staging();
        Ok(id)
    }

    /// Appends a new text revision to an active note.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NoPatchLoaded`] or [`CoreError::Note`] for invalid author,
    /// migration, ID, deletion, or revision counter.
    pub fn edit_note(
        &mut self,
        id: NoteId,
        text: &str,
        author: Option<&str>,
    ) -> Result<(), CoreError> {
        oxurack_core::edit_note(
            self.app.world_mut(),
            id,
            text,
            author,
            ChangeSource::DirectApi,
        )?;
        self.flush_staging();
        Ok(())
    }

    /// Deletes an active note by appending a tombstone.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NoPatchLoaded`] or [`CoreError::Note`] for invalid author,
    /// migration, ID, deletion, or revision counter.
    pub fn delete_note(&mut self, id: NoteId, author: Option<&str>) -> Result<(), CoreError> {
        oxurack_core::delete_note(self.app.world_mut(), id, author, ChangeSource::DirectApi)?;
        self.flush_staging();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        CommandResult, LabelKind, LabelTarget, LabelValue, MidiOutModule, ObservationChange,
        ObservationStart,
    };
    use bevy_ecs::message::{MessageCursor, Messages};
    use oxurack_mod_clock::ClockModule;
    use oxurack_mod_lfo::LfoModule;
    use oxurack_mod_turingmachine::TuringMachineModule;
    use std::path::Path;

    fn make_rack() -> Oxurack {
        let mut rack = Oxurack::new();
        rack.try_install::<ClockModule>().unwrap();
        rack.try_install::<LfoModule>().unwrap();
        rack.try_install::<TuringMachineModule>().unwrap();
        rack.try_install::<MidiOutModule>().unwrap();
        let fixture =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/patches/turing-machine-lfo.ron");
        rack.load_patch(&fixture).unwrap();
        rack
    }

    #[test]
    fn facade_reads_legacy_without_migration_then_saves_and_reloads_full_history() {
        let mut rack = make_rack();
        rack.set_label(
            &LabelTarget::Rack,
            LabelKind::Notes,
            LabelValue::Notes(vec!["same".into(), "same".into(), String::new()]),
        )
        .unwrap();
        let before = rack.snapshot_patch().unwrap();
        assert_eq!(before.version, "1.0");
        assert_eq!(before.rack.as_ref().unwrap().notes, ["same", "same", ""]);
        assert!(before.rack.as_ref().unwrap().note_journal.is_none());
        assert_eq!(
            rack.notes()
                .unwrap()
                .iter()
                .map(|note| note.id.get())
                .collect::<Vec<_>>(),
            [1, 2, 3]
        );
        assert!(matches!(
            rack.edit_note(NoteId(99), "x", None),
            Err(CoreError::Note(oxurack_core::NoteError::UnknownNote(
                NoteId(99)
            )))
        ));
        assert_eq!(rack.snapshot_patch().unwrap(), before);

        rack.edit_note(NoteId(2), "B", Some("Duncan")).unwrap();
        assert_eq!(rack.add_note("C", None).unwrap(), NoteId(4));
        rack.delete_note(NoteId(1), Some("Marjorie")).unwrap();
        assert_eq!(rack.note_history(NoteId(1)).unwrap()[1].text, None);
        assert_eq!(rack.snapshot_patch().unwrap().version, "1.1");

        let path = std::env::temp_dir().join(format!(
            "oxurack-note-history-{}-{}.ron",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        rack.save_patch(&path).unwrap();
        let mut fresh = make_rack();
        let mut loaded_observations = fresh.observe(ObservationStart::Now).unwrap();
        let mut loaded_first = fresh
            .app
            .world()
            .resource::<Messages<oxurack_core::NoteLoaded>>()
            .get_cursor_current();
        let mut loaded_second = loaded_first.clone();
        fresh.load_patch(&path).unwrap();
        let loaded_messages = fresh
            .app
            .world()
            .resource::<Messages<oxurack_core::NoteLoaded>>();
        let loaded_a: Vec<_> = loaded_first.read(loaded_messages).cloned().collect();
        let loaded_b: Vec<_> = loaded_second.read(loaded_messages).cloned().collect();
        assert_eq!(loaded_a, loaded_b);
        assert_eq!(
            loaded_a,
            rack.notes()
                .unwrap()
                .into_iter()
                .map(|note| {
                    oxurack_core::NoteLoaded {
                        note,
                        source: oxurack_core::PatchSource::File(path.clone()),
                    }
                })
                .collect::<Vec<_>>()
        );
        let load_page = fresh
            .read_observations(
                &mut loaded_observations,
                std::num::NonZeroUsize::new(1024).unwrap(),
            )
            .unwrap();
        let note_positions: Vec<_> = load_page
            .records
            .iter()
            .enumerate()
            .filter_map(|(index, record)| match &record.change {
                crate::ObservationChange::Core(oxurack_core::OwnedChange::NoteLoaded {
                    note,
                    source: oxurack_core::PatchSource::File(source),
                }) if source == &path => Some((index, note.id, note.revisions.len())),
                _ => None,
            })
            .collect();
        assert_eq!(
            note_positions
                .iter()
                .map(|(_, id, revisions)| (*id, *revisions))
                .collect::<Vec<_>>(),
            [
                (NoteId(1), 2),
                (NoteId(2), 2),
                (NoteId(3), 1),
                (NoteId(4), 1)
            ]
        );
        assert!(note_positions.windows(2).all(|pair| pair[0].0 < pair[1].0));
        let notes_label_position = load_page
            .records
            .iter()
            .position(|record| {
                matches!(
                    &record.change,
                    crate::ObservationChange::Core(oxurack_core::OwnedChange::LabelChanged {
                        target: oxurack_core::LogicalTarget::Rack,
                        kind: LabelKind::Notes,
                        source: oxurack_core::ChangeSource::PatchLoad,
                        ..
                    })
                )
            })
            .unwrap();
        assert!(notes_label_position > note_positions.last().unwrap().0);
        let patch_position = load_page
            .records
            .iter()
            .rposition(|record| {
                matches!(
                    record.change,
                    crate::ObservationChange::Core(oxurack_core::OwnedChange::PatchLoaded { .. })
                )
            })
            .unwrap();
        assert!(patch_position > notes_label_position);
        let actual_label_count = load_page
            .records
            .iter()
            .filter(|record| {
                matches!(
                    &record.change,
                    crate::ObservationChange::Core(oxurack_core::OwnedChange::LabelChanged {
                        source: oxurack_core::ChangeSource::PatchLoad,
                        ..
                    })
                )
            })
            .count();
        assert!(matches!(
            &load_page.records[patch_position].change,
            crate::ObservationChange::Core(oxurack_core::OwnedChange::PatchLoaded {
                label_count,
                ..
            }) if *label_count == actual_label_count
        ));
        let loaded_patch_messages = fresh
            .app
            .world()
            .resource::<Messages<oxurack_core::PatchLoaded>>();
        let mut patch_loaded = MessageCursor::default();
        let loaded_patch_events: Vec<_> =
            patch_loaded.read(loaded_patch_messages).cloned().collect();
        assert_eq!(loaded_patch_events.len(), 1);
        assert_eq!(loaded_patch_events[0].label_count, actual_label_count);
        let saved = fresh.snapshot_patch().unwrap();
        assert_eq!(saved.version, "1.1");
        assert_eq!(saved.rack.as_ref().unwrap().notes, Vec::<String>::new());
        assert_eq!(fresh.notes().unwrap(), rack.notes().unwrap());
        assert_eq!(fresh.add_note("D", None).unwrap(), NoteId(5));

        fresh
            .set_label(
                &LabelTarget::Rack,
                LabelKind::Notes,
                LabelValue::Notes(vec!["B".into(), String::new()]),
            )
            .unwrap();
        let replaced = fresh.notes().unwrap();
        assert_eq!(replaced.len(), 7);
        assert!(replaced[0].revisions.last().unwrap().text.is_none());
        assert!(replaced[1].revisions.last().unwrap().text.is_none());
        assert!(replaced[3].revisions.last().unwrap().text.is_none());
        assert_eq!(replaced[5].id, NoteId(6));
        assert_eq!(replaced[6].id, NoteId(7));
        assert_eq!(replaced[6].revisions[0].text.as_deref(), Some(""));

        let mut tombstone_patch = saved.clone();
        let tombstone_journal = oxurack_core::NoteJournal {
            next_id: 5,
            notes: vec![rack.notes().unwrap()[0].clone()],
        };
        assert!(
            tombstone_journal.notes[0]
                .revisions
                .last()
                .unwrap()
                .text
                .is_none()
        );
        let metadata = tombstone_patch.rack.as_mut().unwrap();
        metadata.notes.clear();
        metadata.note_journal = Some(tombstone_journal.clone());
        let tombstone_path = std::env::temp_dir().join(format!(
            "oxurack-note-tombstone-load-{}-{}.ron",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::write(
            &tombstone_path,
            oxurack_core::serialize_patch(&tombstone_patch).unwrap(),
        )
        .unwrap();
        let mut tombstone_rack = make_rack();
        let mut tombstone_observations = tombstone_rack.observe(ObservationStart::Now).unwrap();
        let mut tombstone_loaded = tombstone_rack
            .app
            .world()
            .resource::<Messages<oxurack_core::NoteLoaded>>()
            .get_cursor_current();
        tombstone_rack.load_patch(&tombstone_path).unwrap();
        let tombstones: Vec<_> = tombstone_loaded
            .read(
                tombstone_rack
                    .app
                    .world()
                    .resource::<Messages<oxurack_core::NoteLoaded>>(),
            )
            .cloned()
            .collect();
        assert_eq!(tombstones.len(), 1);
        assert_eq!(tombstones[0].note, tombstone_journal.notes[0]);
        assert_eq!(
            tombstones[0].source,
            oxurack_core::PatchSource::File(tombstone_path.clone())
        );
        let tombstone_page = tombstone_rack
            .read_observations(
                &mut tombstone_observations,
                std::num::NonZeroUsize::new(1024).unwrap(),
            )
            .unwrap();
        let tombstone_record = tombstone_page
            .records
            .iter()
            .find(|record| {
                matches!(
                    &record.change,
                    crate::ObservationChange::Core(oxurack_core::OwnedChange::NoteLoaded { .. })
                )
            })
            .unwrap();
        assert!(matches!(
            &tombstone_record.change,
            crate::ObservationChange::Core(oxurack_core::OwnedChange::NoteLoaded {
                note,
                source: oxurack_core::PatchSource::File(source),
            }) if note == &tombstone_journal.notes[0] && source == &tombstone_path
        ));
        assert!(!tombstone_page.records.iter().any(|record| matches!(
            &record.change,
            crate::ObservationChange::Core(oxurack_core::OwnedChange::LabelChanged {
                target: oxurack_core::LogicalTarget::Rack,
                kind: LabelKind::Notes,
                source: oxurack_core::ChangeSource::PatchLoad,
                ..
            })
        )));
        let tombstone_labels = tombstone_page
            .records
            .iter()
            .filter(|record| {
                matches!(
                    &record.change,
                    crate::ObservationChange::Core(oxurack_core::OwnedChange::LabelChanged {
                        source: oxurack_core::ChangeSource::PatchLoad,
                        ..
                    })
                )
            })
            .count();
        let tombstone_patch_loaded = tombstone_page
            .records
            .iter()
            .find(|record| {
                matches!(
                    &record.change,
                    crate::ObservationChange::Core(oxurack_core::OwnedChange::PatchLoaded { .. })
                )
            })
            .unwrap();
        assert!(matches!(
            &tombstone_patch_loaded.change,
            crate::ObservationChange::Core(oxurack_core::OwnedChange::PatchLoaded {
                label_count,
                ..
            }) if *label_count == tombstone_labels
        ));
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(tombstone_path);
    }

    #[test]
    fn direct_queued_and_replacement_routes_publish_owned_typed_and_paged_receipts() {
        let mut rack = make_rack();
        rack.set_label(
            &LabelTarget::Rack,
            LabelKind::Notes,
            LabelValue::Notes(vec!["alpha".into(), "beta".into()]),
        )
        .unwrap();

        let mut created_first = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::NoteCreated>>()
            .get_cursor_current();
        let mut created_second = created_first.clone();
        let mut edited_first = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::NoteEdited>>()
            .get_cursor_current();
        let mut edited_second = edited_first.clone();
        let mut deleted_first = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::NoteDeleted>>()
            .get_cursor_current();
        let mut deleted_second = deleted_first.clone();
        let mut labels_first = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::LabelChanged>>()
            .get_cursor_current();
        let mut labels_second = labels_first.clone();
        let mut first = rack.observe(ObservationStart::Now).unwrap();
        let mut second = rack.observe(ObservationStart::Now).unwrap();

        rack.edit_note(NoteId(1), "alpha", Some("Duncan")).unwrap();
        assert_eq!(rack.add_note("", None).unwrap(), NoteId(3));
        rack.delete_note(NoteId(2), Some("Marjorie")).unwrap();

        let created_messages = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::NoteCreated>>();
        let created_a: Vec<_> = created_first.read(created_messages).cloned().collect();
        let created_b: Vec<_> = created_second.read(created_messages).cloned().collect();
        assert_eq!(created_a, created_b);
        assert_eq!(created_a.len(), 1);
        assert_eq!(created_a[0].id, NoteId(3));
        assert_eq!(created_a[0].source, oxurack_core::ChangeSource::DirectApi);
        assert_eq!(created_a[0].revision.text.as_deref(), Some(""));
        let edited_messages = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::NoteEdited>>();
        let edited_a: Vec<_> = edited_first.read(edited_messages).cloned().collect();
        let edited_b: Vec<_> = edited_second.read(edited_messages).cloned().collect();
        assert_eq!(edited_a, edited_b);
        assert_eq!(edited_a.len(), 1);
        assert_eq!(edited_a[0].id, NoteId(1));
        assert_eq!(edited_a[0].previous.text.as_deref(), Some("alpha"));
        assert_eq!(edited_a[0].new.text.as_deref(), Some("alpha"));
        assert_eq!(edited_a[0].new.author.as_deref(), Some("Duncan"));
        assert_eq!(edited_a[0].source, oxurack_core::ChangeSource::DirectApi);
        let deleted_messages = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::NoteDeleted>>();
        let deleted_a: Vec<_> = deleted_first.read(deleted_messages).cloned().collect();
        let deleted_b: Vec<_> = deleted_second.read(deleted_messages).cloned().collect();
        assert_eq!(deleted_a, deleted_b);
        assert_eq!(deleted_a.len(), 1);
        assert_eq!(deleted_a[0].id, NoteId(2));
        assert_eq!(deleted_a[0].new.text, None);
        assert_eq!(deleted_a[0].new.author.as_deref(), Some("Marjorie"));
        let label_messages = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::LabelChanged>>();
        let labels_a: Vec<_> = labels_first
            .read(label_messages)
            .filter(|event| event.kind == LabelKind::Notes)
            .map(|event| {
                (
                    event.entity,
                    event.instance_name.clone(),
                    event.kind.clone(),
                    event.previous.clone(),
                    event.new.clone(),
                    event.source.clone(),
                )
            })
            .collect();
        let labels_b: Vec<_> = labels_second
            .read(label_messages)
            .filter(|event| event.kind == LabelKind::Notes)
            .map(|event| {
                (
                    event.entity,
                    event.instance_name.clone(),
                    event.kind.clone(),
                    event.previous.clone(),
                    event.new.clone(),
                    event.source.clone(),
                )
            })
            .collect();
        assert_eq!(labels_a, labels_b);
        assert_eq!(labels_a.len(), 3);
        assert!(
            labels_a
                .iter()
                .all(|event| event.5 == oxurack_core::ChangeSource::DirectApi)
        );

        let one = rack
            .read_observations(&mut first, std::num::NonZeroUsize::new(1).unwrap())
            .unwrap();
        assert_eq!(one.records.len(), 1);
        assert!(!one.records[0].last_in_batch);
        let remainder = rack
            .read_observations(&mut first, std::num::NonZeroUsize::new(8).unwrap())
            .unwrap();
        let complete = rack
            .read_observations(&mut second, std::num::NonZeroUsize::new(8).unwrap())
            .unwrap();
        let split: Vec<_> = one.records.into_iter().chain(remainder.records).collect();
        assert_eq!(split, complete.records);
        assert_eq!(split.len(), 6);
        for (index, record) in split.iter().enumerate() {
            assert_eq!(record.sample, 0);
            assert_eq!(record.lifetime, split[0].lifetime);
            assert_eq!(record.last_in_batch, index % 2 == 1);
        }
        assert!(matches!(
            &split[0].change,
            ObservationChange::Core(oxurack_core::OwnedChange::NoteEdited {
                source: oxurack_core::ChangeSource::DirectApi,
                ..
            })
        ));
        assert!(matches!(
            &split[1].change,
            ObservationChange::Core(oxurack_core::OwnedChange::LabelChanged {
                kind: LabelKind::Notes,
                source: oxurack_core::ChangeSource::DirectApi,
                ..
            })
        ));
        assert!(matches!(
            &split[2].change,
            ObservationChange::Core(oxurack_core::OwnedChange::NoteCreated {
                id: NoteId(3),
                source: oxurack_core::ChangeSource::DirectApi,
                ..
            })
        ));

        let mut command_page = rack.observe(ObservationStart::Now).unwrap();
        let mut command_created_a = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::NoteCreated>>()
            .get_cursor_current();
        let mut command_created_b = command_created_a.clone();
        rack.enqueue_command(oxurack_core::CoreCommand::EditNote {
            id: NoteId(99),
            text: "must fail".into(),
            author: None,
        })
        .unwrap();
        rack.enqueue_command(oxurack_core::CoreCommand::AddNote {
            text: "command note".into(),
            author: Some("Duncan".into()),
        })
        .unwrap();
        let outcomes = rack.process_commands();
        assert_eq!(outcomes.len(), 2);
        assert!(matches!(
            &outcomes[0].result,
            CommandResult::Completed(Err(oxurack_core::CoreError::Note(
                oxurack_core::NoteError::UnknownNote(NoteId(99))
            )))
        ));
        assert!(matches!(
            &outcomes[1].result,
            CommandResult::Completed(Ok(()))
        ));
        assert_eq!(rack.notes().unwrap().last().unwrap().id, NoteId(4));
        let command_events = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::NoteCreated>>();
        let command_a: Vec<_> = command_created_a.read(command_events).cloned().collect();
        let command_b: Vec<_> = command_created_b.read(command_events).cloned().collect();
        assert_eq!(command_a, command_b);
        assert_eq!(command_a.len(), 1);
        assert_eq!(command_a[0].id, NoteId(4));
        assert_eq!(command_a[0].source, oxurack_core::ChangeSource::Command);
        let queued = rack
            .read_observations(&mut command_page, std::num::NonZeroUsize::new(8).unwrap())
            .unwrap();
        assert_eq!(queued.records.len(), 2);
        assert!(matches!(
            &queued.records[0].change,
            ObservationChange::Core(oxurack_core::OwnedChange::NoteCreated {
                id: NoteId(4),
                source: oxurack_core::ChangeSource::Command,
                ..
            })
        ));
        assert!(matches!(
            &queued.records[1].change,
            ObservationChange::Core(oxurack_core::OwnedChange::LabelChanged {
                kind: LabelKind::Notes,
                source: oxurack_core::ChangeSource::Command,
                ..
            })
        ));

        let mut replacement_cursor = rack.observe(ObservationStart::Now).unwrap();
        let mut replace_deleted = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::NoteDeleted>>()
            .get_cursor_current();
        let mut replace_deleted_copy = replace_deleted.clone();
        let mut replace_created = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::NoteCreated>>()
            .get_cursor_current();
        let mut replace_created_copy = replace_created.clone();
        let mut replace_labels = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::LabelChanged>>()
            .get_cursor_current();
        let mut replace_labels_copy = replace_labels.clone();
        rack.set_label(
            &LabelTarget::Rack,
            LabelKind::Notes,
            LabelValue::Notes(vec!["B".into(), String::new()]),
        )
        .unwrap();
        let replacement = rack
            .read_observations(
                &mut replacement_cursor,
                std::num::NonZeroUsize::new(16).unwrap(),
            )
            .unwrap();
        assert_eq!(replacement.records.len(), 6);
        assert!(matches!(
            &replacement.records[0].change,
            ObservationChange::Core(oxurack_core::OwnedChange::NoteDeleted { id: NoteId(1), .. })
        ));
        assert!(matches!(
            &replacement.records[1].change,
            ObservationChange::Core(oxurack_core::OwnedChange::NoteDeleted { id: NoteId(3), .. })
        ));
        assert!(matches!(
            &replacement.records[2].change,
            ObservationChange::Core(oxurack_core::OwnedChange::NoteDeleted { id: NoteId(4), .. })
        ));
        assert!(matches!(
            &replacement.records[3].change,
            ObservationChange::Core(oxurack_core::OwnedChange::NoteCreated { id: NoteId(5), .. })
        ));
        assert!(matches!(
            &replacement.records[4].change,
            ObservationChange::Core(oxurack_core::OwnedChange::NoteCreated { id: NoteId(6), .. })
        ));
        assert!(matches!(
            &replacement.records[5].change,
            ObservationChange::Core(oxurack_core::OwnedChange::LabelChanged {
                kind: LabelKind::Notes,
                ..
            })
        ));
        assert!(replacement.records[5].last_in_batch);
        let deleted_messages = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::NoteDeleted>>();
        let replacement_deleted_a: Vec<_> =
            replace_deleted.read(deleted_messages).cloned().collect();
        let replacement_deleted_b: Vec<_> = replace_deleted_copy
            .read(deleted_messages)
            .cloned()
            .collect();
        assert_eq!(replacement_deleted_a, replacement_deleted_b);
        assert_eq!(replacement_deleted_a.len(), 3);
        let created_messages = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::NoteCreated>>();
        let replacement_created_a: Vec<_> =
            replace_created.read(created_messages).cloned().collect();
        let replacement_created_b: Vec<_> = replace_created_copy
            .read(created_messages)
            .cloned()
            .collect();
        assert_eq!(replacement_created_a, replacement_created_b);
        assert_eq!(replacement_created_a.len(), 2);
        assert_eq!(replacement_created_a[0].id, NoteId(5));
        assert_eq!(replacement_created_a[1].id, NoteId(6));
        let replacement_labels = rack
            .app
            .world()
            .resource::<Messages<oxurack_core::LabelChanged>>();
        let replacement_labels_a: Vec<_> = replace_labels
            .read(replacement_labels)
            .filter(|event| event.kind == LabelKind::Notes)
            .map(|event| {
                (
                    event.entity,
                    event.instance_name.clone(),
                    event.kind.clone(),
                    event.previous.clone(),
                    event.new.clone(),
                    event.source.clone(),
                )
            })
            .collect();
        let replacement_labels_b: Vec<_> = replace_labels_copy
            .read(replacement_labels)
            .filter(|event| event.kind == LabelKind::Notes)
            .map(|event| {
                (
                    event.entity,
                    event.instance_name.clone(),
                    event.kind.clone(),
                    event.previous.clone(),
                    event.new.clone(),
                    event.source.clone(),
                )
            })
            .collect();
        assert_eq!(replacement_labels_a, replacement_labels_b);
        assert_eq!(replacement_labels_a.len(), 1);
        let replaced = rack.notes().unwrap();
        assert_eq!(replaced.len(), 6);
        assert_eq!(replaced[0].revisions.len(), 3);
        assert_eq!(replaced[1].revisions[1].text, None);
        assert_eq!(replaced[2].id, NoteId(3));
        assert_eq!(replaced[4].id, NoteId(5));
        assert_eq!(replaced[5].id, NoteId(6));
        assert_eq!(replaced[5].revisions[0].text.as_deref(), Some(""));
        assert_eq!(rack.snapshot_patch().unwrap().version, "1.1");
    }

    #[test]
    fn candidate_admission_and_lifecycle_keep_note_history_atomic() {
        let mut rack = make_rack();
        assert_eq!(rack.add_note("first", None).unwrap(), NoteId(1));
        rack.edit_note(NoteId(1), "first revised", Some("Duncan"))
            .unwrap();
        assert_eq!(rack.add_note("live", None).unwrap(), NoteId(2));
        rack.delete_note(NoteId(1), Some("Marjorie")).unwrap();
        let saved_history = rack.notes().unwrap();

        let saved_path = std::env::temp_dir().join(format!(
            "oxurack-note-lifecycle-{}-{}.ron",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        rack.save_patch(&saved_path).unwrap();

        rack.set_parameter("clock_main", "bpm", crate::ParameterValue::Float(1000.0))
            .unwrap();
        rack.set_parameter("clock_main", "ppqn", crate::ParameterValue::Int(30))
            .unwrap();
        rack.configure_scope(
            &[crate::ScopeSelector::new("lfo_main", "bipolar_out")],
            4096,
        )
        .unwrap();
        let mut control = make_rack();
        control
            .set_parameter("clock_main", "bpm", crate::ParameterValue::Float(1000.0))
            .unwrap();
        control
            .set_parameter("clock_main", "ppqn", crate::ParameterValue::Int(30))
            .unwrap();
        control
            .configure_scope(
                &[crate::ScopeSelector::new("lfo_main", "bipolar_out")],
                4096,
            )
            .unwrap();
        control
            .set_driver_mode(crate::SimulationDriver::Manual)
            .start();
        let lfo_knob = rack
            .module::<LfoModule>("lfo_main")
            .unwrap()
            .knob("frequency_hz");
        let knob_before = rack.knob(&lfo_knob).unwrap();
        rack.set_driver_mode(crate::SimulationDriver::Manual)
            .start();
        let mut midi_seen = false;
        for _ in 0..64 {
            rack.advance_samples(1).unwrap();
            if rack
                .app
                .world()
                .resource::<crate::MidiOutputBuffer>()
                .pending_count()
                > 0
            {
                midi_seen = true;
                break;
            }
        }
        assert!(midi_seen, "fixture did not produce bounded MIDI activity");
        let subject_sample = rack.sample_time();
        let mut control_midi_seen = false;
        for _ in 0..64 {
            control.advance_samples(1).unwrap();
            if control
                .app
                .world()
                .resource::<crate::MidiOutputBuffer>()
                .pending_count()
                > 0
            {
                control_midi_seen = true;
                break;
            }
        }
        assert!(
            control_midi_seen,
            "control fixture did not produce MIDI activity"
        );
        assert_eq!(control.sample_time(), subject_sample);
        control.stop();
        let control_pending: Vec<_> = control.drain_midi().collect();
        assert!(!control_pending.is_empty());

        let before_running_edit = rack.notes().unwrap();
        assert!(rack.edit_note(NoteId(99), "unknown", None).is_err());
        assert_eq!(rack.notes().unwrap(), before_running_edit);
        rack.edit_note(NoteId(2), "running edit", Some("Duncan"))
            .unwrap();
        let expected_history = rack.notes().unwrap();
        let pending_while_running = rack
            .app
            .world()
            .resource::<crate::MidiOutputBuffer>()
            .pending_count();
        assert_eq!(pending_while_running, control_pending.len());
        let fault_while_running = rack
            .app
            .world()
            .resource::<crate::MidiOutputBuffer>()
            .fault()
            .map(|fault| format!("{fault:?}"));
        assert!(pending_while_running > 0);
        let mut candidate = rack.snapshot_patch().unwrap();
        let rack_meta = candidate.rack.as_mut().unwrap();
        rack_meta.notes = vec!["invalid mixed legacy payload".into()];
        let candidate_path = std::env::temp_dir().join(format!(
            "oxurack-note-invalid-candidate-{}-{}.ron",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::write(
            &candidate_path,
            oxurack_core::serialize_patch(&candidate).unwrap(),
        )
        .unwrap();

        let mut observation_cursor = rack.observe(ObservationStart::Now).unwrap();
        let before_running_failure = rack.snapshot_patch().unwrap();
        let before_running_info = rack.patch_info().unwrap();
        let before_running_cables = rack.cables().unwrap();
        let before_running_scope = rack.scope().unwrap().records().copied().collect::<Vec<_>>();
        assert!(matches!(
            rack.load_patch(&candidate_path),
            Err(CoreError::LifecycleRequiresStopped)
        ));
        assert_eq!(rack.snapshot_patch().unwrap(), before_running_failure);
        assert_eq!(rack.patch_info().unwrap(), before_running_info);
        assert_eq!(rack.notes().unwrap(), expected_history);
        assert_eq!(rack.cables().unwrap(), before_running_cables);
        assert_eq!(
            rack.scope().unwrap().records().copied().collect::<Vec<_>>(),
            before_running_scope
        );
        assert_eq!(rack.knob(&lfo_knob).unwrap(), knob_before);
        assert_eq!(
            rack.app
                .world()
                .resource::<crate::MidiOutputBuffer>()
                .pending_count(),
            pending_while_running
        );
        assert_eq!(
            rack.app
                .world()
                .resource::<crate::MidiOutputBuffer>()
                .fault()
                .map(|fault| format!("{fault:?}")),
            fault_while_running
        );

        rack.stop();
        let pending_stopped = rack
            .app
            .world()
            .resource::<crate::MidiOutputBuffer>()
            .pending_count();
        assert!(pending_stopped > 0);
        assert_eq!(pending_stopped, control_pending.len());
        let before_stopped_failure = rack.snapshot_patch().unwrap();
        let before_stopped_info = rack.patch_info().unwrap();
        let before_stopped_scope = rack.scope().unwrap().records().copied().collect::<Vec<_>>();
        assert!(matches!(
            rack.load_patch(&candidate_path),
            Err(CoreError::PendingMidi { count }) if count == pending_stopped
        ));
        assert_eq!(rack.snapshot_patch().unwrap(), before_stopped_failure);
        assert_eq!(rack.patch_info().unwrap(), before_stopped_info);
        assert_eq!(rack.notes().unwrap(), expected_history);
        assert_eq!(
            rack.scope().unwrap().records().copied().collect::<Vec<_>>(),
            before_stopped_scope
        );
        assert_eq!(rack.knob(&lfo_knob).unwrap(), knob_before);
        assert_eq!(
            rack.app
                .world()
                .resource::<crate::MidiOutputBuffer>()
                .pending_count(),
            pending_stopped
        );
        let drained: Vec<_> = rack.drain_midi().collect();
        assert_eq!(drained, control_pending);
        assert_eq!(
            rack.app
                .world()
                .resource::<crate::MidiOutputBuffer>()
                .pending_count(),
            0
        );
        let before_invalid = rack.snapshot_patch().unwrap();
        let before_invalid_info = rack.patch_info().unwrap();
        let before_invalid_cables = rack.cables().unwrap();
        let before_invalid_scope = rack.scope().unwrap().records().copied().collect::<Vec<_>>();
        assert!(matches!(
            rack.load_patch(&candidate_path),
            Err(CoreError::Patch(oxurack_core::PatchError::Notes(
                oxurack_core::NoteError::MixedRepresentations
            )))
        ));
        assert_eq!(rack.snapshot_patch().unwrap(), before_invalid);
        assert_eq!(rack.patch_info().unwrap(), before_invalid_info);
        assert_eq!(rack.notes().unwrap(), expected_history);
        assert_eq!(rack.cables().unwrap(), before_invalid_cables);
        assert_eq!(
            rack.scope().unwrap().records().copied().collect::<Vec<_>>(),
            before_invalid_scope
        );
        assert_eq!(rack.knob(&lfo_knob).unwrap(), knob_before);
        let failed_load_observations = rack
            .read_observations(
                &mut observation_cursor,
                std::num::NonZeroUsize::new(64).unwrap(),
            )
            .unwrap();
        assert!(
            failed_load_observations
                .records
                .iter()
                .all(|record| matches!(
                    record.change,
                    crate::ObservationChange::RunningChanged {
                        previous: true,
                        running: false,
                    }
                ))
        );
        assert_eq!(failed_load_observations.records.len(), 1);

        rack.reset().unwrap();
        assert_eq!(rack.notes().unwrap(), expected_history);
        let _ = rack.drain_midi().count();
        let old_lifetime = rack.patch_info().unwrap().unwrap().lifetime;
        let mut restart_cursor = rack.observe(ObservationStart::Now).unwrap();
        rack.restart().unwrap();
        assert_eq!(rack.notes().unwrap(), expected_history);
        assert_eq!(rack.snapshot_patch().unwrap().version, "1.1");
        assert_eq!(rack.sample_time().completed_samples(), 0);
        let restarted_info = rack.patch_info().unwrap().unwrap();
        assert_ne!(restarted_info.lifetime, old_lifetime);
        let restarted = rack
            .read_observations(
                &mut restart_cursor,
                std::num::NonZeroUsize::new(1024).unwrap(),
            )
            .unwrap();
        let unloaded_position = restarted
            .records
            .iter()
            .position(|record| {
                matches!(
                    &record.change,
                    crate::ObservationChange::PatchUnloaded {
                        old,
                        reason: crate::UnloadReason::Restart,
                        ..
                    } if old.version == "1.1"
                )
            })
            .unwrap();
        let restarted_note_positions: Vec<_> = restarted
            .records
            .iter()
            .enumerate()
            .filter_map(|(index, record)| match &record.change {
                crate::ObservationChange::Core(oxurack_core::OwnedChange::NoteLoaded {
                    note,
                    source: oxurack_core::PatchSource::InMemory,
                }) => Some((index, note.id)),
                _ => None,
            })
            .collect();
        assert_eq!(
            restarted_note_positions
                .iter()
                .map(|(_, id)| *id)
                .collect::<Vec<_>>(),
            [NoteId(1), NoteId(2)]
        );
        assert!(
            restarted_note_positions
                .iter()
                .all(|(index, _)| *index > unloaded_position)
        );
        let restarted_notes_label = restarted
            .records
            .iter()
            .position(|record| {
                matches!(
                    &record.change,
                    crate::ObservationChange::Core(oxurack_core::OwnedChange::LabelChanged {
                        target: oxurack_core::LogicalTarget::Rack,
                        kind: LabelKind::Notes,
                        source: oxurack_core::ChangeSource::PatchLoad,
                        ..
                    })
                )
            })
            .unwrap();
        assert!(restarted_notes_label > restarted_note_positions.last().unwrap().0);
        let restarted_patch_loaded = restarted
            .records
            .iter()
            .rposition(|record| {
                matches!(
                    &record.change,
                    crate::ObservationChange::Core(oxurack_core::OwnedChange::PatchLoaded { .. })
                )
            })
            .unwrap();
        assert!(restarted_patch_loaded > restarted_notes_label);
        assert!(
            restarted
                .records
                .iter()
                .filter(|record| record.lifetime == restarted_info.lifetime)
                .all(|record| record.sample == 0)
        );
        assert_eq!(
            rack.module::<LfoModule>("lfo_main").unwrap().name(),
            "lfo_main"
        );

        rack.reset().unwrap();
        let _ = rack.drain_midi().count();
        rack.remove_module("lfo_main").unwrap();
        assert_eq!(rack.notes().unwrap(), expected_history);
        assert_eq!(rack.snapshot_patch().unwrap().version, "1.1");
        assert!(rack.scope().is_none());

        let mut unload_cursor = rack.observe(ObservationStart::Now).unwrap();
        rack.unload_patch().unwrap();
        assert!(matches!(rack.notes(), Err(CoreError::NoPatchLoaded)));
        assert!(matches!(
            rack.add_note("unloaded", None),
            Err(CoreError::NoPatchLoaded)
        ));
        assert!(matches!(
            rack.edit_note(NoteId(1), "unloaded", None),
            Err(CoreError::NoPatchLoaded)
        ));
        assert!(matches!(
            rack.delete_note(NoteId(1), None),
            Err(CoreError::NoPatchLoaded)
        ));
        let unloaded = rack
            .read_observations(&mut unload_cursor, std::num::NonZeroUsize::new(32).unwrap())
            .unwrap();
        assert!(unloaded.records.iter().any(|record| matches!(
            &record.change,
            crate::ObservationChange::PatchUnloaded {
                old,
                reason: crate::UnloadReason::ExplicitUnload,
                ..
            } if old.version == "1.1"
        )));
        let _ = rack.drain_midi().count();
        rack.load_patch(&saved_path).unwrap();
        assert_eq!(rack.notes().unwrap(), saved_history);
        assert_eq!(
            rack.snapshot_patch()
                .unwrap()
                .rack
                .unwrap()
                .note_journal
                .unwrap()
                .next_id,
            3
        );

        let _ = std::fs::remove_file(saved_path);
        let _ = std::fs::remove_file(candidate_path);
    }
}
