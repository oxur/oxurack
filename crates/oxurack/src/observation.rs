//! Bounded facade-owned observation records and independent pull cursors.

use std::collections::VecDeque;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::Arc;

use oxurack_core::{ChangeSource, LogicalTarget, OwnedChange};

/// Opaque one-based sequence number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObservationSequence(u64);
impl ObservationSequence {
    /// Numeric sequence value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}
/// Opaque one-based batch identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObservationBatchId(u64);
impl ObservationBatchId {
    /// Numeric batch value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}
/// Opaque patch-lifetime identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LifetimeId(u64);
impl LifetimeId {
    /// Numeric lifetime value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Origin retained for the current patch lifetime.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatchOrigin {
    /// Exact supplied path, without canonicalization.
    File(PathBuf),
    /// In-memory configuration.
    InMemory,
}
/// Current patch identity and selected configuration metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct PatchInfo {
    /// Current lifetime.
    pub lifetime: LifetimeId,
    /// Load origin.
    pub origin: PatchOrigin,
    /// Patch schema version.
    pub version: String,
    /// Seed used to initialize modules.
    pub master_seed: u64,
    /// Current BPM.
    pub bpm: f32,
}
/// Reason an old patch lifetime ended.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnloadReason {
    /// Replaced by another patch.
    Replace,
    /// Rebuilt from current snapshot.
    Restart,
    /// Explicitly unloaded.
    ExplicitUnload,
}
/// One observed state change.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
pub enum ObservationChange {
    /// Actual core producer event.
    Core(OwnedChange),
    /// Retired patch boundary.
    PatchUnloaded {
        old: PatchInfo,
        successor: LifetimeId,
        reason: UnloadReason,
    },
    /// Reset accepted.
    Reset { source: ChangeSource },
    /// Running state changed.
    RunningChanged { previous: bool, running: bool },
    /// BPM accepted.
    GlobalBpmChanged {
        previous: f32,
        bpm: f32,
        source: ChangeSource,
    },
}
/// One record in the ordered stream.
#[derive(Debug, Clone, PartialEq)]
pub struct Observation {
    /// Global sequence.
    pub sequence: ObservationSequence,
    /// Batch identity.
    pub batch: ObservationBatchId,
    /// True for the final record in this batch.
    pub last_in_batch: bool,
    /// Lifetime of this record.
    pub lifetime: LifetimeId,
    /// Sample boundary.
    pub sample: u64,
    /// Payload.
    pub change: ObservationChange,
}
/// Initial position for a reader.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservationStart {
    /// Begin after the newest record.
    Now,
    /// Begin at the oldest retained record.
    OldestRetained,
}
/// Exact half-open interval omitted by retention.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservationGap {
    /// First missing sequence.
    pub from: ObservationSequence,
    /// First sequence after the gap.
    pub to: ObservationSequence,
}
/// One bounded read result.
#[derive(Debug, Clone, PartialEq)]
pub struct ObservationPage {
    /// Missing interval, if this cursor fell behind.
    pub gap: Option<ObservationGap>,
    /// At most the requested number of records.
    pub records: Vec<Observation>,
}
/// Typed failure for observation reads and counters.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObservationError {
    /// Cursor belongs to another rack.
    WrongFacade,
    /// Monotone identity space is exhausted.
    CounterExhausted { counter: ObservationCounter },
}
/// Counter that exhausted its checked identity space.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservationCounter {
    /// Record sequence.
    Sequence,
    /// Batch identity.
    Batch,
    /// Rack lifetime.
    Lifetime,
    /// Cable identity.
    CableId,
    /// Core staging position.
    StagePosition,
}
impl std::fmt::Display for ObservationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WrongFacade => f.write_str("observation cursor belongs to another rack"),
            Self::CounterExhausted { counter } => {
                write!(f, "observation unavailable: {counter:?} counter exhausted")
            }
        }
    }
}
impl std::error::Error for ObservationError {}

