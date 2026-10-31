//! Error types for the oxurack-core crate.
//!
//! Errors are organised into a top-level [`CoreError`] that wraps the
//! domain-specific [`PatchError`] and [`TickError`] enums. All errors
//! use `thiserror` for ergonomic `Display` and `From` implementations.

use crate::{MergePolicy, TagError, ValueKind};

/// Top-level error type for the core crate.
#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    /// A rack-note operation or validation error.
    #[error("note error: {0}")]
    Note(#[from] crate::NoteError),
    /// A whole-rack lifecycle operation requires a stopped rack.
    #[error("rack lifecycle operation requires a stopped rack")]
    LifecycleRequiresStopped,

    /// A whole-rack lifecycle operation cannot discard unread MIDI output.
    #[error("rack lifecycle operation requires drained MIDI output ({count} pending events)")]
    PendingMidi {
        /// Number of events that must be drained first.
        count: usize,
    },

    /// A candidate module hook or spawner emitted performance MIDI before commit.
    #[error("candidate rack produced {count} MIDI events before commit")]
    CandidateMidiNotEmpty {
        /// Number of candidate events that must be absent.
        count: usize,
    },
    /// An error occurred while building or modifying a patch.
    #[error("patch error: {0}")]
    Patch(#[from] PatchError),

    /// An error occurred during a tick (frame processing).
    #[error("tick error: {0}")]
    Tick(#[from] TickError),

    /// A named parameter was not found on the given module.
    #[error("parameter '{param}' not found on module '{module}'")]
    UnknownParameter {
        /// Module instance name.
        module: String,
        /// Parameter name that was looked up.
        param: String,
    },

    /// A parameter rejected the supplied value.
    #[error("parameter '{param}' on module '{module}' rejected value: {reason}")]
    InvalidParameterValue {
        /// Module instance name.
        module: String,
        /// Parameter name.
        param: String,
        /// Human-readable explanation of why the value was rejected.
        reason: String,
    },

    /// A module kind was already installed for a different Rust type.
    #[error("module kind conflict: '{kind}' is already installed by another Rust type")]
    ModuleKindConflict {
        /// The module kind claimed by both Rust types.
        kind: String,
    },

    /// A manual sample was requested while the rack uses its live driver.
    #[error("manual samples require the manual simulation driver")]
    ManualSampleRequiresManualDriver,

    /// No module instance with the given name exists in the loaded patch.
    #[error("unknown module instance: '{0}'")]
    UnknownModule(String),

    /// No patch is loaded; cannot resolve module instance names.
    #[error("no patch loaded")]
    NoPatchLoaded,

    /// A label payload does not match its field or supported target.
    #[error("invalid value for label {kind:?}: {reason}")]
    InvalidLabelValue {
        /// The label field that rejected the payload.
        kind: crate::LabelKind,
        /// Why the target or payload is unsupported.
        reason: String,
    },

    /// No cable exists at the selected zero-based endpoint occurrence.
    #[error("unknown cable {source_endpoint:?} -> {target_endpoint:?} occurrence {occurrence}")]
    UnknownCable {
        /// Source `(module instance, port)` endpoint.
        source_endpoint: (String, String),
        /// Target `(module instance, port)` endpoint.
        target_endpoint: (String, String),
        /// Zero-based occurrence requested.
        occurrence: usize,
    },

    /// A cable endpoint has the wrong signal direction.
    #[error("invalid cable direction for {module}.{port}: expected {expected:?}, got {actual:?}")]
    InvalidCableDirection {
        /// Module instance name.
        module: String,
        /// Port name.
        port: String,
        /// Required direction.
        expected: crate::PortDirection,
        /// Actual port direction.
        actual: crate::PortDirection,
    },

    /// The transform is invalid for the source and target signal kinds.
    #[error(
        "invalid cable transform {transform:?} for {source_kind:?} -> {target_kind:?}: {reason}"
    )]
    InvalidCableTransform {
        /// Source port kind.
        source_kind: ValueKind,
        /// Target port kind.
        target_kind: ValueKind,
        /// Requested cable transform.
        transform: crate::CableTransform,
        /// Explanation of the rejected parameter or kind combination.
        reason: String,
    },

    /// No next cable ordinal can be represented without wrapping.
    #[error("cable order is exhausted")]
    CableOrderExhausted,

    /// The command is recognized but not yet implemented in this crate.
    ///
    /// Returned by [`dispatch_core_command`](crate::dispatch_core_command)
    /// for commands whose implementation requires infrastructure provided
    /// by the umbrella crate.
    #[error("command not implemented: {0}")]
    NotImplemented(&'static str),

    /// The requested module instance has a different registered Rust type.
    #[error("module type mismatch for '{module}': expected {expected}, found {actual}")]
    ModuleTypeMismatch {
        /// Module instance name.
        module: String,
        /// Requested Rust type name.
        expected: String,
        /// Installed Rust type name or actual module kind.
        actual: String,
    },

    /// A bound module, port, or knob reference belongs to a retired owner.
    #[error("stale handle for module '{module}'")]
    StaleHandle {
        /// Module instance name carried by the reference.
        module: String,
    },

    /// A dotted reference is empty or ambiguous.
    #[error("invalid reference '{value}'")]
    InvalidReference {
        /// Original dotted input.
        value: String,
    },

    /// The active patch and ECS ownership hierarchy disagree.
    #[error("invalid ownership for module '{module}': {reason}")]
    InvalidModuleOwnership {
        /// Module instance name.
        module: String,
        /// Description of the inconsistent ownership state.
        reason: String,
    },

    /// The facade command queue already contains its maximum outstanding slots.
    #[error("command queue is full (capacity {capacity})")]
    CommandQueueFull {
        /// Maximum number of pending or uncollected result slots.
        capacity: usize,
    },

    /// No further command identifier can be allocated without wrapping.
    #[error("command identifier space is exhausted")]
    CommandIdExhausted,
}

/// Errors related to patch construction and cable routing.
#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum PatchError {
    /// Rack note wire data failed schema or journal validation.
    #[error("invalid notes: {0}")]
    Notes(#[from] crate::NoteError),
    /// The live ECS state cannot be represented by a patch configuration.
    #[error("cannot snapshot current patch: {reason}")]
    UnsupportedSnapshot {
        /// Identifies the selected ECS state that could not be represented.
        reason: String,
    },

    /// The requested module kind is not registered.
    #[error("unknown module kind: '{0}'")]
    UnknownModuleKind(String),

    /// A module instance name was used more than once.
    #[error("duplicate instance name: '{0}'")]
    DuplicateInstanceName(String),

    /// The named port does not exist on the given module.
    #[error("unknown port '{port}' on module '{module}'")]
    UnknownPort {
        /// Module instance name.
        module: String,
        /// Port name that was looked up.
        port: String,
    },

    /// The merge policy is not valid for the port's value kind.
    #[error(
        "merge policy {policy:?} is not legal for value kind {kind:?} on port '{module}::{port}'"
    )]
    IllegalMerge {
        /// Module instance name.
        module: String,
        /// Port name.
        port: String,
        /// The value kind of the port.
        kind: ValueKind,
        /// The merge policy that was rejected.
        policy: MergePolicy,
    },

    /// A feedback cycle was detected in the patch graph.
    #[error("feedback cycle detected through modules: {0:?}")]
    FeedbackCycle(Vec<String>),

    /// Source and target ports have incompatible value kinds.
    #[error(
        "cable source and target value kinds are incompatible: {source_kind:?} -> {target_kind:?}"
    )]
    KindMismatch {
        /// Value kind of the cable source port.
        source_kind: ValueKind,
        /// Value kind of the cable target port.
        target_kind: ValueKind,
    },

    /// The patch's BPM value is invalid (zero, negative, or non-finite).
    #[error("invalid BPM: {0}")]
    InvalidBpm(f32),

    /// A module parameter contains a non-finite float (NaN or ±infinity).
    #[error("non-finite float in parameter '{parameter}' on module '{module}'")]
    NonFiniteFloat {
        /// Module instance name.
        module: String,
        /// Parameter name.
        parameter: String,
    },

    /// A tag in the patch file failed validation.
    #[error("invalid tag '{tag}' on {context}: {reason}")]
    InvalidTag {
        /// Human-readable context (e.g. `"module 'vco_1'"`, `"rack"`).
        context: String,
        /// The offending tag string.
        tag: String,
        /// Why it failed (the underlying [`TagError`]).
        #[source]
        reason: TagError,
    },

    /// Failed to deserialize a RON patch description.
    #[error("RON parse error: {0}")]
    Deserialize(String),

    /// An I/O error occurred reading or writing a patch file.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Failed to serialise a patch to RON.
    #[error("RON serialization error: {0}")]
    Serialize(String),
}

