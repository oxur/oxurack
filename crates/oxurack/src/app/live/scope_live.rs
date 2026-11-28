//! Private control state for rack-live's bounded, passive Scope display.

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

pub(super) const MIN_REFRESH: Duration = Duration::from_millis(100);
pub(super) const MAX_FRAME_BYTES: usize = 12_000;
pub(super) const MAX_FRAME_LINES: usize = 80;
pub(super) const MAX_FRAME_LINE_BYTES: usize = 80;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ScopeMode {
    #[default]
    Off,
    Live,
    Frozen,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct ScopeImage {
    pub(super) id: u64,
    pub(super) captured_sample: u64,
    pub(super) captured_epoch: u64,
    pub(super) first_record: u64,
    pub(super) capture_ordinal: u64,
    pub(super) body: String,
}

impl ScopeImage {
    pub(super) fn validate(&self) -> Result<(), &'static str> {
        if self.body.len() > MAX_FRAME_BYTES {
            return Err("scope frame exceeds byte limit");
        }
        if !self.body.is_ascii() {
            return Err("scope frame must be ASCII");
        }
        let mut lines = 0usize;
        for line in self.body.lines() {
            lines += 1;
            if line.len() > MAX_FRAME_LINE_BYTES {
                return Err("scope frame line exceeds width limit");
            }
        }
        if lines > MAX_FRAME_LINES {
            return Err("scope frame exceeds line limit");
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ScopeBoundaryReason {
    #[default]
    Initial,
    Select,
    Reset,
    Play,
    Load,
    Restart,
    Unload,
    Remove,
}

impl ScopeBoundaryReason {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Initial => "initial",
            Self::Select => "select",
            Self::Reset => "reset",
            Self::Play => "play",
            Self::Load => "load",
            Self::Restart => "restart",
            Self::Unload => "unload",
            Self::Remove => "remove",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct ScopeUpdate {
    pub(super) revision: u64,
    pub(super) mode: ScopeMode,
    pub(super) image: Option<ScopeImage>,
    pub(super) current_epoch: u64,
    pub(super) current_first_record: u64,
    pub(super) boundary_reason: ScopeBoundaryReason,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ScopeCommand {
    Live,
    Freeze,
    Resume,
    Off,
    Status,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ScopeCommandError {
    RequiresLiveOrFrozen,
    RevisionExhausted,
    ImageIdExhausted,
    InvalidImage(&'static str),
}

#[derive(Clone, Debug, Default)]
pub(super) struct ScopeController {
    mode: ScopeMode,
    revision: u64,
    next_image_id: u64,
    image: Option<ScopeImage>,
    current_epoch: u64,
    first_record: u64,
    boundary_reason: ScopeBoundaryReason,
    next_refresh: Option<Instant>,
}

impl ScopeController {
    pub(super) fn mode(&self) -> ScopeMode {
        self.mode
    }

    pub(super) fn revision(&self) -> u64 {
        self.revision
    }

    pub(super) fn image(&self) -> Option<&ScopeImage> {
        self.image.as_ref()
    }

    pub(super) fn current_epoch(&self) -> u64 {
        self.current_epoch
    }

    pub(super) fn first_record(&self) -> u64 {
        self.first_record
    }

    pub(super) fn boundary_reason(&self) -> ScopeBoundaryReason {
        self.boundary_reason
    }

    pub(super) fn set_boundary(
        &mut self,
        epoch: u64,
        first_record: u64,
        reason: ScopeBoundaryReason,
    ) -> Result<ScopeUpdate, ScopeCommandError> {
        let revision = self
            .revision
            .checked_add(1)
            .ok_or(ScopeCommandError::RevisionExhausted)?;
        self.current_epoch = epoch;
        self.first_record = first_record;
        self.boundary_reason = reason;
        self.revision = revision;
        Ok(self.update())
    }

    pub(super) fn refresh_needed(&self, now: Instant, capture_ordinal: u64) -> bool {
        self.mode == ScopeMode::Live
            && self.image.as_ref().is_none_or(|image| {
                image.capture_ordinal != capture_ordinal
                    || image.captured_epoch != self.current_epoch
                    || image.first_record != self.first_record
            })
            && self.next_refresh.is_none_or(|deadline| now >= deadline)
    }

    pub(super) fn command(
        &mut self,
        command: ScopeCommand,
        now: Instant,
        current_sample: u64,
        capture_ordinal: u64,
        body: Option<String>,
    ) -> Result<Option<ScopeUpdate>, ScopeCommandError> {
        if command == ScopeCommand::Status {
            return Ok(None);
        }

        let (mode, image, next_refresh, next_image_id) = match command {
            ScopeCommand::Status => unreachable!(),
            ScopeCommand::Live if self.mode == ScopeMode::Live => return Ok(None),
            ScopeCommand::Live => (ScopeMode::Live, None, Some(now), self.next_image_id),
            ScopeCommand::Freeze if self.mode == ScopeMode::Off => {
                return Err(ScopeCommandError::RequiresLiveOrFrozen);
            }
            ScopeCommand::Freeze if self.mode == ScopeMode::Frozen => return Ok(None),
            ScopeCommand::Freeze => {
                let id = self
                    .next_image_id
                    .checked_add(1)
                    .ok_or(ScopeCommandError::ImageIdExhausted)?;
                let image = ScopeImage {
                    id,
                    captured_sample: current_sample,
                    captured_epoch: self.current_epoch,
                    first_record: self.first_record,
                    capture_ordinal,
                    body: body.unwrap_or_else(|| "Scope unavailable; no sample axis".to_owned()),
                };
                image.validate().map_err(ScopeCommandError::InvalidImage)?;
                (ScopeMode::Frozen, Some(image), None, id)
            }
            ScopeCommand::Resume if self.mode == ScopeMode::Off => {
                return Err(ScopeCommandError::RequiresLiveOrFrozen);
            }
            ScopeCommand::Resume if self.mode == ScopeMode::Live => return Ok(None),
            ScopeCommand::Resume => (ScopeMode::Live, None, Some(now), self.next_image_id),
            ScopeCommand::Off if self.mode == ScopeMode::Off => return Ok(None),
            ScopeCommand::Off => (ScopeMode::Off, None, None, self.next_image_id),
        };
        let revision = self
            .revision
            .checked_add(1)
            .ok_or(ScopeCommandError::RevisionExhausted)?;
        self.mode = mode;
        self.image = image;
        self.next_refresh = next_refresh;
        self.next_image_id = next_image_id;
        self.revision = revision;
        Ok(Some(self.update()))
    }

    pub(super) fn refresh_due(
        &mut self,
        now: Instant,
        running: bool,
        capture_changed: bool,
        current_sample: u64,
        capture_ordinal: u64,
        body: String,
    ) -> Result<Option<ScopeUpdate>, ScopeCommandError> {
        if self.mode != ScopeMode::Live || !running || !capture_changed {
            return Ok(None);
        }
        if self.next_refresh.is_some_and(|deadline| now < deadline) {
            return Ok(None);
        }
        let id = self
            .next_image_id
            .checked_add(1)
            .ok_or(ScopeCommandError::ImageIdExhausted)?;
        let image = ScopeImage {
            id,
            captured_sample: current_sample,
            captured_epoch: self.current_epoch,
            first_record: self.first_record,
            capture_ordinal,
            body,
        };
        image.validate().map_err(ScopeCommandError::InvalidImage)?;
        self.revision = self
            .revision
            .checked_add(1)
            .ok_or(ScopeCommandError::RevisionExhausted)?;
        self.next_image_id = id;
        self.image = Some(image);
        self.next_refresh = Some(now + MIN_REFRESH);
        Ok(Some(self.update()))
    }

    fn update(&self) -> ScopeUpdate {
        ScopeUpdate {
            revision: self.revision,
            mode: self.mode,
            image: self.image.clone(),
            current_epoch: self.current_epoch,
            current_first_record: self.first_record,
            boundary_reason: self.boundary_reason,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(sample: u64) -> String {
        format!("axis={sample}..{sample}")
    }

    #[test]
    fn commands_keep_freeze_stable_and_refresh_without_catch_up() {
        let start = Instant::now();
        let mut scope = ScopeController::default();
        assert_eq!(
            scope.command(ScopeCommand::Freeze, start, 0, 0, Some(frame(0))),
            Err(ScopeCommandError::RequiresLiveOrFrozen)
        );
        scope
            .command(ScopeCommand::Live, start, 0, 0, None)
            .unwrap();
        let first = scope
            .refresh_due(start, true, true, 10, 10, frame(10))
            .unwrap()
            .unwrap();
        assert_eq!(first.image.unwrap().captured_sample, 10);
        assert!(
            scope
                .refresh_due(
                    start + Duration::from_millis(99),
                    true,
                    true,
                    20,
                    20,
                    frame(20)
                )
                .unwrap()
                .is_none()
        );
        let second = scope
            .refresh_due(
                start + Duration::from_millis(1_000),
                true,
                true,
                20,
                20,
                frame(20),
            )
            .unwrap()
            .unwrap();
        assert_eq!(second.image.unwrap().captured_sample, 20);
        assert!(
            scope
                .refresh_due(
                    start + Duration::from_millis(1_099),
                    true,
                    true,
                    21,
                    21,
                    frame(21)
                )
                .unwrap()
                .is_none()
        );
        let third = scope
            .refresh_due(
                start + Duration::from_millis(1_100),
                true,
                true,
                21,
                21,
                frame(21),
            )
            .unwrap()
            .unwrap();
        assert_eq!(third.image.unwrap().captured_sample, 21);
        let frozen = scope
            .command(ScopeCommand::Freeze, start, 25, 25, Some(frame(25)))
            .unwrap()
            .unwrap();
        assert_eq!(frozen.image.as_ref().unwrap().captured_sample, 25);
        assert!(
            scope
                .command(ScopeCommand::Freeze, start, 30, 30, Some(frame(30)))
                .unwrap()
                .is_none()
        );
        assert_eq!(scope.image().unwrap().captured_sample, 25);
        assert!(
            scope
                .refresh_due(
                    start + Duration::from_secs(2),
                    true,
                    true,
                    40,
                    40,
                    frame(40)
                )
                .unwrap()
                .is_none()
        );
        assert_eq!(
            scope
                .command(ScopeCommand::Status, start, 40, 40, None)
                .unwrap(),
            None
        );
    }

    #[test]
    fn context_boundary_marks_frozen_image_stale_without_replacing_it() {
        let start = Instant::now();
        let mut scope = ScopeController::default();
        scope
            .command(ScopeCommand::Live, start, 0, 0, None)
            .unwrap();
        scope
            .refresh_due(start, true, true, 10, 10, frame(10))
            .unwrap()
            .unwrap();
        let frozen = scope
            .command(ScopeCommand::Freeze, start, 11, 11, Some(frame(11)))
            .unwrap()
            .unwrap();
        let image = frozen.image.unwrap();
        let boundary = scope
            .set_boundary(1, 12, ScopeBoundaryReason::Reset)
            .unwrap();
        assert_eq!(boundary.mode, ScopeMode::Frozen);
        assert_eq!(boundary.current_epoch, 1);
        assert_eq!(boundary.current_first_record, 12);
        assert_eq!(boundary.boundary_reason, ScopeBoundaryReason::Reset);
        assert_eq!(boundary.image, Some(image.clone()));
        assert_eq!(scope.image(), Some(&image));
        assert_eq!(scope.image().unwrap().captured_epoch, 0);
        assert_eq!(scope.image().unwrap().body, "axis=11..11");
    }

    #[test]
    fn pause_defers_refresh_and_off_clears_display_only() {
        let start = Instant::now();
        let mut scope = ScopeController::default();
        scope
            .command(ScopeCommand::Live, start, 0, 0, None)
            .unwrap();
        assert!(
            scope
                .refresh_due(start, false, true, 100, 100, frame(100))
                .unwrap()
                .is_none()
        );
        let update = scope
            .command(ScopeCommand::Off, start, 100, 100, None)
            .unwrap()
            .unwrap();
        assert_eq!(update.mode, ScopeMode::Off);
        assert!(update.image.is_none());
        assert!(
            scope
                .command(ScopeCommand::Off, start, 100, 100, None)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn image_geometry_is_checked_before_state_changes() {
        let start = Instant::now();
        let mut scope = ScopeController::default();
        scope
            .command(ScopeCommand::Live, start, 0, 0, None)
            .unwrap();
        let revision = scope.revision();
        let error = scope
            .command(
                ScopeCommand::Freeze,
                start,
                1,
                1,
                Some("x".repeat(MAX_FRAME_LINE_BYTES + 1)),
            )
            .unwrap_err();
        assert_eq!(
            error,
            ScopeCommandError::InvalidImage("scope frame line exceeds width limit")
        );
        assert_eq!(scope.mode(), ScopeMode::Live);
        assert_eq!(scope.revision(), revision);
    }
}