/// Independent reader position owned by one rack facade.
///
/// Cloning shares the private facade identity but copies the current position,
/// so each clone advances independently. Failed reads never change that position.
#[derive(Debug, Clone)]
pub struct ObservationCursor {
    facade: Arc<()>,
    next: u64,
}
/// Cable details with their owning lifetime.
#[derive(Debug, Clone, PartialEq)]
pub struct CableInfo {
    /// Lifetime containing this cable.
    pub lifetime: LifetimeId,
    /// Logical descriptor.
    pub cable: oxurack_core::ObservedCable,
}
/// Target with its owning lifetime.
#[derive(Debug, Clone, PartialEq)]
pub struct ObservationTarget {
    /// Lifetime containing this target.
    pub lifetime: LifetimeId,
    /// Logical target.
    pub target: LogicalTarget,
}
/// Exact tag-query matching rule.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagMatch {
    /// At least one requested tag.
    Any,
    /// Every requested tag.
    All,
}
/// Scope used when matching a stored tag against a query.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagScope {
    /// Match only the exact tag spelling.
    Exact,
    /// Match an exact path or a slash-delimited descendant.
    Subtree,
}
/// Typed tag-query error.
#[non_exhaustive]
#[derive(Debug)]
pub enum TagQueryError {
    /// No tags supplied.
    EmptyQuery,
    /// One input failed core validation.
    InvalidTag {
        tag: String,
        source: oxurack_core::TagError,
    },
    /// A hierarchy query contains an empty, trimmed, or controlled path segment.
    InvalidHierarchy(String),
    /// No loaded patch.
    Core(oxurack_core::CoreError),
    /// Observation unavailable.
    Observation(ObservationError),
}

impl std::fmt::Display for TagQueryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyQuery => formatter.write_str("at least one tag is required"),
            Self::InvalidTag { tag, source } => write!(formatter, "invalid tag {tag:?}: {source}"),
            Self::InvalidHierarchy(tag) => {
                write!(formatter, "invalid hierarchical tag query {tag:?}")
            }
            Self::Core(error) => write!(formatter, "tag query failed: {error}"),
            Self::Observation(error) => write!(formatter, "tag query unavailable: {error}"),
        }
    }
}
impl std::error::Error for TagQueryError {}

