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
    use crate::{LabelKind, LabelTarget, LabelValue, MidiOutModule};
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
            Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/patches/turing-machine-lfo.ron");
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
        fresh.load_patch(&path).unwrap();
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
        let _ = std::fs::remove_file(path);
    }
}