/// Errors that can occur during frame processing (tick).
#[non_exhaustive]
#[derive(Debug, Clone, thiserror::Error)]
pub enum TickError {
    /// A module panicked during its tick callback.
    #[error("module '{0}' panicked during tick")]
    ModulePanic(String),

    /// The real-time MIDI queue overflowed; events were dropped.
    #[error("RT queue full; dropped {0} MIDI events this frame")]
    MidiQueueOverflow(usize),

    /// New samples were denied because unread output or a terminal fault remains.
    #[error(
        "MIDI output backpressure with {pending_messages} pending messages after {completed_samples} completed samples"
    )]
    OutputBackpressure {
        /// Events still awaiting drain.
        pending_messages: usize,
        /// Samples completed by the current facade request.
        completed_samples: u64,
    },

    /// A used MIDI sink input contained an invalid value.
    #[error(
        "invalid MIDI output at {module}::{port}: {reason} (after {completed_samples} completed samples)"
    )]
    InvalidMidiOutput {
        /// Sink instance name.
        module: String,
        /// Input port name.
        port: String,
        /// Validation failure.
        reason: String,
        /// Samples completed by the current facade request.
        completed_samples: u64,
    },

    /// Static event storage could not be constructed or admitted safely.
    #[error("MIDI output capacity error: {reason} (after {completed_samples} completed samples)")]
    OutputCapacity {
        /// Capacity failure detail.
        reason: String,
        /// Samples completed by the current facade request.
        completed_samples: u64,
    },
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    // ── CoreError Display ───────────────────────────────────────────

    #[test]
    fn test_core_error_from_patch_error() {
        let patch_err = PatchError::UnknownModuleKind("reverb".into());
        let core_err = CoreError::from(patch_err);
        let msg = format!("{core_err}");
        assert!(
            msg.contains("patch error"),
            "expected 'patch error' in: {msg}"
        );
        assert!(msg.contains("reverb"), "expected 'reverb' in: {msg}");
    }

    #[test]
    fn test_core_error_from_tick_error() {
        let tick_err = TickError::ModulePanic("vco_1".into());
        let core_err = CoreError::from(tick_err);
        let msg = format!("{core_err}");
        assert!(
            msg.contains("tick error"),
            "expected 'tick error' in: {msg}"
        );
        assert!(msg.contains("vco_1"), "expected 'vco_1' in: {msg}");
    }

    #[test]
    fn test_core_error_unknown_module_display() {
        let err = CoreError::UnknownModule("clock_1".into());
        let msg = format!("{err}");
        assert_eq!(msg, "unknown module instance: 'clock_1'");
    }

    #[test]
    fn test_core_error_no_patch_loaded_display() {
        let err = CoreError::NoPatchLoaded;
        let msg = format!("{err}");
        assert_eq!(msg, "no patch loaded");
    }

    #[test]
    fn test_core_error_not_implemented_display() {
        let err = CoreError::NotImplemented("SetParameter");
        let msg = format!("{err}");
        assert_eq!(msg, "command not implemented: SetParameter");
    }

    #[test]
    fn test_core_error_unknown_parameter() {
        let err = CoreError::UnknownParameter {
            module: "vco_1".into(),
            param: "detune".into(),
        };
        let msg = format!("{err}");
        assert_eq!(msg, "parameter 'detune' not found on module 'vco_1'");
    }

    #[test]
    fn test_core_error_invalid_parameter_value() {
        let err = CoreError::InvalidParameterValue {
            module: "filter".into(),
            param: "cutoff".into(),
            reason: "must be between 20 and 20000".into(),
        };
        let msg = format!("{err}");
        assert!(msg.contains("filter"), "expected 'filter' in: {msg}");
        assert!(msg.contains("cutoff"), "expected 'cutoff' in: {msg}");
        assert!(msg.contains("must be between"), "expected reason in: {msg}");
    }

    // ── PatchError Display ──────────────────────────────────────────

    #[test]
    fn test_patch_error_unknown_module_kind() {
        let err = PatchError::UnknownModuleKind("reverb".into());
        assert_eq!(format!("{err}"), "unknown module kind: 'reverb'");
    }

    #[test]
    fn test_patch_error_duplicate_instance_name() {
        let err = PatchError::DuplicateInstanceName("vco_1".into());
        assert_eq!(format!("{err}"), "duplicate instance name: 'vco_1'");
    }

    #[test]
    fn test_patch_error_unknown_port() {
        let err = PatchError::UnknownPort {
            module: "vco_1".into(),
            port: "freq".into(),
        };
        assert_eq!(format!("{err}"), "unknown port 'freq' on module 'vco_1'");
    }

    #[test]
    fn test_patch_error_illegal_merge() {
        let err = PatchError::IllegalMerge {
            module: "mixer".into(),
            port: "in_1".into(),
            kind: ValueKind::Midi,
            policy: MergePolicy::Average,
        };
        let msg = format!("{err}");
        assert!(msg.contains("Average"), "expected 'Average' in: {msg}");
        assert!(msg.contains("Midi"), "expected 'Midi' in: {msg}");
        assert!(
            msg.contains("mixer::in_1"),
            "expected 'mixer::in_1' in: {msg}"
        );
    }

    #[test]
    fn test_patch_error_feedback_cycle() {
        let err = PatchError::FeedbackCycle(vec!["vco".into(), "filter".into(), "vca".into()]);
        let msg = format!("{err}");
        assert!(
            msg.contains("feedback cycle"),
            "expected 'feedback cycle' in: {msg}"
        );
        assert!(msg.contains("vco"), "expected 'vco' in: {msg}");
    }

    #[test]
    fn test_patch_error_kind_mismatch() {
        let err = PatchError::KindMismatch {
            source_kind: ValueKind::Float,
            target_kind: ValueKind::Midi,
        };
        let msg = format!("{err}");
        assert!(msg.contains("Float"), "expected 'Float' in: {msg}");
        assert!(msg.contains("Midi"), "expected 'Midi' in: {msg}");
    }

    #[test]
    fn test_patch_error_deserialize() {
        let err = PatchError::Deserialize("unexpected token at line 5".into());
        let msg = format!("{err}");
        assert!(
            msg.contains("RON parse error"),
            "expected 'RON parse error' in: {msg}"
        );
        assert!(
            msg.contains("unexpected token"),
            "expected detail in: {msg}"
        );
    }

    #[test]
    fn test_patch_error_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let err = PatchError::Io(io_err);
        let msg = format!("{err}");
        assert!(msg.contains("I/O error"), "expected 'I/O error' in: {msg}");
        assert!(msg.contains("file not found"), "expected detail in: {msg}");
    }

    #[test]
    fn test_patch_error_serialize() {
        let err = PatchError::Serialize("failed to serialize".into());
        let msg = format!("{err}");
        assert!(
            msg.contains("RON serialization error"),
            "expected 'RON serialization error' in: {msg}"
        );
        assert!(
            msg.contains("failed to serialize"),
            "expected detail in: {msg}"
        );
    }

    #[test]
    fn test_patch_error_invalid_bpm() {
        let err = PatchError::InvalidBpm(0.0);
        let msg = format!("{err}");
        assert!(
            msg.contains("invalid BPM"),
            "expected 'invalid BPM' in: {msg}"
        );
        assert!(msg.contains("0"), "expected value in: {msg}");
    }

    #[test]
    fn test_patch_error_non_finite_float() {
        let err = PatchError::NonFiniteFloat {
            module: "vco_1".into(),
            parameter: "cutoff".into(),
        };
        let msg = format!("{err}");
        assert!(
            msg.contains("non-finite float"),
            "expected 'non-finite float' in: {msg}"
        );
        assert!(msg.contains("cutoff"), "expected 'cutoff' in: {msg}");
        assert!(msg.contains("vco_1"), "expected 'vco_1' in: {msg}");
    }

    #[test]
    fn test_patch_error_invalid_tag_display() {
        let err = PatchError::InvalidTag {
            context: "rack".to_string(),
            tag: "bad ".to_string(),
            reason: TagError::LeadingOrTrailingWhitespace,
        };
        assert_eq!(
            format!("{err}"),
            "invalid tag 'bad ' on rack: tag must not have leading or trailing whitespace"
        );
    }

    #[test]
    fn test_patch_error_io_from_conversion() {
        let io_err = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "access denied");
        let patch_err: PatchError = io_err.into();
        assert!(
            matches!(patch_err, PatchError::Io(_)),
            "expected PatchError::Io, got: {patch_err:?}"
        );
    }

    // ── TickError Display ───────────────────────────────────────────

    #[test]
    fn test_tick_error_module_panic() {
        let err = TickError::ModulePanic("reverb_1".into());
        assert_eq!(format!("{err}"), "module 'reverb_1' panicked during tick");
    }

    #[test]
    fn test_tick_error_midi_queue_overflow() {
        let err = TickError::MidiQueueOverflow(12);
        assert_eq!(
            format!("{err}"),
            "RT queue full; dropped 12 MIDI events this frame"
        );
    }

    // ── From conversions ────────────────────────────────────────────

    #[test]
    fn test_from_patch_error_to_core_error() {
        let patch: PatchError = PatchError::DuplicateInstanceName("a".into());
        let core: CoreError = patch.into();
        assert!(matches!(core, CoreError::Patch(_)));
    }

    #[test]
    fn test_from_tick_error_to_core_error() {
        let tick: TickError = TickError::MidiQueueOverflow(5);
        let core: CoreError = tick.into();
        assert!(matches!(core, CoreError::Tick(_)));
    }
}