#[derive(Debug)]
pub(super) struct Journal {
    pub(super) records: VecDeque<Observation>,
    pub(super) next_sequence: u64,
    pub(super) next_batch: u64,
    pub(super) next_lifetime: u64,
    pub(super) lifetime: LifetimeId,
    pub(super) current: Option<PatchInfo>,
    identity: Arc<()>,
    unavailable_counter: Option<ObservationCounter>,
}
impl Default for Journal {
    fn default() -> Self {
        Self {
            records: VecDeque::new(),
            next_sequence: 1,
            next_batch: 1,
            next_lifetime: 1,
            lifetime: LifetimeId(0),
            current: None,
            identity: Arc::new(()),
            unavailable_counter: None,
        }
    }
}
impl Journal {
    pub(super) fn mark_unavailable(&mut self, counter: ObservationCounter) {
        self.unavailable_counter.get_or_insert(counter);
    }
    fn unavailable_error(&self) -> Option<ObservationError> {
        self.unavailable_counter
            .map(|counter| ObservationError::CounterExhausted { counter })
    }
    pub(super) fn cursor(&self, start: ObservationStart) -> ObservationCursor {
        let next = match start {
            ObservationStart::Now => self.next_sequence,
            ObservationStart::OldestRetained => self
                .records
                .front()
                .map_or(self.next_sequence, |r| r.sequence.0),
        };
        ObservationCursor {
            facade: Arc::clone(&self.identity),
            next,
        }
    }
    pub(super) fn read(
        &self,
        cursor: &mut ObservationCursor,
        limit: NonZeroUsize,
    ) -> Result<ObservationPage, ObservationError> {
        if !Arc::ptr_eq(&self.identity, &cursor.facade) {
            return Err(ObservationError::WrongFacade);
        }
        if let Some(counter) = self.unavailable_counter {
            return Err(ObservationError::CounterExhausted { counter });
        }
        let oldest = self
            .records
            .front()
            .map_or(self.next_sequence, |r| r.sequence.0);
        let gap = (cursor.next < oldest).then_some(ObservationGap {
            from: ObservationSequence(cursor.next),
            to: ObservationSequence(oldest),
        });
        let start = cursor.next.max(oldest);
        let records: Vec<_> = self
            .records
            .iter()
            .filter(|r| r.sequence.0 >= start)
            .take(limit.get())
            .cloned()
            .collect();
        let next = records
            .last()
            .map_or(start, |r| r.sequence.0.saturating_add(1));
        cursor.next = next;
        Ok(ObservationPage { gap, records })
    }
    pub(super) fn append(
        &mut self,
        lifetime: LifetimeId,
        sample: u64,
        batch: ObservationBatchId,
        changes: Vec<ObservationChange>,
    ) -> Result<(), ObservationError> {
        let end = self.next_sequence.checked_add(changes.len() as u64).ok_or(
            ObservationError::CounterExhausted {
                counter: ObservationCounter::Sequence,
            },
        )?;
        for (index, change) in changes.into_iter().enumerate() {
            let sequence = self.next_sequence + index as u64;
            self.records.push_back(Observation {
                sequence: ObservationSequence(sequence),
                batch,
                last_in_batch: sequence + 1 == end,
                lifetime,
                sample,
                change,
            });
            if self.records.len() > 1024 {
                self.records.pop_front();
            }
        }
        self.next_sequence = end;
        Ok(())
    }
    pub(super) fn next_lifetime(&mut self) -> Option<LifetimeId> {
        if self.unavailable_counter.is_some() {
            return None;
        }
        let current = LifetimeId(self.next_lifetime);
        let Some(next) = self.next_lifetime.checked_add(1) else {
            self.mark_unavailable(ObservationCounter::Lifetime);
            return None;
        };
        self.next_lifetime = next;
        self.lifetime = current;
        Some(current)
    }
    pub(super) fn publish(
        &mut self,
        lifetime: LifetimeId,
        sample: u64,
        changes: Vec<ObservationChange>,
    ) {
        if changes.is_empty() || self.unavailable_counter.is_some() {
            return;
        }
        let batch = ObservationBatchId(self.next_batch);
        let Some(next) = self.next_batch.checked_add(1) else {
            self.mark_unavailable(ObservationCounter::Batch);
            return;
        };
        if self.append(lifetime, sample, batch, changes).is_ok() {
            self.next_batch = next;
        } else {
            self.mark_unavailable(ObservationCounter::Sequence);
        }
    }
    pub(super) fn publish_staged(
        &mut self,
        lifetime: LifetimeId,
        sample: u64,
        prefix: Option<(LifetimeId, u64, ObservationChange)>,
        staged: Vec<oxurack_core::StagedChange>,
        emitted: u64,
        failure: Option<oxurack_core::observation::StagingFailure>,
    ) {
        if let Some(failure) = failure {
            self.mark_unavailable(match failure {
                oxurack_core::observation::StagingFailure::CableId => ObservationCounter::CableId,
                oxurack_core::observation::StagingFailure::Position => {
                    ObservationCounter::StagePosition
                }
            });
            return;
        }
        if self.unavailable_counter.is_some() || (emitted == 0 && prefix.is_none()) {
            return;
        }
        let batch = ObservationBatchId(self.next_batch);
        let Some(next_batch) = self.next_batch.checked_add(1) else {
            self.mark_unavailable(ObservationCounter::Batch);
            return;
        };
        let prefix_count = u64::from(prefix.is_some());
        let Some(end) = self
            .next_sequence
            .checked_add(prefix_count)
            .and_then(|n| n.checked_add(emitted))
        else {
            self.mark_unavailable(ObservationCounter::Sequence);
            return;
        };
        let base = self.next_sequence;
        let mut pending = Vec::with_capacity(staged.len() + usize::from(prefix.is_some()));
        if let Some((old_lifetime, old_sample, change)) = prefix {
            pending.push((base, old_lifetime, old_sample, change));
        }
        pending.extend(staged.into_iter().map(|item| {
            (
                base + prefix_count + item.position - 1,
                lifetime,
                sample,
                ObservationChange::Core(item.change),
            )
        }));
        for (sequence, record_lifetime, record_sample, change) in pending {
            self.records.push_back(Observation {
                sequence: ObservationSequence(sequence),
                batch,
                last_in_batch: sequence + 1 == end,
                lifetime: record_lifetime,
                sample: record_sample,
                change,
            });
            if self.records.len() > 1024 {
                self.records.pop_front();
            }
        }
        self.next_sequence = end;
        self.next_batch = next_batch;
    }
}

impl super::Oxurack {
    pub(super) fn flush_staging(&mut self) {
        let (emitted, records, failure) = {
            let Some(mut staging) = self
                .app
                .world_mut()
                .get_resource_mut::<oxurack_core::ObservationStaging>()
            else {
                return;
            };
            let (emitted, records, _) = staging.take_packet();
            (emitted, records, staging.failure())
        };
        self.observation.publish_staged(
            self.observation.lifetime,
            self.sample_time().completed_samples(),
            None,
            records,
            emitted,
            failure,
        );
    }
    /// Creates an independent observation reader at the requested position.
    ///
    /// `Now` starts after the latest allocated sequence. `OldestRetained` starts
    /// at the oldest retained sequence, or at `Now` when the journal is empty.
    /// Neither start mode claims access to records already evicted.
    ///
    /// # Errors
    ///
    /// Returns `CounterExhausted` when this facade's observation stream is
    /// unavailable. This does not change rack membership or playback.
    pub fn observe(&self, start: ObservationStart) -> Result<ObservationCursor, ObservationError> {
        if let Some(error) = self.observation.unavailable_error() {
            return Err(error);
        }
        Ok(self.observation.cursor(start))
    }
    /// Reads at most `limit` retained records and advances only this cursor.
    ///
    /// An eviction gap is reported as a half-open sequence interval before the
    /// retained suffix. A page may split an operation batch.
    ///
    /// # Errors
    ///
    /// Checks cursor ownership before stream availability. `WrongFacade` and
    /// `CounterExhausted` leave the cursor unchanged.
    pub fn read_observations(
        &self,
        cursor: &mut ObservationCursor,
        limit: NonZeroUsize,
    ) -> Result<ObservationPage, ObservationError> {
        self.observation.read(cursor, limit)
    }
    /// Returns current patch identity, if a patch is loaded and observable.
    ///
    /// The authoritative loaded state and origin remain available to lifecycle
    /// and playback operations even if the observation counters are exhausted.
    ///
    /// # Errors
    ///
    /// Returns `CounterExhausted` after a monotone observation identity can no
    /// longer be represented.
    pub fn patch_info(&self) -> Result<Option<PatchInfo>, ObservationError> {
        if let Some(error) = self.observation.unavailable_error() {
            return Err(error);
        }
        Ok(self.loaded_identity.as_ref().map(|identity| {
            identity.observation_info(
                self.observation.lifetime,
                self.app
                    .world()
                    .resource::<oxurack_core::PatchVersion>()
                    .as_str(),
            )
        }))
    }
    /// Reports loaded membership independently of journal availability.
    #[must_use]
    pub fn has_patch(&self) -> bool {
        self.loaded_identity.is_some()
    }

    /// Lists live cables in patch-vector order with their stable IDs.
    ///
    /// This reads current rack state and does not allocate cable identities.
    ///
    /// # Errors
    ///
    /// Returns the journal's terminal `CounterExhausted` error if observation
    /// identifiers are unavailable; cable state itself is not modified.
    pub fn cables(&mut self) -> Result<Vec<CableInfo>, ObservationError> {
        if let Some(error) = self.observation.unavailable_error() {
            return Err(error);
        }
        let lifetime = self.observation.lifetime;
        let world = self.app.world_mut();
        let mut query = world.query::<(
            bevy_ecs::prelude::Entity,
            &oxurack_core::Cable,
            Option<&oxurack_core::CableOrder>,
        )>();
        let mut entities: Vec<_> = query
            .iter(world)
            .map(|(entity, _, order)| (order.map_or(usize::MAX, |order| order.0), entity))
            .collect();
        entities.sort_unstable();
        Ok(entities
            .into_iter()
            .filter_map(|(_, entity)| {
                oxurack_core::observation::describe_cable(world, entity)
                    .map(|cable| CableInfo { lifetime, cable })
            })
            .collect())
    }

    /// Finds rack, module, and cable labels using exact validated tag strings.
    ///
    /// Inputs are borrowed; results own their logical targets and identify the
    /// lifetime in which each target was observed. Matching is case-sensitive.
    ///
    /// # Errors
    ///
    /// Returns `EmptyQuery`, `InvalidTag`, `Core(NoPatchLoaded)`, or
    /// `Observation(CounterExhausted)` without changing rack state.
    pub fn find_tags(
        &mut self,
        mode: TagMatch,
        tags: &[&str],
    ) -> Result<Vec<ObservationTarget>, TagQueryError> {
        self.find_tags_scoped(mode, TagScope::Exact, tags)
    }

    /// Finds current targets using exact tags or slash-delimited hierarchy.
    ///
    /// Exact mode preserves the same case-sensitive legacy matching as
    /// [`Self::find_tags`]. Subtree mode validates query paths and ignores
    /// malformed stored paths while retaining their legacy Exact behavior.
    /// Results preserve rack, sorted module, and sorted cable order.
    ///
    /// # Errors
    ///
    /// Returns `EmptyQuery`, `InvalidTag`, `InvalidHierarchy`,
    /// `Core(NoPatchLoaded)`, or `Observation(CounterExhausted)` without
    /// changing rack state.
    pub fn find_tags_scoped(
        &mut self,
        mode: TagMatch,
        scope: TagScope,
        tags: &[&str],
    ) -> Result<Vec<ObservationTarget>, TagQueryError> {
        if tags.is_empty() {
            return Err(TagQueryError::EmptyQuery);
        }
        let mut wanted = std::collections::BTreeSet::new();
        for raw in tags {
            if scope == TagScope::Subtree && !super::queries::valid_hierarchical_path(raw) {
                return Err(TagQueryError::InvalidHierarchy((*raw).to_owned()));
            }
            let tag = oxurack_core::Tag::new(*raw).map_err(|source| TagQueryError::InvalidTag {
                tag: (*raw).to_owned(),
                source,
            })?;
            wanted.insert(tag);
        }
        if let Some(error) = self.observation.unavailable_error() {
            return Err(TagQueryError::Observation(error));
        }
        if !self.has_patch() {
            return Err(TagQueryError::Core(oxurack_core::CoreError::NoPatchLoaded));
        }
        let lifetime = self.observation.lifetime;
        let world = self.app.world_mut();
        let mut result = Vec::new();
        if let Some(meta) = world.get_resource::<oxurack_core::RackMeta>()
            && super::queries::tags_match(&meta.tags, &wanted, mode, scope)
        {
            result.push(ObservationTarget {
                lifetime,
                target: LogicalTarget::Rack,
            });
        }
        let handle = world
            .get_resource::<oxurack_core::PatchHandle>()
            .cloned()
            .ok_or(TagQueryError::Core(oxurack_core::CoreError::NoPatchLoaded))?;
        let mut modules: Vec<_> = handle.modules.into_iter().collect();
        modules.sort_by(|a, b| a.0.cmp(&b.0));
        for (name, entity) in modules {
            if world
                .get::<oxurack_core::Tags>(entity)
                .is_some_and(|set| super::queries::tags_match(&set.0, &wanted, mode, scope))
            {
                result.push(ObservationTarget {
                    lifetime,
                    target: LogicalTarget::Module(name),
                });
            }
        }
        let mut query = world.query::<(
            bevy_ecs::prelude::Entity,
            &oxurack_core::Cable,
            Option<&oxurack_core::CableOrder>,
        )>();
        let cable_entities: Vec<_> = query.iter(world).map(|(entity, _, _)| entity).collect();
        let mut cable_targets = Vec::new();
        for entity in cable_entities {
            if world
                .get::<oxurack_core::Tags>(entity)
                .is_some_and(|set| super::queries::tags_match(&set.0, &wanted, mode, scope))
                && let Some(cable) = oxurack_core::observation::describe_cable(world, entity)
            {
                cable_targets.push(cable);
            }
        }
        cable_targets.sort_by(|a, b| {
            (&a.source, &a.target, a.occurrence).cmp(&(&b.source, &b.target, b.occurrence))
        });
        result.extend(cable_targets.into_iter().map(|cable| ObservationTarget {
            lifetime,
            target: LogicalTarget::Cable(cable),
        }));
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    use oxurack_core::{LabelKind, LabelTarget, LabelValue, Tag};
    use oxurack_mod_clock::ClockModule;
    use oxurack_mod_lfo::LfoModule;
    use oxurack_mod_turingmachine::TuringMachineModule;

    const PATCH: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/resources/patches/turing-machine-lfo.ron"
    );

    fn rack_with_patch(path: &Path) -> crate::Oxurack {
        let mut rack = crate::Oxurack::new();
        rack.try_install::<ClockModule>().unwrap();
        rack.try_install::<LfoModule>().unwrap();
        rack.try_install::<TuringMachineModule>().unwrap();
        rack.try_install::<crate::MidiOutModule>().unwrap();
        rack.load_patch(path).unwrap();
        rack
    }

    fn tags(values: &[&str]) -> LabelValue {
        LabelValue::Tags(
            values
                .iter()
                .map(|value| Tag::new(*value).unwrap())
                .collect(),
        )
    }

    #[test]
    fn malformed_hierarchical_paths_are_typed_and_exact_legacy_stays_available() {
        let mut rack = crate::Oxurack::new();
        for invalid in ["/voice", "voice/", "voice//lead"] {
            assert!(
                matches!(rack.find_tags_scoped(TagMatch::Any, TagScope::Subtree, &[invalid]), Err(TagQueryError::InvalidHierarchy(value)) if value == invalid)
            );
        }
        assert!(matches!(
            rack.find_tags(TagMatch::Any, &["voice//lead"]),
            Err(TagQueryError::Core(oxurack_core::CoreError::NoPatchLoaded))
        ));
    }

    #[test]
    fn scoped_facade_queries_preserve_order_duplicates_and_saved_legacy_paths() {
        let mut rack = rack_with_patch(Path::new(PATCH));
        let occurrence = rack
            .patch(
                ("lfo_main", "bipolar_out"),
                ("tm_main", "change_modulation"),
                None,
            )
            .unwrap();
        assert_eq!(occurrence, 1);
        rack.set_label(
            &LabelTarget::Rack,
            LabelKind::Tags,
            tags(&["voice", "tone", "other"]),
        )
        .unwrap();
        rack.set_label(
            &LabelTarget::Module("tm_main".into()),
            LabelKind::Tags,
            tags(&["voice/lead", "tone"]),
        )
        .unwrap();
        rack.set_label(
            &LabelTarget::Module("lfo_main".into()),
            LabelKind::Tags,
            tags(&["voice//lead", "tone"]),
        )
        .unwrap();
        rack.set_label(
            &LabelTarget::Module("clock_main".into()),
            LabelKind::Tags,
            tags(&["voiceover/lead", "tone"]),
        )
        .unwrap();
        let cable_targets: Vec<_> = rack
            .cables()
            .unwrap()
            .into_iter()
            .filter(|cable| {
                cable.cable.source == ("lfo_main".into(), "bipolar_out".into())
                    && cable.cable.target == ("tm_main".into(), "change_modulation".into())
            })
            .collect();
        assert_eq!(cable_targets.len(), 2);
        assert_eq!(
            cable_targets
                .iter()
                .map(|cable| cable.cable.occurrence)
                .collect::<Vec<_>>(),
            [0, 1]
        );
        for cable in &cable_targets {
            rack.set_label(
                &LabelTarget::Cable {
                    source: cable.cable.source.clone(),
                    target: cable.cable.target.clone(),
                    occurrence: cable.cable.occurrence,
                },
                LabelKind::Tags,
                tags(&["voice/lead/route", "tone"]),
            )
            .unwrap();
        }

        let before_time = rack.sample_time();
        let mut cursor = rack.observe(ObservationStart::Now).unwrap();
        let expected = rack
            .find_tags_scoped(TagMatch::Any, TagScope::Subtree, &["voice"])
            .unwrap();
        assert_eq!(rack.sample_time(), before_time);
        assert!(rack.drain_midi().next().is_none());
        assert!(
            rack.read_observations(&mut cursor, NonZeroUsize::new(32).unwrap())
                .unwrap()
                .records
                .is_empty()
        );
        assert!(matches!(
            expected[0].target,
            oxurack_core::LogicalTarget::Rack
        ));
        assert!(matches!(
            &expected[1].target,
            oxurack_core::LogicalTarget::Module(name) if name == "tm_main"
        ));
        assert_eq!(
            expected
                .iter()
                .filter_map(|target| match &target.target {
                    oxurack_core::LogicalTarget::Cable(cable)
                        if cable.source == ("lfo_main".into(), "bipolar_out".into())
                            && cable.target == ("tm_main".into(), "change_modulation".into()) =>
                    {
                        Some(cable.occurrence)
                    }
                    _ => None,
                })
                .collect::<Vec<_>>(),
            [0, 1]
        );
        assert_eq!(expected.len(), 4);
        assert_eq!(
            rack.find_tags_scoped(TagMatch::Any, TagScope::Subtree, &["voice", "voice"])
                .unwrap(),
            expected
        );
        assert_eq!(
            rack.find_tags_scoped(TagMatch::All, TagScope::Subtree, &["tone", "voice", "tone"])
                .unwrap(),
            expected
        );
        assert_eq!(
            rack.find_tags_scoped(TagMatch::All, TagScope::Subtree, &["voice", "other"])
                .unwrap()
                .iter()
                .map(|target| target.target.clone())
                .collect::<Vec<_>>(),
            [oxurack_core::LogicalTarget::Rack]
        );
        assert_eq!(
            rack.find_tags(TagMatch::Any, &["voice"]).unwrap(),
            [expected[0].clone()]
        );
        assert_eq!(
            rack.find_tags_scoped(TagMatch::Any, TagScope::Exact, &["voice"])
                .unwrap(),
            [expected[0].clone()]
        );
        assert_eq!(
            rack.find_tags(TagMatch::Any, &["voice//lead"])
                .unwrap()
                .iter()
                .map(|target| target.target.clone())
                .collect::<Vec<_>>(),
            [oxurack_core::LogicalTarget::Module("lfo_main".into())]
        );
        assert!(
            !rack
                .find_tags_scoped(TagMatch::Any, TagScope::Subtree, &["voice"])
                .unwrap()
                .iter()
                .any(|target| target.target
                    == oxurack_core::LogicalTarget::Module("lfo_main".into()))
        );

        let path = std::env::temp_dir().join(format!(
            "oxurack-slice03-tags-{}-{}.ron",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        rack.save_patch(&path).unwrap();
        let mut restored = rack_with_patch(&path);
        assert_eq!(
            restored
                .find_tags(TagMatch::Any, &["voice//lead"])
                .unwrap()
                .iter()
                .map(|target| target.target.clone())
                .collect::<Vec<_>>(),
            [oxurack_core::LogicalTarget::Module("lfo_main".into())]
        );
        assert!(
            !restored
                .find_tags_scoped(TagMatch::Any, TagScope::Subtree, &["voice"])
                .unwrap()
                .iter()
                .any(|target| target.target
                    == oxurack_core::LogicalTarget::Module("lfo_main".into()))
        );
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn facade_counter_exhaustion_is_typed_and_terminal() {
        let mut journal = Journal {
            next_sequence: u64::MAX,
            ..Journal::default()
        };
        journal.publish(
            LifetimeId(1),
            0,
            vec![ObservationChange::Reset {
                source: ChangeSource::DirectApi,
            }],
        );
        assert_eq!(
            journal.unavailable_error(),
            Some(ObservationError::CounterExhausted {
                counter: ObservationCounter::Sequence
            })
        );

        let mut journal = Journal {
            next_batch: u64::MAX,
            ..Journal::default()
        };
        journal.publish(
            LifetimeId(1),
            0,
            vec![ObservationChange::Reset {
                source: ChangeSource::DirectApi,
            }],
        );
        assert_eq!(
            journal.unavailable_error(),
            Some(ObservationError::CounterExhausted {
                counter: ObservationCounter::Batch
            })
        );

        let mut journal = Journal {
            next_lifetime: u64::MAX,
            ..Journal::default()
        };
        assert_eq!(journal.next_lifetime(), None);
        assert_eq!(
            journal.unavailable_error(),
            Some(ObservationError::CounterExhausted {
                counter: ObservationCounter::Lifetime
            })
        );
    }

    #[test]
    fn foreign_cursor_precedes_exhaustion_and_failed_reads_keep_position() {
        let owner = Journal::default();
        let mut cursor = owner.cursor(ObservationStart::Now);
        let before = cursor.next;
        let mut foreign = Journal::default();
        foreign.mark_unavailable(ObservationCounter::Sequence);
        assert_eq!(
            foreign.read(&mut cursor, NonZeroUsize::new(1).unwrap()),
            Err(ObservationError::WrongFacade)
        );
        assert_eq!(cursor.next, before);

        let mut owned = owner;
        owned.mark_unavailable(ObservationCounter::Batch);
        assert_eq!(
            owned.read(&mut cursor, NonZeroUsize::new(1).unwrap()),
            Err(ObservationError::CounterExhausted {
                counter: ObservationCounter::Batch
            })
        );
        assert_eq!(cursor.next, before);
    }

    #[test]
    fn staging_failures_keep_their_typed_counter_mapping() {
        for (failure, counter) in [
            (
                oxurack_core::observation::StagingFailure::CableId,
                ObservationCounter::CableId,
            ),
            (
                oxurack_core::observation::StagingFailure::Position,
                ObservationCounter::StagePosition,
            ),
        ] {
            let mut journal = Journal::default();
            journal.publish_staged(LifetimeId(0), 0, None, Vec::new(), 0, Some(failure));
            assert_eq!(
                journal.unavailable_error(),
                Some(ObservationError::CounterExhausted { counter })
            );
        }
    }

    #[test]
    fn first_terminal_failure_is_preserved_across_later_failures() {
        let mut journal = Journal {
            next_sequence: u64::MAX,
            ..Journal::default()
        };
        journal.publish(
            LifetimeId(0),
            0,
            vec![ObservationChange::Reset {
                source: ChangeSource::DirectApi,
            }],
        );
        let first = Some(ObservationError::CounterExhausted {
            counter: ObservationCounter::Sequence,
        });
        assert_eq!(journal.unavailable_error(), first);

        journal.publish_staged(
            LifetimeId(0),
            0,
            None,
            Vec::new(),
            0,
            Some(oxurack_core::observation::StagingFailure::CableId),
        );
        assert_eq!(journal.unavailable_error(), first);

        journal.mark_unavailable(ObservationCounter::StagePosition);
        assert_eq!(journal.unavailable_error(), first);
    }
}
