//! Optional ECS adapter for the standalone Turing Machine engine.

use std::collections::HashMap;
use std::sync::OnceLock;

use bevy_app::App;
use bevy_ecs::prelude::{Component, Entity, Query, World};
use bevy_ecs::schedule::{InternedScheduleLabel, IntoScheduleConfigs};
use oxurack_core::{
    CoreError, CurrentValue, MergePolicy, Module, ModuleSpawnContext, OxurackModule,
    ParameterSchema, ParameterValue, PortDirection, PortSchema, TickPhase, Value, ValueKind,
    spawn_module_entity, spawn_port_on_module,
};

use crate::quantizer::Scale as EngineScale;
use crate::{StepOutputs, TuringMachine};

const DEFAULT_INVERSION_PROBABILITY: f32 = 0.25;
const ENGINE_VERSION: &str = "mk2-v1";
const DEFAULT_LENGTH: usize = 16;
const DEFAULT_LENGTH_POSITION: usize = 7;
const DEFAULT_ROOT: u8 = 0;
const DEFAULT_NOTE_MIN: u8 = 36;
const DEFAULT_NOTE_MAX: u8 = 84;

const PARAMETER_NAMES: [&str; 16] = [
    "inversion_probability",
    "write_mode",
    "engine_version",
    "length",
    "length_position",
    "scale",
    "root",
    "note_min",
    "note_max",
    "scale_output_scale",
    "scale_output_root",
    "volts_weight_1",
    "volts_weight_2",
    "volts_weight_3",
    "volts_weight_4",
    "volts_weight_5",
];

const PULSE_NAMES: [&str; 6] = [
    "pulse_1", "pulse_2", "pulse_3", "pulse_4", "pulse_5", "pulse_6",
];
const GATE_NAMES: [&str; 8] = [
    "gate_1", "gate_2", "gate_3", "gate_4", "gate_5", "gate_6", "gate_7", "gate_8",
];
const PULSE_STAGE_NAMES: [&str; 7] = [
    "pulse_stage_1",
    "pulse_stage_2",
    "pulse_stage_3",
    "pulse_stage_4",
    "pulse_stage_5",
    "pulse_stage_6",
    "pulse_stage_7",
];
const MK2_PULSE_NAMES: [&str; 4] = ["pulse_1_2", "pulse_2_4", "pulse_4_7", "pulse_1_2_4_7"];
const VOLTS_WEIGHT_NAMES: [&str; 5] = [
    "volts_weight_1",
    "volts_weight_2",
    "volts_weight_3",
    "volts_weight_4",
    "volts_weight_5",
];

/// The optional oxurack adapter for [`TuringMachine`].
pub struct TuringMachineModule;

#[derive(Debug, Clone, Copy)]
struct Ports {
    clock: Entity,
    write_modulation: Entity,
    change_modulation: Entity,
    write_override: Entity,
    reset: Entity,
    move_step: Entity,
    step: Entity,
    note: Entity,
    note_valid: Entity,
    velocity: Entity,
    velocity_valid: Entity,
    gate: Entity,
    scale_note: Entity,
    scale_note_valid: Entity,
    pulses: [Entity; 6],
    gates: [Entity; 8],
    div2: Entity,
    div4: Entity,
    noise_cc: Entity,
    register_bits: Entity,
    length: Entity,
    write_probability: Entity,
    dac_byte: Entity,
    main_cv: Entity,
    inversion_probability: Entity,
    pulse_stages: [Entity; 7],
    pulses_mk2: [Entity; 4],
    volts: Entity,
    volts_note: Entity,
    volts_note_valid: Entity,
}

#[derive(Component, Debug)]
struct TuringMachineState {
    engine: TuringMachine,
    inversion_base: f32,
    write_mode: crate::WriteMode,
    engine_version: String,
    write_modulation: f32,
    change_modulation: f32,
    write_override: f32,
    previous_clock: bool,
    previous_reset: bool,
    previous_move: bool,
    pending: Option<PendingPublication>,
    ports: Ports,
}

#[derive(Debug, Clone, PartialEq)]
struct PendingPublication {
    outputs: StepOutputs,
    step: bool,
}

#[derive(Debug, Clone)]
struct ScaleSpec {
    intervals: Vec<u8>,
    root: u8,
    name: Option<String>,
}

#[derive(Debug, Clone)]
struct ConfigCandidate {
    inversion_probability: f32,
    volts_weights: [f32; 5],
    write_mode: crate::WriteMode,
    engine_version: String,
    legacy_write_probability: Option<f32>,
    length: usize,
    length_position: usize,
    scale: ScaleSpec,
    root: u8,
    note_min: u8,
    note_max: u8,
    note_range_parameter: Option<&'static str>,
    scale_output_scale: ScaleSpec,
    scale_output_root: u8,
    inversion_changed: bool,
    write_mode_changed: bool,
    length_changed: bool,
    length_position_changed: bool,
    scale_changed: bool,
    root_changed: bool,
    note_range_changed: bool,
    scale_output_scale_changed: bool,
    scale_output_root_changed: bool,
    volts_weights_changed: bool,
}

impl ConfigCandidate {
    fn defaults() -> Self {
        Self {
            inversion_probability: DEFAULT_INVERSION_PROBABILITY,
            volts_weights: [1.0; 5],
            write_mode: crate::WriteMode::Normal,
            engine_version: ENGINE_VERSION.to_owned(),
            legacy_write_probability: None,
            length: DEFAULT_LENGTH,
            length_position: DEFAULT_LENGTH_POSITION,
            scale: chromatic_scale_spec(),
            root: DEFAULT_ROOT,
            note_min: DEFAULT_NOTE_MIN,
            note_max: DEFAULT_NOTE_MAX,
            note_range_parameter: None,
            scale_output_scale: chromatic_scale_spec(),
            scale_output_root: DEFAULT_ROOT,
            inversion_changed: false,
            write_mode_changed: false,
            length_changed: false,
            length_position_changed: false,
            scale_changed: false,
            root_changed: false,
            note_range_changed: false,
            scale_output_scale_changed: false,
            scale_output_root_changed: false,
            volts_weights_changed: false,
        }
    }

    fn from_state(state: &TuringMachineState) -> Self {
        Self {
            inversion_probability: state.inversion_base,
            write_mode: state.write_mode,
            engine_version: state.engine_version.clone(),
            volts_weights: state.engine.volts_weights(),
            legacy_write_probability: None,
            length: state.engine.current_length(),
            length_position: state.engine.length_position(),
            scale: scale_spec_from_engine(state.engine.scale(), state.engine.root()),
            root: state.engine.root(),
            note_min: *state.engine.note_range().start(),
            note_max: *state.engine.note_range().end(),
            note_range_parameter: None,
            scale_output_scale: scale_spec_from_engine(
                state.engine.scale_output_scale(),
                state.engine.scale_output_root(),
            ),
            scale_output_root: state.engine.scale_output_root(),
            inversion_changed: false,
            write_mode_changed: false,
            length_changed: false,
            length_position_changed: false,
            scale_changed: false,
            root_changed: false,
            note_range_changed: false,
            scale_output_scale_changed: false,
            scale_output_root_changed: false,
            volts_weights_changed: false,
        }
    }
}

impl OxurackModule for TuringMachineModule {
    const KIND: &'static str = "turing_machine";
    const DISPLAY_NAME: &'static str = "Turing Machine";
    const DESCRIPTION: &'static str =
        "A seeded, sample-driven Turing Machine with scalar ECS ports.";

    fn port_schema() -> &'static [PortSchema] {
        static PORTS: [PortSchema; 51] = [
            PortSchema {
                name: "clock",
                direction: PortDirection::Input,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Master clock rising edge.",
            },
            PortSchema {
                name: "write_modulation",
                direction: PortDirection::Input,
                value_kind: ValueKind::Bipolar,
                merge_policy: MergePolicy::Sum,
                description: "Held bipolar write-probability modulation.",
            },
            PortSchema {
                name: "change_modulation",
                direction: PortDirection::Input,
                value_kind: ValueKind::Bipolar,
                merge_policy: MergePolicy::Sum,
                description: "Held bipolar inversion-probability modulation.",
            },
            PortSchema {
                name: "write_override",
                direction: PortDirection::Input,
                value_kind: ValueKind::Bipolar,
                merge_policy: MergePolicy::Reject,
                description: "Clocked force-zero/force-one override; neutral in between.",
            },
            PortSchema {
                name: "reset",
                direction: PortDirection::Input,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Reset rising edge.",
            },
            PortSchema {
                name: "move",
                direction: PortDirection::Input,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Move-step rising edge.",
            },
            PortSchema {
                name: "step",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "One-sample delayed step event.",
            },
            PortSchema {
                name: "note",
                direction: PortDirection::Output,
                value_kind: ValueKind::Raw,
                merge_policy: MergePolicy::Reject,
                description: "Quantized note, or zero when invalid.",
            },
            PortSchema {
                name: "note_valid",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Whether note is present.",
            },
            PortSchema {
                name: "velocity",
                direction: PortDirection::Output,
                value_kind: ValueKind::Raw,
                merge_policy: MergePolicy::Reject,
                description: "Velocity, or zero when invalid.",
            },
            PortSchema {
                name: "velocity_valid",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Whether velocity is present.",
            },
            PortSchema {
                name: "gate",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Current step gate.",
            },
            PortSchema {
                name: "scale_note",
                direction: PortDirection::Output,
                value_kind: ValueKind::Raw,
                merge_policy: MergePolicy::Reject,
                description: "Secondary quantized note, or zero when invalid.",
            },
            PortSchema {
                name: "scale_note_valid",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Whether scale_note is present.",
            },
            PortSchema {
                name: "pulse_1",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Adjacent-bit pulse 1.",
            },
            PortSchema {
                name: "pulse_2",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Adjacent-bit pulse 2.",
            },
            PortSchema {
                name: "pulse_3",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Adjacent-bit pulse 3.",
            },
            PortSchema {
                name: "pulse_4",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Adjacent-bit pulse 4.",
            },
            PortSchema {
                name: "pulse_5",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Adjacent-bit pulse 5.",
            },
            PortSchema {
                name: "pulse_6",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Adjacent-bit pulse 6.",
            },
            PortSchema {
                name: "gate_1",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Shift-register gate 1.",
            },
            PortSchema {
                name: "gate_2",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Shift-register gate 2.",
            },
            PortSchema {
                name: "gate_3",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Shift-register gate 3.",
            },
            PortSchema {
                name: "gate_4",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Shift-register gate 4.",
            },
            PortSchema {
                name: "gate_5",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Shift-register gate 5.",
            },
            PortSchema {
                name: "gate_6",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Shift-register gate 6.",
            },
            PortSchema {
                name: "gate_7",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Shift-register gate 7.",
            },
            PortSchema {
                name: "gate_8",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Shift-register gate 8.",
            },
            PortSchema {
                name: "div2",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Clock divided by two.",
            },
            PortSchema {
                name: "div4",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Clock divided by four.",
            },
            PortSchema {
                name: "noise_cc",
                direction: PortDirection::Output,
                value_kind: ValueKind::Raw,
                merge_policy: MergePolicy::Reject,
                description: "Noise controller value.",
            },
            PortSchema {
                name: "register_bits",
                direction: PortDirection::Output,
                value_kind: ValueKind::Raw,
                merge_policy: MergePolicy::Reject,
                description: "Raw shift-register bits.",
            },
            PortSchema {
                name: "length",
                direction: PortDirection::Output,
                value_kind: ValueKind::Raw,
                merge_policy: MergePolicy::Reject,
                description: "Active loop length.",
            },
            PortSchema {
                name: "write_probability",
                direction: PortDirection::Output,
                value_kind: ValueKind::Float,
                merge_policy: MergePolicy::Reject,
                description: "Effective write probability.",
            },
            PortSchema {
                name: "dac_byte",
                direction: PortDirection::Output,
                value_kind: ValueKind::Raw,
                merge_policy: MergePolicy::Reject,
                description: "Fixed low-byte main DAC readout.",
            },
            PortSchema {
                name: "main_cv",
                direction: PortDirection::Output,
                value_kind: ValueKind::Float,
                merge_policy: MergePolicy::Reject,
                description: "Normalized software main readout.",
            },
            PortSchema {
                name: "inversion_probability",
                direction: PortDirection::Output,
                value_kind: ValueKind::Float,
                merge_policy: MergePolicy::Reject,
                description: "Effective inversion probability after CV.",
            },
            PortSchema {
                name: "pulse_stage_1",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Clock-masked Pulses stage 1 (newest register bit).",
            },
            PortSchema {
                name: "pulse_stage_2",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Clock-masked Pulses stage 2.",
            },
            PortSchema {
                name: "pulse_stage_3",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Clock-masked Pulses stage 3.",
            },
            PortSchema {
                name: "pulse_stage_4",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Clock-masked Pulses stage 4.",
            },
            PortSchema {
                name: "pulse_stage_5",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Clock-masked Pulses stage 5.",
            },
            PortSchema {
                name: "pulse_stage_6",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Clock-masked Pulses stage 6.",
            },
            PortSchema {
                name: "pulse_stage_7",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Clock-masked Pulses stage 7.",
            },
            PortSchema {
                name: "pulse_1_2",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Clock-masked Pulses stages 1 AND 2.",
            },
            PortSchema {
                name: "pulse_2_4",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Clock-masked Pulses stages 2 AND 4.",
            },
            PortSchema {
                name: "pulse_4_7",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Clock-masked Pulses stages 4 AND 7.",
            },
            PortSchema {
                name: "pulse_1_2_4_7",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Clock-masked Pulses stages 1, 2, 4, and 7 ANDed.",
            },
            PortSchema {
                name: "volts",
                direction: PortDirection::Output,
                value_kind: ValueKind::Float,
                merge_policy: MergePolicy::Reject,
                description: "Five-stage weighted software control readout; not a voltage.",
            },
            PortSchema {
                name: "volts_note",
                direction: PortDirection::Output,
                value_kind: ValueKind::Raw,
                merge_policy: MergePolicy::Reject,
                description: "Main-quantizer note derived from the software Volts readout.",
            },
            PortSchema {
                name: "volts_note_valid",
                direction: PortDirection::Output,
                value_kind: ValueKind::Gate,
                merge_policy: MergePolicy::Reject,
                description: "Whether volts_note is present.",
            },
        ];
        &PORTS
    }

    fn parameter_schema() -> &'static [ParameterSchema] {
        static PARAMETERS: OnceLock<Vec<ParameterSchema>> = OnceLock::new();
        PARAMETERS
            .get_or_init(|| {
                vec![
                    ParameterSchema {
                        name: "inversion_probability",
                        description: "Configured inversion probability q.",
                        default: ParameterValue::Float(DEFAULT_INVERSION_PROBABILITY),
                    },
                    ParameterSchema {
                        name: "write_mode",
                        description: "Clocked incoming-bit mode.",
                        default: ParameterValue::String("normal".into()),
                    },
                    ParameterSchema {
                        name: "engine_version",
                        description: "Turing Machine behavior version.",
                        default: ParameterValue::String(ENGINE_VERSION.into()),
                    },
                    ParameterSchema {
                        name: "length",
                        description: "Exact loop length.",
                        default: ParameterValue::Int(DEFAULT_LENGTH as i64),
                    },
                    ParameterSchema {
                        name: "length_position",
                        description: "Loop selector position.",
                        default: ParameterValue::Int(DEFAULT_LENGTH_POSITION as i64),
                    },
                    ParameterSchema {
                        name: "scale",
                        description: "Main quantizer scale.",
                        default: ParameterValue::Scale(core_chromatic()),
                    },
                    ParameterSchema {
                        name: "root",
                        description: "Main quantizer root.",
                        default: ParameterValue::Int(i64::from(DEFAULT_ROOT)),
                    },
                    ParameterSchema {
                        name: "note_min",
                        description: "Minimum main note.",
                        default: ParameterValue::Int(i64::from(DEFAULT_NOTE_MIN)),
                    },
                    ParameterSchema {
                        name: "note_max",
                        description: "Maximum main note.",
                        default: ParameterValue::Int(i64::from(DEFAULT_NOTE_MAX)),
                    },
                    ParameterSchema {
                        name: "scale_output_scale",
                        description: "Secondary quantizer scale.",
                        default: ParameterValue::Scale(core_chromatic()),
                    },
                    ParameterSchema {
                        name: "scale_output_root",
                        description: "Secondary quantizer root.",
                        default: ParameterValue::Int(i64::from(DEFAULT_ROOT)),
                    },
                    ParameterSchema {
                        name: "volts_weight_1",
                        description: "Software Volts stage 1 weight, 0.0..=1.0.",
                        default: ParameterValue::Float(1.0),
                    },
                    ParameterSchema {
                        name: "volts_weight_2",
                        description: "Software Volts stage 2 weight, 0.0..=1.0.",
                        default: ParameterValue::Float(1.0),
                    },
                    ParameterSchema {
                        name: "volts_weight_3",
                        description: "Software Volts stage 3 weight, 0.0..=1.0.",
                        default: ParameterValue::Float(1.0),
                    },
                    ParameterSchema {
                        name: "volts_weight_4",
                        description: "Software Volts stage 4 weight, 0.0..=1.0.",
                        default: ParameterValue::Float(1.0),
                    },
                    ParameterSchema {
                        name: "volts_weight_5",
                        description: "Software Volts stage 5 weight, 0.0..=1.0.",
                        default: ParameterValue::Float(1.0),
                    },
                ]
            })
            .as_slice()
    }

    fn spawn(
        world: &mut World,
        instance_name: &str,
        parameters: &HashMap<String, ParameterValue>,
    ) -> Result<Entity, CoreError> {
        let context = ModuleSpawnContext::new(0, instance_name);
        Self::spawn_with_context(world, &context, parameters)
    }

    fn spawn_with_context(
        world: &mut World,
        context: &ModuleSpawnContext<'_>,
        parameters: &HashMap<String, ParameterValue>,
    ) -> Result<Entity, CoreError> {
        let candidate = decode_spawn_parameters(context.instance_name(), parameters)?;
        let mut engine = TuringMachine::with_seed(context.instance_seed());
        apply_candidate(&mut engine, &candidate, context.instance_name())?;

        let module = spawn_module_entity(world, Self::KIND, context.instance_name());
        let ports = spawn_ports(world, module);
        publish_initial_outputs(world, ports, &engine.read_outputs(false));
        world.entity_mut(module).insert(TuringMachineState {
            engine,
            inversion_base: candidate.inversion_probability,
            write_mode: candidate.write_mode,
            engine_version: candidate.engine_version,
            write_modulation: 0.0,
            change_modulation: 0.0,
            write_override: 0.0,
            previous_clock: false,
            previous_reset: false,
            previous_move: false,
            pending: None,
            ports,
        });
        Ok(module)
    }

    fn register_systems(app: &mut App, schedule: InternedScheduleLabel) {
        app.add_systems(
            schedule,
            (
                produce_turing_machine_outputs.in_set(TickPhase::Produce),
                consume_turing_machine_inputs.in_set(TickPhase::Consume),
            )
                .chain(),
        );
    }

    fn parameter_setters() -> &'static [(&'static str, oxurack_core::ParameterSetter)] {
        static SETTERS: [(&str, oxurack_core::ParameterSetter); 17] = [
            ("inversion_probability", set_inversion_probability),
            ("write_mode", set_write_mode),
            ("engine_version", set_engine_version),
            ("length", set_length),
            ("length_position", set_length_position),
            ("scale", set_scale),
            ("root", set_root),
            ("note_min", set_note_min),
            ("note_max", set_note_max),
            ("scale_output_scale", set_scale_output_scale),
            ("scale_output_root", set_scale_output_root),
            ("volts_weight_1", set_volts_weight_1),
            ("volts_weight_2", set_volts_weight_2),
            ("volts_weight_3", set_volts_weight_3),
            ("volts_weight_4", set_volts_weight_4),
            ("volts_weight_5", set_volts_weight_5),
            ("write_probability", set_write_probability),
        ];
        &SETTERS
    }

    fn parameter_getters() -> &'static [(&'static str, oxurack_core::ParameterGetter)] {
        static GETTERS: [(&str, oxurack_core::ParameterGetter); 17] = [
            ("inversion_probability", get_inversion_probability),
            ("write_mode", get_write_mode),
            ("engine_version", get_engine_version),
            ("length", get_length),
            ("length_position", get_length_position),
            ("scale", get_scale),
            ("root", get_root),
            ("note_min", get_note_min),
            ("note_max", get_note_max),
            ("scale_output_scale", get_scale_output_scale),
            ("scale_output_root", get_scale_output_root),
            ("volts_weight_1", get_volts_weight_1),
            ("volts_weight_2", get_volts_weight_2),
            ("volts_weight_3", get_volts_weight_3),
            ("volts_weight_4", get_volts_weight_4),
            ("volts_weight_5", get_volts_weight_5),
            ("write_probability", get_write_probability),
        ];
        &GETTERS
    }
}

fn spawn_ports(world: &mut World, module: Entity) -> Ports {
    let clock = spawn_input(world, module, "clock", ValueKind::Gate, MergePolicy::Reject);
    let write_modulation = spawn_input(
        world,
        module,
        "write_modulation",
        ValueKind::Bipolar,
        MergePolicy::Sum,
    );
    let change_modulation = spawn_input(
        world,
        module,
        "change_modulation",
        ValueKind::Bipolar,
        MergePolicy::Sum,
    );
    let write_override = spawn_input(
        world,
        module,
        "write_override",
        ValueKind::Bipolar,
        MergePolicy::Reject,
    );
    let reset = spawn_input(world, module, "reset", ValueKind::Gate, MergePolicy::Reject);
    let move_step = spawn_input(world, module, "move", ValueKind::Gate, MergePolicy::Reject);
    let step = spawn_output(world, module, "step", ValueKind::Gate);
    let note = spawn_output(world, module, "note", ValueKind::Raw);
    let note_valid = spawn_output(world, module, "note_valid", ValueKind::Gate);
    let velocity = spawn_output(world, module, "velocity", ValueKind::Raw);
    let velocity_valid = spawn_output(world, module, "velocity_valid", ValueKind::Gate);
    let gate = spawn_output(world, module, "gate", ValueKind::Gate);
    let scale_note = spawn_output(world, module, "scale_note", ValueKind::Raw);
    let scale_note_valid = spawn_output(world, module, "scale_note_valid", ValueKind::Gate);
    let pulses = std::array::from_fn(|index| {
        spawn_output(world, module, PULSE_NAMES[index], ValueKind::Gate)
    });
    let gates = std::array::from_fn(|index| {
        spawn_output(world, module, GATE_NAMES[index], ValueKind::Gate)
    });
    let div2 = spawn_output(world, module, "div2", ValueKind::Gate);
    let div4 = spawn_output(world, module, "div4", ValueKind::Gate);
    let noise_cc = spawn_output(world, module, "noise_cc", ValueKind::Raw);
    let register_bits = spawn_output(world, module, "register_bits", ValueKind::Raw);
    let length = spawn_output(world, module, "length", ValueKind::Raw);
    let write_probability = spawn_output(world, module, "write_probability", ValueKind::Float);
    let dac_byte = spawn_output(world, module, "dac_byte", ValueKind::Raw);
    let main_cv = spawn_output(world, module, "main_cv", ValueKind::Float);
    let inversion_probability =
        spawn_output(world, module, "inversion_probability", ValueKind::Float);
    let pulse_stages = std::array::from_fn(|index| {
        spawn_output(world, module, PULSE_STAGE_NAMES[index], ValueKind::Gate)
    });
    let pulses_mk2 = std::array::from_fn(|index| {
        spawn_output(world, module, MK2_PULSE_NAMES[index], ValueKind::Gate)
    });
    let volts = spawn_output(world, module, "volts", ValueKind::Float);
    let volts_note = spawn_output(world, module, "volts_note", ValueKind::Raw);
    let volts_note_valid = spawn_output(world, module, "volts_note_valid", ValueKind::Gate);
    Ports {
        clock,
        write_modulation,
        change_modulation,
        write_override,
        reset,
        move_step,
        step,
        note,
        note_valid,
        velocity,
        velocity_valid,
        gate,
        scale_note,
        scale_note_valid,
        pulses,
        gates,
        div2,
        div4,
        noise_cc,
        register_bits,
        length,
        write_probability,
        dac_byte,
        main_cv,
        inversion_probability,
        pulse_stages,
        pulses_mk2,
        volts,
        volts_note,
        volts_note_valid,
    }
}

fn spawn_input(
    world: &mut World,
    module: Entity,
    name: &str,
    kind: ValueKind,
    merge: MergePolicy,
) -> Entity {
    spawn_port_on_module(world, module, name, PortDirection::Input, kind, merge)
}

fn spawn_output(world: &mut World, module: Entity, name: &str, kind: ValueKind) -> Entity {
    spawn_port_on_module(
        world,
        module,
        name,
        PortDirection::Output,
        kind,
        MergePolicy::Reject,
    )
}

fn produce_turing_machine_outputs(
    mut states: Query<&mut TuringMachineState>,
    mut values: Query<&mut CurrentValue>,
) {
    for mut state in &mut states {
        let Some(pending) = state.pending.take() else {
            set_value(&mut values, state.ports.step, Value::Gate(false));
            continue;
        };
        publish_step(&mut values, state.ports, &pending.outputs, pending.step);
    }
}

fn consume_turing_machine_inputs(
    mut states: Query<&mut TuringMachineState>,
    values: Query<&CurrentValue>,
) {
    for mut state in &mut states {
        let clock = gate_value(&values, state.ports.clock);
        let reset = gate_value(&values, state.ports.reset);
        let move_step = gate_value(&values, state.ports.move_step);
        let sampled_modulation = bipolar_value(&values, state.ports.write_modulation);
        let modulation = if sampled_modulation.is_finite() {
            sampled_modulation.clamp(-1.0, 1.0)
        } else {
            state.write_modulation
        };
        let sampled_change = bipolar_value(&values, state.ports.change_modulation);
        let change = if sampled_change.is_finite() {
            sampled_change.clamp(-1.0, 1.0)
        } else {
            state.change_modulation
        };
        let sampled_override = bipolar_value(&values, state.ports.write_override);
        let write_override = if sampled_override.is_finite() {
            sampled_override.clamp(-1.0, 1.0)
        } else {
            state.write_override
        };

        let clock_edge = clock && !state.previous_clock;
        let reset_edge = reset && !state.previous_reset;
        let move_edge = move_step && !state.previous_move;
        state.previous_clock = clock;
        state.previous_reset = reset;
        state.previous_move = move_step;

        state.write_modulation = modulation;
        state.change_modulation = change;
        state.write_override = write_override;
        reconcile_controls(&mut state);

        let mut step = false;
        if reset_edge {
            state.engine.reset();
            step = true;
        } else if move_edge {
            state.engine.move_step();
            step = true;
        } else if clock_edge {
            state.engine.tick();
            step = true;
        }
        let outputs = state.engine.read_outputs(clock);
        state.pending = Some(PendingPublication { outputs, step });
    }
}

fn reconcile_controls(state: &mut TuringMachineState) {
    let q = (state.inversion_base + state.change_modulation - 0.5 * state.write_modulation)
        .clamp(0.0, 1.0);
    state.engine.set_inversion_probability(q);
    let mode = if state.write_override <= -0.5 {
        crate::WriteMode::ForceZero
    } else if state.write_override >= 0.5 {
        crate::WriteMode::ForceOne
    } else {
        state.write_mode
    };
    state.engine.set_write_mode(mode);
}

fn publish_step(
    values: &mut Query<&mut CurrentValue>,
    ports: Ports,
    outputs: &StepOutputs,
    step: bool,
) {
    set_value(values, ports.step, Value::Gate(step));
    set_optional_value(values, ports.note, ports.note_valid, outputs.note);
    set_optional_value(
        values,
        ports.velocity,
        ports.velocity_valid,
        outputs.velocity,
    );
    set_value(values, ports.gate, Value::Gate(outputs.gate));
    set_optional_value(
        values,
        ports.scale_note,
        ports.scale_note_valid,
        outputs.scale_note,
    );
    for (port, value) in ports.pulses.into_iter().zip(outputs.pulses) {
        set_value(values, port, Value::Gate(value));
    }
    for (port, value) in ports.gates.into_iter().zip(outputs.gates) {
        set_value(values, port, Value::Gate(value));
    }
    set_value(values, ports.div2, Value::Gate(outputs.div2));
    set_value(values, ports.div4, Value::Gate(outputs.div4));
    set_value(
        values,
        ports.noise_cc,
        Value::Raw(u16::from(outputs.noise_cc)),
    );
    set_value(
        values,
        ports.register_bits,
        Value::Raw(outputs.register_bits),
    );
    let length = u16::try_from(outputs.length).expect("engine loop lengths fit in Raw");
    set_value(values, ports.length, Value::Raw(length));
    set_value(
        values,
        ports.write_probability,
        Value::Float(outputs.write_probability),
    );
    set_value(
        values,
        ports.dac_byte,
        Value::Raw(u16::from(outputs.dac_byte)),
    );
    set_value(values, ports.main_cv, Value::Float(outputs.main_cv));
    set_value(
        values,
        ports.inversion_probability,
        Value::Float(outputs.inversion_probability),
    );
    for (port, value) in ports
        .pulse_stages
        .into_iter()
        .zip(outputs.pulses_mk2.stages)
    {
        set_value(values, port, Value::Gate(value));
    }
    for (port, value) in ports.pulses_mk2.into_iter().zip([
        outputs.pulses_mk2.pulse_1_2,
        outputs.pulses_mk2.pulse_2_4,
        outputs.pulses_mk2.pulse_4_7,
        outputs.pulses_mk2.pulse_1_2_4_7,
    ]) {
        set_value(values, port, Value::Gate(value));
    }
    set_value(values, ports.volts, Value::Float(outputs.volts));
    set_optional_value(
        values,
        ports.volts_note,
        ports.volts_note_valid,
        outputs.volts_note,
    );
}

fn publish_initial_outputs(world: &mut World, ports: Ports, outputs: &StepOutputs) {
    let mut set = |port, value| {
        world
            .get_mut::<CurrentValue>(port)
            .expect("spawned output port")
            .0 = value;
    };
    set(ports.step, Value::Gate(false));
    set(
        ports.note,
        Value::Raw(u16::from(outputs.note.unwrap_or_default())),
    );
    set(ports.note_valid, Value::Gate(outputs.note.is_some()));
    set(
        ports.velocity,
        Value::Raw(u16::from(outputs.velocity.unwrap_or_default())),
    );
    set(
        ports.velocity_valid,
        Value::Gate(outputs.velocity.is_some()),
    );
    set(ports.gate, Value::Gate(outputs.gate));
    set(
        ports.scale_note,
        Value::Raw(u16::from(outputs.scale_note.unwrap_or_default())),
    );
    set(
        ports.scale_note_valid,
        Value::Gate(outputs.scale_note.is_some()),
    );
    for (port, value) in ports.pulses.into_iter().zip(outputs.pulses) {
        set(port, Value::Gate(value));
    }
    for (port, value) in ports.gates.into_iter().zip(outputs.gates) {
        set(port, Value::Gate(value));
    }
    set(ports.div2, Value::Gate(outputs.div2));
    set(ports.div4, Value::Gate(outputs.div4));
    set(ports.noise_cc, Value::Raw(u16::from(outputs.noise_cc)));
    set(ports.register_bits, Value::Raw(outputs.register_bits));
    set(ports.length, Value::Raw(outputs.length as u16));
    set(
        ports.write_probability,
        Value::Float(outputs.write_probability),
    );
    set(ports.dac_byte, Value::Raw(u16::from(outputs.dac_byte)));
    set(ports.main_cv, Value::Float(outputs.main_cv));
    set(
        ports.inversion_probability,
        Value::Float(outputs.inversion_probability),
    );
    for (port, value) in ports
        .pulse_stages
        .into_iter()
        .zip(outputs.pulses_mk2.stages)
    {
        set(port, Value::Gate(value));
    }
    for (port, value) in ports.pulses_mk2.into_iter().zip([
        outputs.pulses_mk2.pulse_1_2,
        outputs.pulses_mk2.pulse_2_4,
        outputs.pulses_mk2.pulse_4_7,
        outputs.pulses_mk2.pulse_1_2_4_7,
    ]) {
        set(port, Value::Gate(value));
    }
    set(ports.volts, Value::Float(outputs.volts));
    let (volts_note, volts_note_valid) = optional_output(outputs.volts_note);
    set(ports.volts_note, volts_note);
    set(ports.volts_note_valid, volts_note_valid);
}

fn set_optional_value(
    values: &mut Query<&mut CurrentValue>,
    value_port: Entity,
    valid_port: Entity,
    value: Option<u8>,
) {
    let (raw, valid) = optional_output(value);
    set_value(values, value_port, raw);
    set_value(values, valid_port, valid);
}

fn optional_output(value: Option<u8>) -> (Value, Value) {
    match value {
        Some(value) => (Value::Raw(u16::from(value)), Value::Gate(true)),
        None => (Value::Raw(0), Value::Gate(false)),
    }
}

fn set_value(values: &mut Query<&mut CurrentValue>, port: Entity, value: Value) {
    values
        .get_mut(port)
        .expect("TuringMachineState port must have CurrentValue")
        .0 = value;
}

fn gate_value(values: &Query<&CurrentValue>, port: Entity) -> bool {
    match values
        .get(port)
        .expect("TuringMachineState input must exist")
        .0
    {
        Value::Gate(value) => value,
        value => panic!("TuringMachineState gate input has unexpected value {value:?}"),
    }
}

fn bipolar_value(values: &Query<&CurrentValue>, port: Entity) -> f32 {
    match values
        .get(port)
        .expect("TuringMachineState modulation input must exist")
        .0
    {
        Value::Bipolar(value) => value,
        value => panic!("TuringMachineState modulation input has unexpected value {value:?}"),
    }
}

fn core_chromatic() -> oxurack_core::Scale {
    oxurack_core::Scale::chromatic(DEFAULT_ROOT)
}

fn chromatic_scale_spec() -> ScaleSpec {
    ScaleSpec {
        intervals: vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        root: DEFAULT_ROOT,
        name: Some("Chromatic".to_owned()),
    }
}

fn scale_spec_from_engine(scale: &EngineScale, root: u8) -> ScaleSpec {
    ScaleSpec {
        intervals: scale.intervals().to_vec(),
        root,
        name: Some(scale.name().to_owned()),
    }
}

fn engine_scale(spec: &ScaleSpec) -> EngineScale {
    EngineScale::new(
        spec.intervals.clone(),
        spec.name.clone().unwrap_or_else(|| "Custom".to_owned()),
    )
}

fn decode_spawn_parameters(
    instance_name: &str,
    parameters: &HashMap<String, ParameterValue>,
) -> Result<ConfigCandidate, CoreError> {
    if let Some(key) = parameters
        .keys()
        .filter(|key| {
            !PARAMETER_NAMES.contains(&key.as_str()) && key.as_str() != "write_probability"
        })
        .min()
    {
        return Err(CoreError::UnknownParameter {
            module: instance_name.to_owned(),
            param: key.clone(),
        });
    }

    let mut candidate = ConfigCandidate::defaults();
    if !parameters.contains_key("engine_version") {
        return Err(invalid_parameter(
            instance_name,
            "engine_version",
            "required; expected String(\"mk2-v1\")",
        ));
    }
    let has_q = parameters.contains_key("inversion_probability");
    let has_p = parameters.contains_key("write_probability");
    if has_q && has_p {
        return Err(invalid_parameter(
            instance_name,
            "write_probability",
            "ambiguous with inversion_probability",
        ));
    }
    let mut ordered_parameters: Vec<_> = parameters.iter().collect();
    ordered_parameters.sort_by_key(|(parameter, _)| match parameter.as_str() {
        "note_min" => (0_u8, parameter.as_str()),
        "note_max" => (1_u8, parameter.as_str()),
        _ => (2_u8, parameter.as_str()),
    });
    for (parameter, value) in ordered_parameters {
        if PARAMETER_NAMES.contains(&parameter.as_str()) || parameter == "write_probability" {
            decode_into_candidate(instance_name, parameter, value, &mut candidate)?;
        }
    }
    if has_p {
        candidate.inversion_changed = true;
    }
    validate_candidate(instance_name, &candidate)?;
    Ok(candidate)
}

fn decode_into_candidate(
    instance_name: &str,
    parameter: &str,
    value: &ParameterValue,
    candidate: &mut ConfigCandidate,
) -> Result<(), CoreError> {
    match parameter {
        "inversion_probability" => {
            candidate.inversion_probability = decode_float(instance_name, parameter, value)?;
            candidate.inversion_changed = true;
        }
        "write_mode" => {
            candidate.write_mode = decode_write_mode(instance_name, parameter, value)?;
            candidate.write_mode_changed = true;
        }
        "engine_version" => {
            candidate.engine_version = decode_string(instance_name, parameter, value)?;
        }
        "write_probability" => {
            let p = decode_float(instance_name, parameter, value)?;
            if !p.is_finite() || !(0.0..=1.0).contains(&p) {
                return Err(invalid_parameter(
                    instance_name,
                    parameter,
                    "must be finite and in 0.0..=1.0",
                ));
            }
            candidate.legacy_write_probability = Some(p);
            candidate.inversion_probability = (1.0 - p.clamp(0.0, 1.0)) / 2.0;
            candidate.inversion_changed = true;
        }
        "length" => {
            candidate.length = decode_length(instance_name, parameter, value)?;
            candidate.length_changed = true;
        }
        "length_position" => {
            candidate.length_position = decode_position(instance_name, parameter, value)?;
            candidate.length_position_changed = true;
        }
        "scale" => {
            candidate.scale = decode_scale(instance_name, parameter, value)?;
            candidate.scale_changed = true;
        }
        "root" => {
            candidate.root = decode_root(instance_name, parameter, value)?;
            candidate.root_changed = true;
        }
        "note_min" => {
            candidate.note_min = decode_note(instance_name, parameter, value)?;
            candidate.note_range_changed = true;
            candidate.note_range_parameter = Some("note_min");
        }
        "note_max" => {
            candidate.note_max = decode_note(instance_name, parameter, value)?;
            candidate.note_range_changed = true;
            candidate.note_range_parameter = Some("note_max");
        }
        "scale_output_scale" => {
            candidate.scale_output_scale = decode_scale(instance_name, parameter, value)?;
            candidate.scale_output_scale_changed = true;
        }
        "scale_output_root" => {
            candidate.scale_output_root = decode_root(instance_name, parameter, value)?;
            candidate.scale_output_root_changed = true;
        }
        "volts_weight_1" | "volts_weight_2" | "volts_weight_3" | "volts_weight_4"
        | "volts_weight_5" => {
            let index = parameter.as_bytes()[parameter.len() - 1] as usize - b'1' as usize;
            let weight = decode_float(instance_name, parameter, value)?;
            if !weight.is_finite() {
                return Err(invalid_parameter(
                    instance_name,
                    parameter,
                    "must be finite",
                ));
            }
            if !(0.0..=1.0).contains(&weight) {
                return Err(invalid_parameter(
                    instance_name,
                    parameter,
                    "must be in 0.0..=1.0",
                ));
            }
            candidate.volts_weights[index] = weight;
            candidate.volts_weights_changed = true;
        }
        _ => {
            return Err(CoreError::UnknownParameter {
                module: instance_name.to_owned(),
                param: parameter.to_owned(),
            });
        }
    }
    Ok(())
}

fn validate_candidate(instance_name: &str, candidate: &ConfigCandidate) -> Result<(), CoreError> {
    for (index, weight) in candidate.volts_weights.iter().copied().enumerate() {
        if !weight.is_finite() {
            return Err(invalid_parameter(
                instance_name,
                VOLTS_WEIGHT_NAMES[index],
                "must be finite",
            ));
        }
        if !(0.0..=1.0).contains(&weight) {
            return Err(invalid_parameter(
                instance_name,
                VOLTS_WEIGHT_NAMES[index],
                "must be in 0.0..=1.0",
            ));
        }
    }
    if !candidate.inversion_probability.is_finite()
        || !(0.0..=1.0).contains(&candidate.inversion_probability)
    {
        return Err(invalid_parameter(
            instance_name,
            "inversion_probability",
            "must be finite and in 0.0..=1.0",
        ));
    }
    if candidate.engine_version != ENGINE_VERSION {
        return Err(invalid_parameter(
            instance_name,
            "engine_version",
            "unsupported Turing Machine version",
        ));
    }
    if !crate::LengthSelector::MK2_LENGTHS.contains(&candidate.length) {
        return Err(invalid_parameter(
            instance_name,
            "length",
            "must be one of 2, 3, 4, 5, 6, 8, 12, or 16",
        ));
    }
    if candidate.length_position > 7 {
        return Err(invalid_parameter(
            instance_name,
            "length_position",
            "must be in 0..=7",
        ));
    }
    if candidate.length_changed
        && candidate.length_position_changed
        && crate::LengthSelector::MK2_LENGTHS[candidate.length_position] != candidate.length
    {
        return Err(invalid_parameter(
            instance_name,
            "length_position",
            "must agree with length",
        ));
    }
    if candidate.note_min > candidate.note_max {
        return Err(invalid_parameter(
            instance_name,
            candidate.note_range_parameter.unwrap_or("note_min"),
            "must not be greater than note_max",
        ));
    }
    validate_scale_spec(instance_name, "scale", &candidate.scale)?;
    validate_scale_spec(
        instance_name,
        "scale_output_scale",
        &candidate.scale_output_scale,
    )?;
    if candidate.root > 11 {
        return Err(invalid_parameter(
            instance_name,
            "root",
            "must be in 0..=11",
        ));
    }
    if candidate.scale_output_root > 11 {
        return Err(invalid_parameter(
            instance_name,
            "scale_output_root",
            "must be in 0..=11",
        ));
    }
    let main_root = effective_main_root(candidate);
    crate::Quantizer::try_new(
        engine_scale(&candidate.scale),
        main_root,
        candidate.note_min..=candidate.note_max,
    )
    .map_err(|error| {
        let parameter = candidate
            .note_range_parameter
            .unwrap_or(if candidate.root_changed {
                "root"
            } else if candidate.scale_changed {
                "scale"
            } else {
                "note_min"
            });
        invalid_parameter(instance_name, parameter, error.to_string())
    })?;

    let scale_output_root = effective_scale_output_root(candidate);
    crate::Quantizer::try_new(
        engine_scale(&candidate.scale_output_scale),
        scale_output_root,
        DEFAULT_NOTE_MIN..=DEFAULT_NOTE_MAX,
    )
    .map_err(|error| {
        let parameter = if candidate.scale_output_root_changed {
            "scale_output_root"
        } else {
            "scale_output_scale"
        };
        invalid_parameter(instance_name, parameter, error.to_string())
    })?;
    Ok(())
}

fn effective_main_root(candidate: &ConfigCandidate) -> u8 {
    if candidate.root_changed {
        candidate.root
    } else if candidate.scale_changed {
        candidate.scale.root
    } else {
        candidate.root
    }
}

fn effective_scale_output_root(candidate: &ConfigCandidate) -> u8 {
    if candidate.scale_output_root_changed {
        candidate.scale_output_root
    } else if candidate.scale_output_scale_changed {
        candidate.scale_output_scale.root
    } else {
        candidate.scale_output_root
    }
}

fn validate_scale_spec(
    instance_name: &str,
    parameter: &str,
    scale: &ScaleSpec,
) -> Result<(), CoreError> {
    if scale.root > 11 {
        return Err(invalid_parameter(
            instance_name,
            parameter,
            "root must be in 0..=11",
        ));
    }
    if scale.intervals.is_empty() {
        return Err(invalid_parameter(
            instance_name,
            parameter,
            "intervals must not be empty",
        ));
    }
    if scale.intervals.iter().any(|&interval| interval >= 12) {
        return Err(invalid_parameter(
            instance_name,
            parameter,
            "intervals must be below 12",
        ));
    }
    if scale.intervals.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err(invalid_parameter(
            instance_name,
            parameter,
            "intervals must be strictly increasing and unique",
        ));
    }
    Ok(())
}

fn decode_float(
    instance_name: &str,
    parameter: &str,
    value: &ParameterValue,
) -> Result<f32, CoreError> {
    match value {
        ParameterValue::Float(value) => Ok(*value),
        _ => Err(invalid_parameter(
            instance_name,
            parameter,
            "expected Float",
        )),
    }
}

fn decode_string(
    instance_name: &str,
    parameter: &str,
    value: &ParameterValue,
) -> Result<String, CoreError> {
    match value {
        ParameterValue::String(value) => Ok(value.clone()),
        _ => Err(invalid_parameter(
            instance_name,
            parameter,
            "expected String",
        )),
    }
}

fn decode_write_mode(
    instance_name: &str,
    parameter: &str,
    value: &ParameterValue,
) -> Result<crate::WriteMode, CoreError> {
    match value {
        ParameterValue::String(mode) if mode == "normal" => Ok(crate::WriteMode::Normal),
        ParameterValue::String(mode) if mode == "force_zero" => Ok(crate::WriteMode::ForceZero),
        ParameterValue::String(mode) if mode == "force_one" => Ok(crate::WriteMode::ForceOne),
        ParameterValue::String(_) => Err(invalid_parameter(
            instance_name,
            parameter,
            "expected normal, force_zero, or force_one",
        )),
        _ => Err(invalid_parameter(
            instance_name,
            parameter,
            "expected String",
        )),
    }
}

fn decode_int(
    instance_name: &str,
    parameter: &str,
    value: &ParameterValue,
) -> Result<i64, CoreError> {
    match value {
        ParameterValue::Int(value) => Ok(*value),
        _ => Err(invalid_parameter(instance_name, parameter, "expected Int")),
    }
}

fn decode_length(
    instance_name: &str,
    parameter: &str,
    value: &ParameterValue,
) -> Result<usize, CoreError> {
    let value = decode_int(instance_name, parameter, value)?;
    let value = usize::try_from(value)
        .map_err(|_| invalid_parameter(instance_name, parameter, "must be a valid length"))?;
    if crate::LengthSelector::MK2_LENGTHS.contains(&value) {
        Ok(value)
    } else {
        Err(invalid_parameter(
            instance_name,
            parameter,
            "must be one of 2, 3, 4, 5, 6, 8, 12, or 16",
        ))
    }
}

fn decode_position(
    instance_name: &str,
    parameter: &str,
    value: &ParameterValue,
) -> Result<usize, CoreError> {
    let value = decode_int(instance_name, parameter, value)?;
    if (0..=7).contains(&value) {
        Ok(value as usize)
    } else {
        Err(invalid_parameter(
            instance_name,
            parameter,
            "must be in 0..=7",
        ))
    }
}

fn decode_root(
    instance_name: &str,
    parameter: &str,
    value: &ParameterValue,
) -> Result<u8, CoreError> {
    let value = decode_int(instance_name, parameter, value)?;
    if (0..=11).contains(&value) {
        Ok(value as u8)
    } else {
        Err(invalid_parameter(
            instance_name,
            parameter,
            "must be in 0..=11",
        ))
    }
}

fn decode_note(
    instance_name: &str,
    parameter: &str,
    value: &ParameterValue,
) -> Result<u8, CoreError> {
    let value = decode_int(instance_name, parameter, value)?;
    if (0..=127).contains(&value) {
        Ok(value as u8)
    } else {
        Err(invalid_parameter(
            instance_name,
            parameter,
            "must be in 0..=127",
        ))
    }
}

fn decode_scale(
    instance_name: &str,
    parameter: &str,
    value: &ParameterValue,
) -> Result<ScaleSpec, CoreError> {
    let scale = match value {
        ParameterValue::Scale(scale) => scale,
        _ => {
            return Err(invalid_parameter(
                instance_name,
                parameter,
                "expected Scale",
            ));
        }
    };
    let spec = ScaleSpec {
        intervals: scale.intervals.clone(),
        root: scale.root,
        name: scale.name.clone(),
    };
    validate_scale_spec(instance_name, parameter, &spec)?;
    Ok(spec)
}

fn set_parameter(
    world: &mut World,
    entity: Entity,
    parameter: &str,
    value: ParameterValue,
) -> Result<(), CoreError> {
    let instance_name = module_instance_name(world, entity)?;
    let mut candidate = {
        let state = world
            .get::<TuringMachineState>(entity)
            .ok_or_else(|| CoreError::UnknownModule(instance_name.clone()))?;
        ConfigCandidate::from_state(state)
    };
    decode_into_candidate(&instance_name, parameter, &value, &mut candidate)?;
    validate_candidate(&instance_name, &candidate)?;
    let mut state = world
        .get_mut::<TuringMachineState>(entity)
        .ok_or_else(|| CoreError::UnknownModule(instance_name.clone()))?;
    apply_candidate(&mut state.engine, &candidate, &instance_name)?;
    if candidate.inversion_changed {
        state.inversion_base = candidate.inversion_probability;
    }
    if candidate.write_mode_changed {
        state.write_mode = candidate.write_mode;
    }
    state.engine_version = candidate.engine_version.clone();
    reconcile_controls(&mut state);
    Ok(())
}

fn apply_candidate(
    engine: &mut TuringMachine,
    candidate: &ConfigCandidate,
    instance_name: &str,
) -> Result<(), CoreError> {
    // Commit scale, root, and range as one validated operation before applying
    // the remaining candidate fields, which have already been validated.
    engine
        .try_set_quantization(
            engine_scale(&candidate.scale),
            effective_main_root(candidate),
            candidate.note_min..=candidate.note_max,
        )
        .map_err(|error| {
            let parameter = candidate
                .note_range_parameter
                .unwrap_or(if candidate.root_changed {
                    "root"
                } else if candidate.scale_changed {
                    "scale"
                } else {
                    "note_min"
                });
            invalid_parameter(instance_name, parameter, error.to_string())
        })?;
    engine.set_inversion_probability(candidate.inversion_probability);
    engine.set_write_mode(candidate.write_mode);
    if candidate.length_changed {
        engine
            .try_set_physical_length(candidate.length)
            .expect("validated physical length");
    }
    if candidate.length_position_changed {
        engine
            .try_set_physical_length_position(candidate.length_position)
            .expect("validated physical position");
    }
    if candidate.scale_changed {
        engine.set_scale(engine_scale(&candidate.scale));
        engine.set_root(candidate.scale.root);
    }
    if candidate.root_changed {
        engine.set_root(candidate.root);
    }
    if candidate.note_range_changed {
        engine.set_note_range(candidate.note_min..=candidate.note_max);
    }
    if candidate.scale_output_scale_changed {
        engine.set_scale_output_scale(engine_scale(&candidate.scale_output_scale));
        engine.set_scale_output_root(candidate.scale_output_scale.root);
    }
    if candidate.scale_output_root_changed {
        engine.set_scale_output_root(candidate.scale_output_root);
    }
    if candidate.volts_weights_changed {
        engine
            .try_set_volts_weights(candidate.volts_weights)
            .expect("validated Volts weights");
    }
    Ok(())
}

fn module_instance_name(world: &World, entity: Entity) -> Result<String, CoreError> {
    let module = world
        .get::<Module>(entity)
        .ok_or_else(|| CoreError::UnknownModule(format!("{entity:?}")))?;
    if world.get::<TuringMachineState>(entity).is_none() {
        return Err(CoreError::UnknownModule(module.instance_name.clone()));
    }
    Ok(module.instance_name.clone())
}

fn state_ref(world: &World, entity: Entity) -> Result<&TuringMachineState, CoreError> {
    module_instance_name(world, entity)?;
    world
        .get::<TuringMachineState>(entity)
        .ok_or_else(|| CoreError::UnknownModule(format!("{entity:?}")))
}

fn set_write_probability(
    world: &mut World,
    entity: Entity,
    value: ParameterValue,
) -> Result<(), CoreError> {
    set_parameter(world, entity, "write_probability", value)
}
fn set_inversion_probability(
    world: &mut World,
    entity: Entity,
    value: ParameterValue,
) -> Result<(), CoreError> {
    set_parameter(world, entity, "inversion_probability", value)
}
fn set_write_mode(
    world: &mut World,
    entity: Entity,
    value: ParameterValue,
) -> Result<(), CoreError> {
    set_parameter(world, entity, "write_mode", value)
}
fn set_engine_version(
    world: &mut World,
    entity: Entity,
    value: ParameterValue,
) -> Result<(), CoreError> {
    set_parameter(world, entity, "engine_version", value)
}
fn set_length(world: &mut World, entity: Entity, value: ParameterValue) -> Result<(), CoreError> {
    set_parameter(world, entity, "length", value)
}
fn set_length_position(
    world: &mut World,
    entity: Entity,
    value: ParameterValue,
) -> Result<(), CoreError> {
    set_parameter(world, entity, "length_position", value)
}
fn set_scale(world: &mut World, entity: Entity, value: ParameterValue) -> Result<(), CoreError> {
    set_parameter(world, entity, "scale", value)
}
fn set_root(world: &mut World, entity: Entity, value: ParameterValue) -> Result<(), CoreError> {
    set_parameter(world, entity, "root", value)
}
fn set_note_min(world: &mut World, entity: Entity, value: ParameterValue) -> Result<(), CoreError> {
    set_parameter(world, entity, "note_min", value)
}
fn set_note_max(world: &mut World, entity: Entity, value: ParameterValue) -> Result<(), CoreError> {
    set_parameter(world, entity, "note_max", value)
}
fn set_scale_output_scale(
    world: &mut World,
    entity: Entity,
    value: ParameterValue,
) -> Result<(), CoreError> {
    set_parameter(world, entity, "scale_output_scale", value)
}
fn set_scale_output_root(
    world: &mut World,
    entity: Entity,
    value: ParameterValue,
) -> Result<(), CoreError> {
    set_parameter(world, entity, "scale_output_root", value)
}
fn set_volts_weight_1(
    world: &mut World,
    entity: Entity,
    value: ParameterValue,
) -> Result<(), CoreError> {
    set_parameter(world, entity, VOLTS_WEIGHT_NAMES[0], value)
}
fn set_volts_weight_2(
    world: &mut World,
    entity: Entity,
    value: ParameterValue,
) -> Result<(), CoreError> {
    set_parameter(world, entity, VOLTS_WEIGHT_NAMES[1], value)
}
fn set_volts_weight_3(
    world: &mut World,
    entity: Entity,
    value: ParameterValue,
) -> Result<(), CoreError> {
    set_parameter(world, entity, VOLTS_WEIGHT_NAMES[2], value)
}
fn set_volts_weight_4(
    world: &mut World,
    entity: Entity,
    value: ParameterValue,
) -> Result<(), CoreError> {
    set_parameter(world, entity, VOLTS_WEIGHT_NAMES[3], value)
}
fn set_volts_weight_5(
    world: &mut World,
    entity: Entity,
    value: ParameterValue,
) -> Result<(), CoreError> {
    set_parameter(world, entity, VOLTS_WEIGHT_NAMES[4], value)
}

fn get_write_probability(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    Ok(ParameterValue::Float(
        (1.0 - 2.0 * state_ref(world, entity)?.inversion_base).max(0.0),
    ))
}
fn get_inversion_probability(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    Ok(ParameterValue::Float(
        state_ref(world, entity)?.inversion_base,
    ))
}
fn get_write_mode(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    let mode = match state_ref(world, entity)?.write_mode {
        crate::WriteMode::Normal => "normal",
        crate::WriteMode::ForceZero => "force_zero",
        crate::WriteMode::ForceOne => "force_one",
    };
    Ok(ParameterValue::String(mode.into()))
}
fn get_engine_version(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    Ok(ParameterValue::String(
        state_ref(world, entity)?.engine_version.clone(),
    ))
}
fn get_length(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    Ok(ParameterValue::Int(
        state_ref(world, entity)?.engine.current_length() as i64,
    ))
}
fn get_length_position(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    Ok(ParameterValue::Int(
        state_ref(world, entity)?.engine.length_position() as i64,
    ))
}
fn get_scale(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    let state = state_ref(world, entity)?;
    Ok(ParameterValue::Scale(core_scale_from_engine(
        state.engine.scale(),
        state.engine.root(),
    )))
}
fn get_root(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    Ok(ParameterValue::Int(i64::from(
        state_ref(world, entity)?.engine.root(),
    )))
}
fn get_note_min(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    Ok(ParameterValue::Int(i64::from(
        *state_ref(world, entity)?.engine.note_range().start(),
    )))
}
fn get_note_max(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    Ok(ParameterValue::Int(i64::from(
        *state_ref(world, entity)?.engine.note_range().end(),
    )))
}
fn get_scale_output_scale(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    let state = state_ref(world, entity)?;
    Ok(ParameterValue::Scale(core_scale_from_engine(
        state.engine.scale_output_scale(),
        state.engine.scale_output_root(),
    )))
}
fn get_scale_output_root(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    Ok(ParameterValue::Int(i64::from(
        state_ref(world, entity)?.engine.scale_output_root(),
    )))
}
fn get_volts_weight(
    world: &World,
    entity: Entity,
    index: usize,
) -> Result<ParameterValue, CoreError> {
    Ok(ParameterValue::Float(
        state_ref(world, entity)?.engine.volts_weights()[index],
    ))
}
fn get_volts_weight_1(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    get_volts_weight(world, entity, 0)
}
fn get_volts_weight_2(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    get_volts_weight(world, entity, 1)
}
fn get_volts_weight_3(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    get_volts_weight(world, entity, 2)
}
fn get_volts_weight_4(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    get_volts_weight(world, entity, 3)
}
fn get_volts_weight_5(world: &World, entity: Entity) -> Result<ParameterValue, CoreError> {
    get_volts_weight(world, entity, 4)
}

fn core_scale_from_engine(scale: &EngineScale, root: u8) -> oxurack_core::Scale {
    oxurack_core::Scale {
        root,
        intervals: scale.intervals().to_vec(),
        name: Some(scale.name().to_owned()),
    }
}

fn invalid_parameter(instance_name: &str, parameter: &str, reason: impl Into<String>) -> CoreError {
    CoreError::InvalidParameterValue {
        module: instance_name.to_owned(),
        param: parameter.to_owned(),
        reason: reason.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use bevy_app::{App, Update};
    use bevy_ecs::prelude::QueryState;
    use bevy_ecs::schedule::ScheduleLabel;
    use bevy_ecs::system::RunSystemOnce;
    use oxurack_core::{Cable, CableIndex, CorePlugin, ParameterRegistry, Port};

    #[derive(Debug, Clone, PartialEq)]
    struct DeepObservation {
        length: usize,
        length_position: usize,
        write_probability: f32,
        root: u8,
        scale_intervals: Vec<u8>,
        scale_name: String,
        note_range: std::ops::RangeInclusive<u8>,
        scale_output_root: u8,
        scale_output_intervals: Vec<u8>,
        scale_output_name: String,
        register_bits: u16,
        step_count: u64,
        write_base: f32,
        write_modulation: f32,
        change_modulation: f32,
        write_override: f32,
        effective_q: f32,
        configured_write_mode: crate::WriteMode,
        effective_write_mode: crate::WriteMode,
        engine_version: String,
        volts_weights: [f32; 5],
        previous_gates: [bool; 3],
        pending: Option<PendingPublication>,
        inputs: Vec<(String, Value)>,
        ports: Vec<(String, Value)>,
    }

    fn parameters(values: &[(&str, ParameterValue)]) -> HashMap<String, ParameterValue> {
        let mut output: HashMap<String, ParameterValue> = values
            .iter()
            .map(|(name, value)| ((*name).to_owned(), value.clone()))
            .collect();
        output
            .entry("engine_version".into())
            .or_insert_with(|| ParameterValue::String(ENGINE_VERSION.into()));
        output
    }

    fn app_with_tm(values: &[(&str, ParameterValue)]) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(CorePlugin);
        let entity = TuringMachineModule::spawn(app.world_mut(), "tm", &parameters(values))
            .expect("test Turing Machine should spawn");
        TuringMachineModule::register_systems(&mut app, Update.intern());
        (app, entity)
    }

    fn set_input(app: &mut App, _entity: Entity, port: Entity, value: Value) {
        app.world_mut()
            .get_mut::<CurrentValue>(port)
            .expect("input should exist")
            .0 = value;
    }

    fn module_input(app: &App, entity: Entity, name: &str) -> Entity {
        let state = app
            .world()
            .get::<TuringMachineState>(entity)
            .expect("state should exist");
        match name {
            "clock" => state.ports.clock,
            "write_modulation" => state.ports.write_modulation,
            "change_modulation" => state.ports.change_modulation,
            "write_override" => state.ports.write_override,
            "reset" => state.ports.reset,
            "move" => state.ports.move_step,
            _ => panic!("unknown test input {name}"),
        }
    }

    fn output_value(app: &App, entity: Entity, name: &str) -> Value {
        let state = app
            .world()
            .get::<TuringMachineState>(entity)
            .expect("state should exist");
        let port = match name {
            "step" => state.ports.step,
            "note" => state.ports.note,
            "note_valid" => state.ports.note_valid,
            "length" => state.ports.length,
            "write_probability" => state.ports.write_probability,
            "dac_byte" => state.ports.dac_byte,
            "main_cv" => state.ports.main_cv,
            "inversion_probability" => state.ports.inversion_probability,
            "velocity" => state.ports.velocity,
            "velocity_valid" => state.ports.velocity_valid,
            "gate" => state.ports.gate,
            "scale_note" => state.ports.scale_note,
            "scale_note_valid" => state.ports.scale_note_valid,
            "div2" => state.ports.div2,
            "div4" => state.ports.div4,
            "noise_cc" => state.ports.noise_cc,
            "register_bits" => state.ports.register_bits,
            "volts" => state.ports.volts,
            "volts_note" => state.ports.volts_note,
            "volts_note_valid" => state.ports.volts_note_valid,
            _ if PULSE_STAGE_NAMES.contains(&name) => {
                state.ports.pulse_stages[PULSE_STAGE_NAMES
                    .iter()
                    .position(|port_name| *port_name == name)
                    .unwrap()]
            }
            _ if MK2_PULSE_NAMES.contains(&name) => {
                state.ports.pulses_mk2[MK2_PULSE_NAMES
                    .iter()
                    .position(|port_name| *port_name == name)
                    .unwrap()]
            }
            _ if PULSE_NAMES.contains(&name) => {
                state.ports.pulses[PULSE_NAMES
                    .iter()
                    .position(|port_name| *port_name == name)
                    .unwrap()]
            }
            _ if GATE_NAMES.contains(&name) => {
                state.ports.gates[GATE_NAMES
                    .iter()
                    .position(|port_name| *port_name == name)
                    .unwrap()]
            }
            _ => panic!("unknown test output {name}"),
        };
        app.world()
            .get::<CurrentValue>(port)
            .expect("output should exist")
            .0
    }

    fn output_port_entities(ports: Ports) -> [(&'static str, Entity); 45] {
        [
            ("step", ports.step),
            ("note", ports.note),
            ("note_valid", ports.note_valid),
            ("velocity", ports.velocity),
            ("velocity_valid", ports.velocity_valid),
            ("gate", ports.gate),
            ("scale_note", ports.scale_note),
            ("scale_note_valid", ports.scale_note_valid),
            ("pulse_1", ports.pulses[0]),
            ("pulse_2", ports.pulses[1]),
            ("pulse_3", ports.pulses[2]),
            ("pulse_4", ports.pulses[3]),
            ("pulse_5", ports.pulses[4]),
            ("pulse_6", ports.pulses[5]),
            ("gate_1", ports.gates[0]),
            ("gate_2", ports.gates[1]),
            ("gate_3", ports.gates[2]),
            ("gate_4", ports.gates[3]),
            ("gate_5", ports.gates[4]),
            ("gate_6", ports.gates[5]),
            ("gate_7", ports.gates[6]),
            ("gate_8", ports.gates[7]),
            ("div2", ports.div2),
            ("div4", ports.div4),
            ("noise_cc", ports.noise_cc),
            ("register_bits", ports.register_bits),
            ("length", ports.length),
            ("write_probability", ports.write_probability),
            ("dac_byte", ports.dac_byte),
            ("main_cv", ports.main_cv),
            ("inversion_probability", ports.inversion_probability),
            ("pulse_stage_1", ports.pulse_stages[0]),
            ("pulse_stage_2", ports.pulse_stages[1]),
            ("pulse_stage_3", ports.pulse_stages[2]),
            ("pulse_stage_4", ports.pulse_stages[3]),
            ("pulse_stage_5", ports.pulse_stages[4]),
            ("pulse_stage_6", ports.pulse_stages[5]),
            ("pulse_stage_7", ports.pulse_stages[6]),
            ("pulse_1_2", ports.pulses_mk2[0]),
            ("pulse_2_4", ports.pulses_mk2[1]),
            ("pulse_4_7", ports.pulses_mk2[2]),
            ("pulse_1_2_4_7", ports.pulses_mk2[3]),
            ("volts", ports.volts),
            ("volts_note", ports.volts_note),
            ("volts_note_valid", ports.volts_note_valid),
        ]
    }

    fn input_port_entities(ports: Ports) -> [(&'static str, Entity); 6] {
        [
            ("clock", ports.clock),
            ("write_modulation", ports.write_modulation),
            ("change_modulation", ports.change_modulation),
            ("write_override", ports.write_override),
            ("reset", ports.reset),
            ("move", ports.move_step),
        ]
    }

    fn deep_observation(world: &World, entity: Entity) -> DeepObservation {
        let state = world.get::<TuringMachineState>(entity).expect("TM state");
        let ports = output_port_entities(state.ports)
            .into_iter()
            .map(|(name, entity)| {
                (
                    name.to_owned(),
                    world.get::<CurrentValue>(entity).expect("port value").0,
                )
            })
            .collect();
        let inputs = input_port_entities(state.ports)
            .into_iter()
            .map(|(name, entity)| {
                (
                    name.to_owned(),
                    world.get::<CurrentValue>(entity).expect("input value").0,
                )
            })
            .collect();
        DeepObservation {
            length: state.engine.current_length(),
            length_position: state.engine.length_position(),
            write_probability: state.engine.write_probability(),
            root: state.engine.root(),
            scale_intervals: state.engine.scale().intervals().to_vec(),
            scale_name: state.engine.scale().name().to_owned(),
            note_range: state.engine.note_range(),
            scale_output_root: state.engine.scale_output_root(),
            scale_output_intervals: state.engine.scale_output_scale().intervals().to_vec(),
            scale_output_name: state.engine.scale_output_scale().name().to_owned(),
            register_bits: state.engine.register_bits(),
            step_count: state.engine.step_count(),
            write_base: state.inversion_base,
            write_modulation: state.write_modulation,
            change_modulation: state.change_modulation,
            write_override: state.write_override,
            effective_q: state.engine.inversion_probability(),
            configured_write_mode: state.write_mode,
            effective_write_mode: state.engine.write_mode(),
            engine_version: state.engine_version.clone(),
            volts_weights: state.engine.volts_weights(),
            previous_gates: [
                state.previous_clock,
                state.previous_reset,
                state.previous_move,
            ],
            pending: state.pending.clone(),
            inputs,
            ports,
        }
    }

    fn assert_matches_standalone(
        world: &World,
        entity: Entity,
        engine: &TuringMachine,
        pending: &Option<StepOutputs>,
        published: &StepOutputs,
        step: bool,
    ) {
        let actual = deep_observation(world, entity);
        assert_eq!(actual.length, engine.current_length());
        assert_eq!(actual.length_position, engine.length_position());
        assert_eq!(actual.write_probability, engine.write_probability());
        assert_eq!(actual.root, engine.root());
        assert_eq!(actual.scale_intervals, engine.scale().intervals());
        assert_eq!(actual.scale_name, engine.scale().name());
        assert_eq!(actual.note_range, engine.note_range());
        assert_eq!(actual.scale_output_root, engine.scale_output_root());
        assert_eq!(
            actual.scale_output_intervals,
            engine.scale_output_scale().intervals()
        );
        assert_eq!(actual.scale_output_name, engine.scale_output_scale().name());
        assert_eq!(actual.register_bits, engine.register_bits());
        assert_eq!(actual.step_count, engine.step_count());
        assert_eq!(
            actual.pending.as_ref().map(|pending| &pending.outputs),
            pending.as_ref()
        );
        assert_eq!(actual.ports, values_for_snapshot(published, step));
    }

    fn values_for_snapshot(outputs: &StepOutputs, step: bool) -> Vec<(String, Value)> {
        let mut values = vec![
            ("step".to_owned(), Value::Gate(step)),
            (
                "note".to_owned(),
                Value::Raw(u16::from(outputs.note.unwrap_or_default())),
            ),
            ("note_valid".to_owned(), Value::Gate(outputs.note.is_some())),
            (
                "velocity".to_owned(),
                Value::Raw(u16::from(outputs.velocity.unwrap_or_default())),
            ),
            (
                "velocity_valid".to_owned(),
                Value::Gate(outputs.velocity.is_some()),
            ),
            ("gate".to_owned(), Value::Gate(outputs.gate)),
            (
                "scale_note".to_owned(),
                Value::Raw(u16::from(outputs.scale_note.unwrap_or_default())),
            ),
            (
                "scale_note_valid".to_owned(),
                Value::Gate(outputs.scale_note.is_some()),
            ),
        ];
        for (index, value) in outputs.pulses.iter().copied().enumerate() {
            values.push((format!("pulse_{}", index + 1), Value::Gate(value)));
        }
        for (index, value) in outputs.gates.iter().copied().enumerate() {
            values.push((format!("gate_{}", index + 1), Value::Gate(value)));
        }
        values.extend([
            ("div2".to_owned(), Value::Gate(outputs.div2)),
            ("div4".to_owned(), Value::Gate(outputs.div4)),
            (
                "noise_cc".to_owned(),
                Value::Raw(u16::from(outputs.noise_cc)),
            ),
            (
                "register_bits".to_owned(),
                Value::Raw(outputs.register_bits),
            ),
            ("length".to_owned(), Value::Raw(outputs.length as u16)),
            (
                "write_probability".to_owned(),
                Value::Float(outputs.write_probability),
            ),
            (
                "dac_byte".to_owned(),
                Value::Raw(u16::from(outputs.dac_byte)),
            ),
            ("main_cv".to_owned(), Value::Float(outputs.main_cv)),
            (
                "inversion_probability".to_owned(),
                Value::Float(outputs.inversion_probability),
            ),
        ]);
        for (name, value) in PULSE_STAGE_NAMES.iter().zip(outputs.pulses_mk2.stages) {
            values.push(((*name).to_owned(), Value::Gate(value)));
        }
        values.extend([
            (
                "pulse_1_2".to_owned(),
                Value::Gate(outputs.pulses_mk2.pulse_1_2),
            ),
            (
                "pulse_2_4".to_owned(),
                Value::Gate(outputs.pulses_mk2.pulse_2_4),
            ),
            (
                "pulse_4_7".to_owned(),
                Value::Gate(outputs.pulses_mk2.pulse_4_7),
            ),
            (
                "pulse_1_2_4_7".to_owned(),
                Value::Gate(outputs.pulses_mk2.pulse_1_2_4_7),
            ),
            ("volts".to_owned(), Value::Float(outputs.volts)),
            (
                "volts_note".to_owned(),
                Value::Raw(u16::from(outputs.volts_note.unwrap_or_default())),
            ),
            (
                "volts_note_valid".to_owned(),
                Value::Gate(outputs.volts_note.is_some()),
            ),
        ]);
        values
    }

    fn register_parameters(world: &mut World) {
        let kind = oxurack_core::ModuleKind::from(TuringMachineModule::KIND);
        let mut registry = world.resource_mut::<ParameterRegistry>();
        for &(name, setter) in TuringMachineModule::parameter_setters() {
            registry.register(kind.clone(), name, setter);
        }
        for &(name, getter) in TuringMachineModule::parameter_getters() {
            registry.register_getter(kind.clone(), name, getter);
        }
    }

    fn registered_set(
        world: &mut World,
        entity: Entity,
        name: &str,
        value: ParameterValue,
    ) -> Result<(), CoreError> {
        let kind = oxurack_core::ModuleKind::from(TuringMachineModule::KIND);
        world.resource_scope::<ParameterRegistry, _>(|world, registry| {
            registry.set_parameter(world, entity, &kind, name, value)
        })
    }

    fn registered_get(
        world: &World,
        entity: Entity,
        name: &str,
    ) -> Result<ParameterValue, CoreError> {
        let kind = oxurack_core::ModuleKind::from(TuringMachineModule::KIND);
        world
            .resource::<ParameterRegistry>()
            .get_parameter(world, entity, &kind, name)
    }

    fn invalid_parameter_values() -> Vec<(&'static str, ParameterValue)> {
        let valid_scale = || {
            ParameterValue::Scale(oxurack_core::Scale {
                root: 0,
                intervals: vec![0, 2, 5],
                name: Some("well formed".to_owned()),
            })
        };
        let mut invalid = Vec::new();
        for parameter in PARAMETER_NAMES {
            let expected = match parameter {
                "inversion_probability"
                | "volts_weight_1"
                | "volts_weight_2"
                | "volts_weight_3"
                | "volts_weight_4"
                | "volts_weight_5" => 0,
                "write_mode" | "engine_version" => 3,
                "scale" | "scale_output_scale" => 4,
                _ => 1,
            };
            let wrong = [
                ParameterValue::Float(0.5),
                ParameterValue::Int(7),
                ParameterValue::Bool(true),
                ParameterValue::String("well formed".to_owned()),
                valid_scale(),
            ];
            invalid.extend(
                wrong
                    .into_iter()
                    .enumerate()
                    .filter_map(|(variant, value)| {
                        (variant != expected).then_some((parameter, value))
                    }),
            );
        }
        invalid.extend([
            ("inversion_probability", ParameterValue::Float(-0.01)),
            ("inversion_probability", ParameterValue::Float(1.01)),
            ("inversion_probability", ParameterValue::Float(f32::NAN)),
            (
                "inversion_probability",
                ParameterValue::Float(f32::INFINITY),
            ),
            (
                "inversion_probability",
                ParameterValue::Float(f32::NEG_INFINITY),
            ),
            ("write_mode", ParameterValue::String("resample".to_owned())),
            ("engine_version", ParameterValue::String("mk3".to_owned())),
            ("write_probability", ParameterValue::Float(-0.01)),
            ("write_probability", ParameterValue::Float(1.01)),
            ("write_probability", ParameterValue::Float(f32::NAN)),
            ("write_probability", ParameterValue::Float(f32::INFINITY)),
            (
                "write_probability",
                ParameterValue::Float(f32::NEG_INFINITY),
            ),
            ("length", ParameterValue::Int(-1)),
            ("length", ParameterValue::Int(0)),
            ("length", ParameterValue::Int(1)),
            ("length", ParameterValue::Int(7)),
            ("length", ParameterValue::Int(9)),
            ("length", ParameterValue::Int(10)),
            ("length", ParameterValue::Int(17)),
            ("length", ParameterValue::Int(i64::MIN)),
            ("length", ParameterValue::Int(i64::MAX)),
            ("length_position", ParameterValue::Int(-1)),
            ("length_position", ParameterValue::Int(8)),
            ("length_position", ParameterValue::Int(9)),
            ("length_position", ParameterValue::Int(i64::MIN)),
            ("length_position", ParameterValue::Int(i64::MAX)),
            ("root", ParameterValue::Int(-1)),
            ("root", ParameterValue::Int(12)),
            ("scale_output_root", ParameterValue::Int(-1)),
            ("scale_output_root", ParameterValue::Int(12)),
            ("note_min", ParameterValue::Int(-1)),
            ("note_min", ParameterValue::Int(128)),
            ("note_max", ParameterValue::Int(-1)),
            ("note_max", ParameterValue::Int(128)),
            ("note_min", ParameterValue::Int(85)),
            ("note_max", ParameterValue::Int(35)),
        ]);
        for parameter in ["scale", "scale_output_scale"] {
            invalid.extend([
                (
                    parameter,
                    ParameterValue::Scale(oxurack_core::Scale {
                        root: 12,
                        intervals: vec![0],
                        name: None,
                    }),
                ),
                (
                    parameter,
                    ParameterValue::Scale(oxurack_core::Scale {
                        root: 0,
                        intervals: vec![],
                        name: None,
                    }),
                ),
                (
                    parameter,
                    ParameterValue::Scale(oxurack_core::Scale {
                        root: 0,
                        intervals: vec![2, 1],
                        name: None,
                    }),
                ),
                (
                    parameter,
                    ParameterValue::Scale(oxurack_core::Scale {
                        root: 0,
                        intervals: vec![1, 1],
                        name: None,
                    }),
                ),
                (
                    parameter,
                    ParameterValue::Scale(oxurack_core::Scale {
                        root: 0,
                        intervals: vec![12],
                        name: None,
                    }),
                ),
            ]);
        }
        for parameter in VOLTS_WEIGHT_NAMES {
            invalid.extend([
                (parameter, ParameterValue::Float(f32::NAN)),
                (parameter, ParameterValue::Float(f32::INFINITY)),
                (parameter, ParameterValue::Float(f32::NEG_INFINITY)),
                (parameter, ParameterValue::Float(-f32::EPSILON)),
                (parameter, ParameterValue::Float(1.0 + f32::EPSILON)),
            ]);
        }
        invalid
    }

    #[test]
    fn schema_declares_complete_port_and_parameter_inventory() {
        let expected_names = [
            "clock",
            "write_modulation",
            "change_modulation",
            "write_override",
            "reset",
            "move",
            "step",
            "note",
            "note_valid",
            "velocity",
            "velocity_valid",
            "gate",
            "scale_note",
            "scale_note_valid",
            "pulse_1",
            "pulse_2",
            "pulse_3",
            "pulse_4",
            "pulse_5",
            "pulse_6",
            "gate_1",
            "gate_2",
            "gate_3",
            "gate_4",
            "gate_5",
            "gate_6",
            "gate_7",
            "gate_8",
            "div2",
            "div4",
            "noise_cc",
            "register_bits",
            "length",
            "write_probability",
            "dac_byte",
            "main_cv",
            "inversion_probability",
            "pulse_stage_1",
            "pulse_stage_2",
            "pulse_stage_3",
            "pulse_stage_4",
            "pulse_stage_5",
            "pulse_stage_6",
            "pulse_stage_7",
            "pulse_1_2",
            "pulse_2_4",
            "pulse_4_7",
            "pulse_1_2_4_7",
            "volts",
            "volts_note",
            "volts_note_valid",
        ];
        let expected_ports = expected_names.map(|name| {
            let (direction, value_kind, merge_policy) = match name {
                "clock" | "reset" | "move" => {
                    (PortDirection::Input, ValueKind::Gate, MergePolicy::Reject)
                }
                "write_modulation" | "change_modulation" => {
                    (PortDirection::Input, ValueKind::Bipolar, MergePolicy::Sum)
                }
                "write_override" => (
                    PortDirection::Input,
                    ValueKind::Bipolar,
                    MergePolicy::Reject,
                ),
                "note" | "velocity" | "scale_note" | "noise_cc" | "register_bits" | "length"
                | "volts_note" => (PortDirection::Output, ValueKind::Raw, MergePolicy::Reject),
                "write_probability" | "main_cv" | "inversion_probability" | "volts" => {
                    (PortDirection::Output, ValueKind::Float, MergePolicy::Reject)
                }
                "dac_byte" => (PortDirection::Output, ValueKind::Raw, MergePolicy::Reject),
                _ => (PortDirection::Output, ValueKind::Gate, MergePolicy::Reject),
            };
            (name, direction, value_kind, merge_policy)
        });
        let actual_ports: Vec<_> = TuringMachineModule::port_schema()
            .iter()
            .map(|schema| {
                (
                    schema.name,
                    schema.direction,
                    schema.value_kind,
                    schema.merge_policy,
                )
            })
            .collect();
        assert_eq!(actual_ports, expected_ports);

        let expected_parameters = [
            ("inversion_probability", ParameterValue::Float(0.25)),
            ("write_mode", ParameterValue::String("normal".into())),
            ("engine_version", ParameterValue::String("mk2-v1".into())),
            ("length", ParameterValue::Int(16)),
            ("length_position", ParameterValue::Int(7)),
            ("scale", ParameterValue::Scale(core_chromatic())),
            ("root", ParameterValue::Int(0)),
            ("note_min", ParameterValue::Int(36)),
            ("note_max", ParameterValue::Int(84)),
            (
                "scale_output_scale",
                ParameterValue::Scale(core_chromatic()),
            ),
            ("scale_output_root", ParameterValue::Int(0)),
            ("volts_weight_1", ParameterValue::Float(1.0)),
            ("volts_weight_2", ParameterValue::Float(1.0)),
            ("volts_weight_3", ParameterValue::Float(1.0)),
            ("volts_weight_4", ParameterValue::Float(1.0)),
            ("volts_weight_5", ParameterValue::Float(1.0)),
        ];
        let actual_parameters: Vec<_> = TuringMachineModule::parameter_schema()
            .iter()
            .map(|schema| (schema.name, schema.default.clone()))
            .collect();
        assert_eq!(actual_parameters, expected_parameters);

        let setters: Vec<_> = TuringMachineModule::parameter_setters()
            .iter()
            .map(|(name, _)| *name)
            .collect();
        let getters: Vec<_> = TuringMachineModule::parameter_getters()
            .iter()
            .map(|(name, _)| *name)
            .collect();
        assert_eq!(&setters[..PARAMETER_NAMES.len()], &PARAMETER_NAMES);
        assert_eq!(&getters[..PARAMETER_NAMES.len()], &PARAMETER_NAMES);
        assert_eq!(setters.last(), Some(&"write_probability"));
        assert_eq!(getters.last(), Some(&"write_probability"));
        assert_eq!(
            setters
                .iter()
                .copied()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            17
        );
        assert_eq!(
            getters
                .iter()
                .copied()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            17
        );
    }

    #[test]
    fn unknown_keys_win_lexically_and_failed_spawns_leave_world_empty() {
        let mut world = World::new();
        let unrelated = world.spawn_empty().id();
        let before = entity_counts(&mut world);
        let result = TuringMachineModule::spawn(
            &mut world,
            "tm",
            &parameters(&[
                ("zeta", ParameterValue::Float(f32::NAN)),
                ("alpha", ParameterValue::Int(1)),
            ]),
        );
        assert!(matches!(
            result,
            Err(CoreError::UnknownParameter { module, param })
                if module == "tm" && param == "alpha"
        ));
        assert_eq!(entity_counts(&mut world), before);
        assert!(world.get_entity(unrelated).is_ok());

        for values in [
            parameters(&[
                ("zeta", ParameterValue::Float(f32::NAN)),
                ("alpha", ParameterValue::Int(1)),
                ("write_probability", ParameterValue::Float(f32::NAN)),
            ]),
            parameters(&[
                ("alpha", ParameterValue::Int(1)),
                ("zeta", ParameterValue::Float(f32::NAN)),
                ("write_probability", ParameterValue::Float(f32::NAN)),
            ]),
        ] {
            let error = TuringMachineModule::spawn(&mut world, "tm", &values).unwrap_err();
            assert!(
                matches!(error, CoreError::UnknownParameter { module, param }
                if module == "tm" && param == "alpha")
            );
            assert_eq!(entity_counts(&mut world), before);
        }
        let error = TuringMachineModule::spawn(
            &mut world,
            "tm",
            &parameters(&[
                ("zeta", ParameterValue::Float(0.0)),
                ("write_probability", ParameterValue::Float(f32::NAN)),
            ]),
        )
        .unwrap_err();
        assert!(
            matches!(error, CoreError::UnknownParameter { module, param }
            if module == "tm" && param == "zeta")
        );
        assert_eq!(entity_counts(&mut world), before);

        let malformed = oxurack_core::Scale {
            root: 0,
            intervals: vec![0, 0],
            name: Some("bad".to_owned()),
        };
        let result = TuringMachineModule::spawn(
            &mut world,
            "tm",
            &parameters(&[("scale", ParameterValue::Scale(malformed))]),
        );
        assert!(matches!(
            result,
            Err(CoreError::InvalidParameterValue { param, .. }) if param == "scale"
        ));
        assert_eq!(entity_counts(&mut world), before);
    }

    #[test]
    fn every_invalid_spawn_variant_and_range_is_rejected_without_orphans() {
        let mut world = World::new();
        let unrelated = world.spawn_empty().id();
        for (parameter, invalid) in invalid_parameter_values() {
            let before = entity_counts(&mut world);
            let error = TuringMachineModule::spawn(
                &mut world,
                "invalid_spawn",
                &parameters(&[(parameter, invalid.clone())]),
            )
            .err()
            .unwrap_or_else(|| panic!("accepted invalid {parameter}={invalid:?}"));
            assert!(
                matches!(&error,
                CoreError::InvalidParameterValue { module, param, .. }
                    if module == "invalid_spawn" && param == parameter),
                "spawn {parameter} accepted or misattributed {invalid:?}: {error:?}"
            );
            assert_eq!(
                entity_counts(&mut world),
                before,
                "orphan after {parameter}={invalid:?}"
            );
            assert!(world.get_entity(unrelated).is_ok());
        }

        for (values, expected) in [
            (vec![("note_min", ParameterValue::Int(85))], "note_min"),
            (vec![("note_max", ParameterValue::Int(35))], "note_max"),
            (
                vec![
                    ("note_min", ParameterValue::Int(100)),
                    ("note_max", ParameterValue::Int(90)),
                ],
                "note_max",
            ),
        ] {
            let before = entity_counts(&mut world);
            let error = TuringMachineModule::spawn(&mut world, "range_spawn", &parameters(&values))
                .unwrap_err();
            assert!(
                matches!(&error,
                CoreError::InvalidParameterValue { module, param, .. }
                    if module == "range_spawn" && param == expected),
                "expected range error on {expected}, got {error:?}"
            );
            assert_eq!(entity_counts(&mut world), before);
        }
    }

    #[test]
    fn spawn_presence_precedence_and_embedded_roots_are_preserved() {
        let scale = oxurack_core::Scale {
            root: 4,
            intervals: vec![0, 2, 5, 7, 9],
            name: None,
        };
        let secondary = oxurack_core::Scale {
            root: 6,
            intervals: vec![0, 3, 5, 7, 10],
            name: Some("Secondary".to_owned()),
        };
        let mut world = World::new();
        let length_only = TuringMachineModule::spawn(
            &mut world,
            "length_only",
            &parameters(&[("length", ParameterValue::Int(12))]),
        )
        .unwrap();
        assert_eq!(
            get_length(&world, length_only).unwrap(),
            ParameterValue::Int(12)
        );
        assert_eq!(
            get_length_position(&world, length_only).unwrap(),
            ParameterValue::Int(6)
        );

        let both_length_forms = TuringMachineModule::spawn(
            &mut world,
            "both_lengths",
            &parameters(&[
                ("length", ParameterValue::Int(12)),
                ("length_position", ParameterValue::Int(6)),
            ]),
        )
        .unwrap();
        assert_eq!(
            get_length(&world, both_length_forms).unwrap(),
            ParameterValue::Int(12)
        );
        assert_eq!(
            get_length_position(&world, both_length_forms).unwrap(),
            ParameterValue::Int(6)
        );

        let embedded = TuringMachineModule::spawn(
            &mut world,
            "embedded",
            &parameters(&[
                ("scale", ParameterValue::Scale(scale.clone())),
                (
                    "scale_output_scale",
                    ParameterValue::Scale(secondary.clone()),
                ),
            ]),
        )
        .unwrap();
        assert_eq!(get_root(&world, embedded).unwrap(), ParameterValue::Int(4));
        assert_eq!(
            get_scale(&world, embedded).unwrap(),
            ParameterValue::Scale(oxurack_core::Scale {
                root: 4,
                intervals: scale.intervals.clone(),
                name: Some("Custom".to_owned())
            })
        );
        assert_eq!(
            get_scale_output_root(&world, embedded).unwrap(),
            ParameterValue::Int(6)
        );

        let explicit = TuringMachineModule::spawn(
            &mut world,
            "explicit",
            &parameters(&[
                ("scale", ParameterValue::Scale(scale)),
                ("root", ParameterValue::Int(7)),
                ("scale_output_scale", ParameterValue::Scale(secondary)),
                ("scale_output_root", ParameterValue::Int(9)),
            ]),
        )
        .unwrap();
        assert_eq!(get_root(&world, explicit).unwrap(), ParameterValue::Int(7));
        assert_eq!(
            get_scale_output_root(&world, explicit).unwrap(),
            ParameterValue::Int(9)
        );
    }

    #[test]
    fn empty_spawn_candidate_is_rejected_before_entities_are_created() {
        let mut world = World::new();
        let unrelated = world.spawn_empty().id();
        let before = entity_counts(&mut world);
        let error = TuringMachineModule::spawn(
            &mut world,
            "empty_candidate",
            &parameters(&[
                (
                    "scale",
                    ParameterValue::Scale(oxurack_core::Scale {
                        root: 0,
                        intervals: vec![0, 2, 4, 5, 7, 9, 11],
                        name: Some("C major".to_owned()),
                    }),
                ),
                ("note_min", ParameterValue::Int(61)),
                ("note_max", ParameterValue::Int(61)),
            ]),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            CoreError::InvalidParameterValue { module, .. } if module == "empty_candidate"
        ));
        assert_eq!(entity_counts(&mut world), before);
        assert!(world.get_entity(unrelated).is_ok());
    }

    #[test]
    fn versioned_alias_and_length_candidate_boundaries_are_explicit() {
        let mut unmarked = parameters(&[("inversion_probability", ParameterValue::Float(0.5))]);
        unmarked.remove("engine_version");
        assert!(matches!(
            decode_spawn_parameters("tm", &unmarked),
            Err(CoreError::InvalidParameterValue { param, .. }) if param == "engine_version"
        ));

        let mut marked = parameters(&[
            ("engine_version", ParameterValue::String("mk2-v1".into())),
            ("write_probability", ParameterValue::Float(0.25)),
        ]);
        let migrated = decode_spawn_parameters("tm", &marked).unwrap();
        assert_eq!(migrated.inversion_probability, 0.375);
        assert_eq!(migrated.engine_version, "mk2-v1");

        marked.insert("inversion_probability".into(), ParameterValue::Float(0.4));
        assert!(matches!(
            decode_spawn_parameters("tm", &marked),
            Err(CoreError::InvalidParameterValue { param, .. }) if param == "write_probability"
        ));
        marked.remove("write_probability");
        marked.insert(
            "engine_version".into(),
            ParameterValue::String("mk3".into()),
        );
        assert!(matches!(
            decode_spawn_parameters("tm", &marked),
            Err(CoreError::InvalidParameterValue { param, .. }) if param == "engine_version"
        ));

        for (position, length) in crate::LengthSelector::MK2_LENGTHS.into_iter().enumerate() {
            let candidate = decode_spawn_parameters(
                "tm",
                &parameters(&[
                    ("engine_version", ParameterValue::String("mk2-v1".into())),
                    ("length", ParameterValue::Int(length as i64)),
                    ("length_position", ParameterValue::Int(position as i64)),
                ]),
            )
            .unwrap();
            assert_eq!(candidate.length, length);
            assert_eq!(candidate.length_position, position);
        }
        for (length, position) in [(12, 6), (16, 7), (8, 5)] {
            let candidate = decode_spawn_parameters(
                "tm",
                &parameters(&[
                    ("engine_version", ParameterValue::String("mk2-v1".into())),
                    ("length", ParameterValue::Int(length)),
                    ("length_position", ParameterValue::Int(position)),
                ]),
            )
            .unwrap();
            assert_eq!(candidate.length, length as usize);
            assert_eq!(candidate.length_position, position as usize);
        }
        assert!(matches!(
            decode_spawn_parameters(
                "tm",
                &parameters(&[
                    ("engine_version", ParameterValue::String("mk2-v1".into())),
                    ("length", ParameterValue::Int(12)),
                    ("length_position", ParameterValue::Int(7)),
                ]),
            ),
            Err(CoreError::InvalidParameterValue { param, .. }) if param == "length_position"
        ));
        assert!(matches!(
            decode_spawn_parameters(
                "tm",
                &parameters(&[
                    ("engine_version", ParameterValue::String("mk2-v1".into())),
                    ("length", ParameterValue::Int(10)),
                ]),
            ),
            Err(CoreError::InvalidParameterValue { param, .. }) if param == "length"
        ));
    }

    #[test]
    fn complete_scale_candidate_uses_its_embedded_root_and_publishes_note() {
        let (mut app, entity) = app_with_tm(&[
            ("note_min", ParameterValue::Int(61)),
            ("note_max", ParameterValue::Int(61)),
        ]);
        app.update();

        // C major under the old root 0 has no note in 61..=61. The complete
        // candidate's embedded root 1 makes note 61 the valid scale root.
        let scale = oxurack_core::Scale {
            root: 1,
            intervals: vec![0, 2, 4, 5, 7, 9, 11],
            name: Some("Major at C sharp".to_owned()),
        };
        set_parameter(
            app.world_mut(),
            entity,
            "scale",
            ParameterValue::Scale(scale.clone()),
        )
        .unwrap();
        assert_eq!(
            get_root(app.world(), entity).unwrap(),
            ParameterValue::Int(1)
        );
        assert_eq!(
            get_scale(app.world(), entity).unwrap(),
            ParameterValue::Scale(scale)
        );

        let clock = module_input(&app, entity, "clock");
        set_input(&mut app, entity, clock, Value::Gate(true));
        app.update();
        app.update();
        assert_eq!(output_value(&app, entity, "step"), Value::Gate(true));
        assert_eq!(output_value(&app, entity, "note_valid"), Value::Gate(true));
        assert_eq!(output_value(&app, entity, "note"), Value::Raw(61));
    }

    #[test]
    fn non_finite_held_cv_preserves_prior_modulation_and_still_handles_clock_edge() {
        for invalid_cv in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let (mut subject, subject_entity) =
                app_with_tm(&[("write_probability", ParameterValue::Float(0.5))]);
            let (mut control, control_entity) =
                app_with_tm(&[("write_probability", ParameterValue::Float(0.5))]);
            subject.update();
            control.update();
            let subject_modulation = module_input(&subject, subject_entity, "write_modulation");
            let control_modulation = module_input(&control, control_entity, "write_modulation");
            set_input(
                &mut subject,
                subject_entity,
                subject_modulation,
                Value::Bipolar(0.25),
            );
            set_input(
                &mut control,
                control_entity,
                control_modulation,
                Value::Bipolar(0.25),
            );
            subject.update();
            control.update();

            let subject_clock = module_input(&subject, subject_entity, "clock");
            let control_clock = module_input(&control, control_entity, "clock");
            set_input(
                &mut subject,
                subject_entity,
                subject_modulation,
                Value::Bipolar(invalid_cv),
            );
            set_input(
                &mut subject,
                subject_entity,
                subject_clock,
                Value::Gate(true),
            );
            set_input(
                &mut control,
                control_entity,
                control_clock,
                Value::Gate(true),
            );
            subject.update();
            control.update();

            let mut observed = deep_observation(subject.world(), subject_entity);
            let expected = deep_observation(control.world(), control_entity);
            let held_input = observed
                .inputs
                .iter_mut()
                .find(|(name, _)| name == "write_modulation")
                .expect("write modulation input should be observed");
            match held_input.1 {
                Value::Bipolar(value) if invalid_cv.is_nan() => assert!(value.is_nan()),
                value => assert_eq!(value, Value::Bipolar(invalid_cv)),
            }
            held_input.1 = Value::Bipolar(0.25);
            assert_eq!(observed, expected, "held CV after {invalid_cv:?}");
            assert_eq!(observed.step_count, 1);
            assert_eq!(observed.write_modulation, 0.25);

            // A later finite sample replaces the held value. Lowering and
            // raising the clock again proves that the invalid sample neither
            // lost nor invented an edge.
            for (app, entity, modulation, clock) in [
                (
                    &mut subject,
                    subject_entity,
                    subject_modulation,
                    subject_clock,
                ),
                (
                    &mut control,
                    control_entity,
                    control_modulation,
                    control_clock,
                ),
            ] {
                set_input(app, entity, modulation, Value::Bipolar(-0.25));
                set_input(app, entity, clock, Value::Gate(false));
                app.update();
                set_input(app, entity, clock, Value::Gate(true));
                app.update();
            }

            let recovered = deep_observation(subject.world(), subject_entity);
            let recovery_control = deep_observation(control.world(), control_entity);
            assert_eq!(recovered, recovery_control);
            assert_eq!(recovered.write_modulation, -0.25);
            assert_eq!(recovered.write_probability, 0.25);
            assert_eq!(recovered.step_count, 2);
            assert!(recovered.write_probability.is_finite());
        }
    }

    #[test]
    fn non_finite_change_and_override_inputs_hold_independently() {
        for (input_name, prior) in [
            ("write_modulation", 0.0_f32),
            ("change_modulation", 0.0_f32),
            ("write_override", -0.75_f32),
        ] {
            for invalid_cv in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                let config = [("inversion_probability", ParameterValue::Float(0.25))];
                let (mut subject, subject_entity) = app_with_tm(&config);
                let (mut control, control_entity) = app_with_tm(&config);
                subject.update();
                control.update();
                let subject_inputs = [
                    module_input(&subject, subject_entity, "write_modulation"),
                    module_input(&subject, subject_entity, "change_modulation"),
                    module_input(&subject, subject_entity, "write_override"),
                ];
                let control_inputs = [
                    module_input(&control, control_entity, "write_modulation"),
                    module_input(&control, control_entity, "change_modulation"),
                    module_input(&control, control_entity, "write_override"),
                ];
                let names = ["write_modulation", "change_modulation", "write_override"];
                for (index, name) in names.into_iter().enumerate() {
                    let value = if name == "write_override" {
                        -0.75
                    } else if name == input_name {
                        prior
                    } else {
                        0.0
                    };
                    set_input(
                        &mut subject,
                        subject_entity,
                        subject_inputs[index],
                        Value::Bipolar(value),
                    );
                    set_input(
                        &mut control,
                        control_entity,
                        control_inputs[index],
                        Value::Bipolar(value),
                    );
                }
                subject.update();
                control.update();
                let subject_clock = module_input(&subject, subject_entity, "clock");
                let control_clock = module_input(&control, control_entity, "clock");
                let invalid_index = names.iter().position(|name| *name == input_name).unwrap();
                set_input(
                    &mut subject,
                    subject_entity,
                    subject_inputs[invalid_index],
                    Value::Bipolar(invalid_cv),
                );
                set_input(
                    &mut subject,
                    subject_entity,
                    subject_clock,
                    Value::Gate(true),
                );
                set_input(
                    &mut control,
                    control_entity,
                    control_clock,
                    Value::Gate(true),
                );
                subject.update();
                control.update();

                let mut observed = deep_observation(subject.world(), subject_entity);
                let expected = deep_observation(control.world(), control_entity);
                let held = observed
                    .inputs
                    .iter_mut()
                    .find(|(name, _)| name == input_name)
                    .expect("invalid input is included in deep observation");
                match held.1 {
                    Value::Bipolar(value) if invalid_cv.is_nan() => assert!(value.is_nan()),
                    value => assert_eq!(value, Value::Bipolar(invalid_cv)),
                }
                held.1 = Value::Bipolar(prior);
                assert_eq!(observed, expected, "{input_name} held after {invalid_cv:?}");
                assert_eq!(
                    observed.register_bits, 0xcf04,
                    "held ForceZero must distinguish loss"
                );
                assert_eq!(observed.step_count, 1);
                assert_eq!(observed.write_base, 0.25);
                assert_eq!(observed.write_modulation, 0.0);
                assert_eq!(observed.change_modulation, 0.0);
                assert_eq!(observed.write_override, -0.75);
                assert_eq!(observed.effective_q, 0.25);
                assert_eq!(observed.configured_write_mode, crate::WriteMode::Normal);
                assert_eq!(observed.effective_write_mode, crate::WriteMode::ForceZero);
                assert_eq!(observed.engine_version, ENGINE_VERSION);

                // Repeated edges while the same invalid input remains present
                // preserve the second literal word, not just state equality.
                set_input(
                    &mut subject,
                    subject_entity,
                    subject_clock,
                    Value::Gate(false),
                );
                set_input(
                    &mut control,
                    control_entity,
                    control_clock,
                    Value::Gate(false),
                );
                subject.update();
                control.update();
                set_input(
                    &mut subject,
                    subject_entity,
                    subject_clock,
                    Value::Gate(true),
                );
                set_input(
                    &mut control,
                    control_entity,
                    control_clock,
                    Value::Gate(true),
                );
                subject.update();
                control.update();
                let mut observed = deep_observation(subject.world(), subject_entity);
                assert_eq!(observed.register_bits, 0x9e08);
                let expected = deep_observation(control.world(), control_entity);
                let held = observed
                    .inputs
                    .iter_mut()
                    .find(|(name, _)| name == input_name)
                    .expect("invalid input remains observable");
                held.1 = Value::Bipolar(prior);
                assert_eq!(observed, expected);

                // The complete three-channel tuple exposes every held value
                // and proves finite recovery and configured-mode restoration.
                for (app, entity, inputs) in [
                    (&mut subject, subject_entity, subject_inputs),
                    (&mut control, control_entity, control_inputs),
                ] {
                    set_input(app, entity, inputs[0], Value::Bipolar(0.5));
                    set_input(app, entity, inputs[1], Value::Bipolar(0.5));
                    set_input(app, entity, inputs[2], Value::Bipolar(0.75));
                    app.update();
                }
                let tuple = deep_observation(subject.world(), subject_entity);
                assert_eq!(tuple.write_modulation, 0.5);
                assert_eq!(tuple.change_modulation, 0.5);
                assert_eq!(tuple.write_override, 0.75);
                assert_eq!(tuple.effective_q, 0.5);
                assert_eq!(tuple.effective_write_mode, crate::WriteMode::ForceOne);

                for (app, entity, inputs) in [
                    (&mut subject, subject_entity, subject_inputs),
                    (&mut control, control_entity, control_inputs),
                ] {
                    set_input(app, entity, inputs[0], Value::Bipolar(-0.5));
                    app.update();
                }
                assert_eq!(
                    deep_observation(subject.world(), subject_entity).effective_q,
                    1.0
                );
                for (app, entity, inputs) in [
                    (&mut subject, subject_entity, subject_inputs),
                    (&mut control, control_entity, control_inputs),
                ] {
                    set_input(app, entity, inputs[1], Value::Bipolar(-0.5));
                    app.update();
                }
                assert_eq!(
                    deep_observation(subject.world(), subject_entity).effective_q,
                    0.0
                );
                for (app, entity, inputs) in [
                    (&mut subject, subject_entity, subject_inputs),
                    (&mut control, control_entity, control_inputs),
                ] {
                    set_input(app, entity, inputs[2], Value::Bipolar(0.0));
                    app.update();
                }
                let recovered = deep_observation(subject.world(), subject_entity);
                assert_eq!(recovered.effective_write_mode, crate::WriteMode::Normal);
                assert_eq!(recovered.configured_write_mode, crate::WriteMode::Normal);
                assert_eq!(recovered.write_base, 0.25);
                assert_eq!(recovered.engine_version, ENGINE_VERSION);
            }
        }
    }

    #[test]
    fn non_finite_simultaneous_nonzero_cv_tuple_holds_each_channel() {
        fn assert_tuple(observed: &DeepObservation, expected_word: u16, step_count: u64) {
            assert_eq!(observed.register_bits, expected_word);
            assert_eq!(observed.step_count, step_count);
            assert_eq!(observed.write_modulation, 0.5);
            assert_eq!(observed.change_modulation, 0.5);
            assert_eq!(observed.write_override, 0.75);
            assert_eq!(observed.write_base, 0.25);
            assert_eq!(observed.effective_q, 0.5);
            assert_eq!(observed.configured_write_mode, crate::WriteMode::Normal);
            assert_eq!(observed.effective_write_mode, crate::WriteMode::ForceOne);
            assert_eq!(observed.engine_version, ENGINE_VERSION);
        }

        fn normalize_only_invalid_input(
            observed: &mut DeepObservation,
            input_name: &str,
            invalid_cv: f32,
            prior_cv: f32,
        ) {
            let raw_input = observed
                .inputs
                .iter_mut()
                .find(|(name, _)| name == input_name)
                .expect("invalid input should be observed");
            match raw_input.1 {
                Value::Bipolar(value) if invalid_cv.is_nan() => {
                    assert!(value.is_nan());
                    assert_eq!(value.to_bits(), invalid_cv.to_bits());
                }
                value => assert_eq!(value, Value::Bipolar(invalid_cv)),
            }
            raw_input.1 = Value::Bipolar(prior_cv);
        }

        let channel_priors = [
            ("write_modulation", 0.5_f32),
            ("change_modulation", 0.5_f32),
            ("write_override", 0.75_f32),
        ];

        for (invalid_name, prior_cv) in channel_priors {
            for invalid_cv in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                let config = [("inversion_probability", ParameterValue::Float(0.25))];
                let (mut subject, subject_entity) = app_with_tm(&config);
                let (mut control, control_entity) = app_with_tm(&config);
                subject.update();
                control.update();

                let names = ["write_modulation", "change_modulation", "write_override"];
                let subject_inputs = names.map(|name| module_input(&subject, subject_entity, name));
                let control_inputs = names.map(|name| module_input(&control, control_entity, name));
                for (app, entity, inputs) in [
                    (&mut subject, subject_entity, subject_inputs),
                    (&mut control, control_entity, control_inputs),
                ] {
                    for (index, (_, value)) in channel_priors.iter().enumerate() {
                        set_input(app, entity, inputs[index], Value::Bipolar(*value));
                    }
                    app.update();
                }

                let initial = deep_observation(subject.world(), subject_entity);
                assert_eq!(initial.register_bits, 0xe782);
                assert_eq!(initial.step_count, 0);
                assert_eq!(initial.write_modulation, 0.5);
                assert_eq!(initial.change_modulation, 0.5);
                assert_eq!(initial.write_override, 0.75);
                assert_eq!(initial.effective_q, 0.5);
                assert_eq!(initial.effective_write_mode, crate::WriteMode::ForceOne);
                assert_eq!(initial.write_base, 0.25);
                assert_eq!(initial.configured_write_mode, crate::WriteMode::Normal);
                assert_eq!(initial.engine_version, ENGINE_VERSION);

                let invalid_index = names
                    .iter()
                    .position(|name| *name == invalid_name)
                    .expect("selected channel is in test input list");
                let subject_clock = module_input(&subject, subject_entity, "clock");
                let control_clock = module_input(&control, control_entity, "clock");
                set_input(
                    &mut subject,
                    subject_entity,
                    subject_inputs[invalid_index],
                    Value::Bipolar(invalid_cv),
                );

                for (edge_index, clock_high) in [true, false, true].into_iter().enumerate() {
                    set_input(
                        &mut subject,
                        subject_entity,
                        subject_clock,
                        Value::Gate(clock_high),
                    );
                    set_input(
                        &mut control,
                        control_entity,
                        control_clock,
                        Value::Gate(clock_high),
                    );
                    subject.update();
                    control.update();

                    if !clock_high {
                        continue;
                    }

                    let (expected_word, expected_steps) = if edge_index == 0 {
                        (0xcf05, 1)
                    } else {
                        (0x9e0b, 2)
                    };
                    let mut observed = deep_observation(subject.world(), subject_entity);
                    assert_tuple(&observed, expected_word, expected_steps);
                    normalize_only_invalid_input(&mut observed, invalid_name, invalid_cv, prior_cv);
                    assert_eq!(
                        observed,
                        deep_observation(control.world(), control_entity),
                        "all held/effective/configured state must match after {invalid_name}={invalid_cv:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn finite_cv_clamps_thresholds_and_configured_getters_are_explicit() {
        for (input_name, raw, expected_held, q, mode) in [
            ("write_modulation", 2.0, 1.0, 0.0, crate::WriteMode::Normal),
            (
                "write_modulation",
                -2.0,
                -1.0,
                0.75,
                crate::WriteMode::Normal,
            ),
            ("change_modulation", 2.0, 1.0, 1.0, crate::WriteMode::Normal),
            (
                "change_modulation",
                -2.0,
                -1.0,
                0.0,
                crate::WriteMode::Normal,
            ),
            ("write_override", 2.0, 1.0, 0.25, crate::WriteMode::ForceOne),
            (
                "write_override",
                -2.0,
                -1.0,
                0.25,
                crate::WriteMode::ForceZero,
            ),
        ] {
            let (mut app, entity) =
                app_with_tm(&[("inversion_probability", ParameterValue::Float(0.25))]);
            app.update();
            let input = module_input(&app, entity, input_name);
            set_input(&mut app, entity, input, Value::Bipolar(raw));
            app.update();
            let observed = deep_observation(app.world(), entity);
            let actual_held = match input_name {
                "write_modulation" => observed.write_modulation,
                "change_modulation" => observed.change_modulation,
                "write_override" => observed.write_override,
                _ => unreachable!(),
            };
            assert_eq!(actual_held, expected_held);
            assert_eq!(observed.effective_q, q);
            assert_eq!(observed.effective_write_mode, mode);
        }

        for (configured, override_value, expected) in [
            (crate::WriteMode::ForceZero, 0.5, crate::WriteMode::ForceOne),
            (
                crate::WriteMode::ForceOne,
                -0.5,
                crate::WriteMode::ForceZero,
            ),
            (
                crate::WriteMode::ForceZero,
                0.0,
                crate::WriteMode::ForceZero,
            ),
            (crate::WriteMode::ForceOne, 0.0, crate::WriteMode::ForceOne),
        ] {
            let configured_name = match configured {
                crate::WriteMode::ForceZero => "force_zero",
                crate::WriteMode::ForceOne => "force_one",
                crate::WriteMode::Normal => "normal",
            };
            let (mut app, entity) = app_with_tm(&[
                ("inversion_probability", ParameterValue::Float(0.25)),
                ("write_mode", ParameterValue::String(configured_name.into())),
            ]);
            app.update();
            let input = module_input(&app, entity, "write_override");
            set_input(&mut app, entity, input, Value::Bipolar(override_value));
            app.update();
            let observed = deep_observation(app.world(), entity);
            assert_eq!(observed.configured_write_mode, configured);
            assert_eq!(observed.effective_write_mode, expected);
            assert_eq!(observed.write_override, override_value);
            assert_eq!(
                get_inversion_probability(app.world(), entity).unwrap(),
                ParameterValue::Float(0.25)
            );
            assert_eq!(
                get_write_mode(app.world(), entity).unwrap(),
                ParameterValue::String(configured_name.into())
            );
            assert_eq!(
                get_engine_version(app.world(), entity).unwrap(),
                ParameterValue::String(ENGINE_VERSION.into())
            );
        }

        let parameter_names: Vec<_> = TuringMachineModule::parameter_schema()
            .iter()
            .map(|schema| schema.name)
            .collect();
        assert!(parameter_names.contains(&"inversion_probability"));
        assert!(parameter_names.contains(&"write_mode"));
        assert!(parameter_names.contains(&"engine_version"));
        for cv_name in ["write_modulation", "change_modulation", "write_override"] {
            assert!(!parameter_names.contains(&cv_name));
        }
    }

    #[test]
    fn custom_scales_roots_ranges_and_both_length_forms_round_trip() {
        let scale = oxurack_core::Scale {
            root: 7,
            intervals: vec![0, 2, 4, 7, 9],
            name: Some("Custom Five".to_owned()),
        };
        let output_scale = oxurack_core::Scale {
            root: 3,
            intervals: vec![0, 3, 5, 7, 10],
            name: Some("Output Five".to_owned()),
        };
        let (mut app, entity) = app_with_tm(&[
            ("write_probability", ParameterValue::Float(0.25)),
            ("length", ParameterValue::Int(12)),
            ("length_position", ParameterValue::Int(6)),
            ("scale", ParameterValue::Scale(scale.clone())),
            ("root", ParameterValue::Int(9)),
            ("note_min", ParameterValue::Int(41)),
            ("note_max", ParameterValue::Int(73)),
            (
                "scale_output_scale",
                ParameterValue::Scale(output_scale.clone()),
            ),
            ("scale_output_root", ParameterValue::Int(5)),
        ]);
        let state = app.world().get::<TuringMachineState>(entity).unwrap();
        assert_eq!(state.engine.current_length(), 12);
        assert_eq!(state.engine.length_position(), 6);
        assert_eq!(state.engine.root(), 9);
        assert_eq!(state.engine.note_range(), 41..=73);
        assert_eq!(state.engine.scale().intervals(), scale.intervals.as_slice());
        assert_eq!(state.engine.scale().name(), "Custom Five");
        assert_eq!(state.engine.scale_output_root(), 5);
        assert_eq!(
            state.engine.scale_output_scale().intervals(),
            output_scale.intervals.as_slice()
        );
        assert_eq!(
            get_scale(app.world(), entity).unwrap(),
            ParameterValue::Scale(oxurack_core::Scale {
                root: 9,
                intervals: scale.intervals,
                name: Some("Custom Five".to_owned()),
            })
        );
        set_length(app.world_mut(), entity, ParameterValue::Int(8)).unwrap();
        assert_eq!(
            get_length(app.world(), entity).unwrap(),
            ParameterValue::Int(8)
        );
    }

    #[test]
    fn registered_setters_and_getters_cover_every_valid_value_and_alias() {
        let (mut app, entity) = app_with_tm(&[]);
        register_parameters(app.world_mut());

        for probability in [0.0, 0.25, 1.0] {
            registered_set(
                app.world_mut(),
                entity,
                "write_probability",
                ParameterValue::Float(probability),
            )
            .unwrap();
            assert_eq!(
                registered_get(app.world(), entity, "write_probability").unwrap(),
                ParameterValue::Float(probability)
            );
        }

        let lengths = [2, 3, 4, 5, 6, 8, 12, 16];
        for (position, length) in lengths.into_iter().enumerate() {
            registered_set(
                app.world_mut(),
                entity,
                "length_position",
                ParameterValue::Int(position as i64),
            )
            .unwrap();
            assert_eq!(
                registered_get(app.world(), entity, "length_position").unwrap(),
                ParameterValue::Int(position as i64)
            );
            assert_eq!(
                registered_get(app.world(), entity, "length").unwrap(),
                ParameterValue::Int(length)
            );
            registered_set(
                app.world_mut(),
                entity,
                "length",
                ParameterValue::Int(length),
            )
            .unwrap();
            assert_eq!(
                registered_get(app.world(), entity, "length").unwrap(),
                ParameterValue::Int(length)
            );
            assert_eq!(
                registered_get(app.world(), entity, "length_position").unwrap(),
                ParameterValue::Int(position as i64)
            );
        }

        let main_scale = oxurack_core::Scale {
            root: 4,
            intervals: vec![0, 2, 5, 7, 9],
            name: None,
        };
        registered_set(
            app.world_mut(),
            entity,
            "scale",
            ParameterValue::Scale(main_scale.clone()),
        )
        .unwrap();
        assert_eq!(
            registered_get(app.world(), entity, "scale").unwrap(),
            ParameterValue::Scale(oxurack_core::Scale {
                root: 4,
                intervals: vec![0, 2, 5, 7, 9],
                name: Some("Custom".to_owned()),
            })
        );
        registered_set(app.world_mut(), entity, "root", ParameterValue::Int(7)).unwrap();
        assert_eq!(
            registered_get(app.world(), entity, "root").unwrap(),
            ParameterValue::Int(7)
        );
        assert_eq!(
            registered_get(app.world(), entity, "scale").unwrap(),
            ParameterValue::Scale(oxurack_core::Scale {
                root: 7,
                intervals: vec![0, 2, 5, 7, 9],
                name: Some("Custom".to_owned()),
            })
        );

        let secondary = oxurack_core::Scale {
            root: 4,
            intervals: vec![0, 3, 5, 7, 10],
            name: Some("Secondary Custom".to_owned()),
        };
        registered_set(
            app.world_mut(),
            entity,
            "scale_output_scale",
            ParameterValue::Scale(secondary.clone()),
        )
        .unwrap();
        assert_eq!(
            registered_get(app.world(), entity, "scale_output_scale").unwrap(),
            ParameterValue::Scale(secondary.clone())
        );
        registered_set(
            app.world_mut(),
            entity,
            "scale_output_root",
            ParameterValue::Int(11),
        )
        .unwrap();
        assert_eq!(
            registered_get(app.world(), entity, "scale_output_root").unwrap(),
            ParameterValue::Int(11)
        );
        assert_eq!(
            registered_get(app.world(), entity, "scale_output_scale").unwrap(),
            ParameterValue::Scale(oxurack_core::Scale {
                root: 11,
                intervals: secondary.intervals,
                name: secondary.name,
            })
        );

        registered_set(app.world_mut(), entity, "note_min", ParameterValue::Int(0)).unwrap();
        registered_set(
            app.world_mut(),
            entity,
            "note_max",
            ParameterValue::Int(127),
        )
        .unwrap();
        assert_eq!(
            registered_get(app.world(), entity, "note_min").unwrap(),
            ParameterValue::Int(0)
        );
        assert_eq!(
            registered_get(app.world(), entity, "note_max").unwrap(),
            ParameterValue::Int(127)
        );
        registered_set(app.world_mut(), entity, "note_min", ParameterValue::Int(64)).unwrap();
        registered_set(app.world_mut(), entity, "note_max", ParameterValue::Int(64)).unwrap();
        assert_eq!(
            registered_get(app.world(), entity, "note_min").unwrap(),
            ParameterValue::Int(64)
        );
        assert_eq!(
            registered_get(app.world(), entity, "note_max").unwrap(),
            ParameterValue::Int(64)
        );
        for (index, value) in [0.0, 0.25, 0.5, 0.75, 1.0].into_iter().enumerate() {
            let name = VOLTS_WEIGHT_NAMES[index];
            registered_set(app.world_mut(), entity, name, ParameterValue::Float(value)).unwrap();
            assert_eq!(
                registered_get(app.world(), entity, name).unwrap(),
                ParameterValue::Float(value),
                "registered weight accessor {name}"
            );
        }
    }

    #[test]
    fn public_spawn_rejects_missing_marker_and_ambiguous_q_p_without_orphans() {
        let mut missing_marker =
            parameters(&[("inversion_probability", ParameterValue::Float(0.25))]);
        missing_marker.remove("engine_version");
        let both_q_and_p = parameters(&[
            ("inversion_probability", ParameterValue::Float(0.25)),
            ("write_probability", ParameterValue::Float(0.5)),
        ]);
        for (candidate, expected_param) in [
            (missing_marker, "engine_version"),
            (both_q_and_p, "write_probability"),
        ] {
            let mut world = World::new();
            let unrelated = world.spawn_empty().id();
            let before = entity_counts(&mut world);
            let error = TuringMachineModule::spawn(&mut world, "public_spawn", &candidate)
                .expect_err("invalid public spawn candidate must reject");
            assert!(matches!(
                error,
                CoreError::InvalidParameterValue { module, param, .. }
                    if module == "public_spawn" && param == expected_param
            ));
            assert_eq!(entity_counts(&mut world), before);
            assert!(world.get_entity(unrelated).is_ok());
        }
    }

    #[test]
    fn every_invalid_spawn_and_registered_setter_is_atomic_with_seeded_continuation() {
        let config = [
            ("write_probability", ParameterValue::Float(0.75)),
            ("length", ParameterValue::Int(12)),
            ("length_position", ParameterValue::Int(6)),
            (
                "scale",
                ParameterValue::Scale(oxurack_core::Scale {
                    root: 4,
                    intervals: vec![0, 2, 5, 7, 9],
                    name: Some("Configured".to_owned()),
                }),
            ),
            ("root", ParameterValue::Int(7)),
            ("note_min", ParameterValue::Int(40)),
            ("note_max", ParameterValue::Int(84)),
            (
                "scale_output_scale",
                ParameterValue::Scale(oxurack_core::Scale {
                    root: 3,
                    intervals: vec![0, 3, 5, 7, 10],
                    name: Some("Output".to_owned()),
                }),
            ),
            ("scale_output_root", ParameterValue::Int(8)),
        ];
        for (parameter, invalid) in invalid_parameter_values() {
            let mut spawn_world = World::new();
            let unrelated = spawn_world.spawn_empty().id();
            let before_counts = entity_counts(&mut spawn_world);
            let spawn_error = TuringMachineModule::spawn(
                &mut spawn_world,
                "spawn_target",
                &parameters(&[(parameter, invalid.clone())]),
            )
            .err()
            .unwrap_or_else(|| panic!("accepted invalid {parameter}={invalid:?}"));
            assert!(
                matches!(&spawn_error,
                CoreError::InvalidParameterValue { module, param, .. }
                    if module == "spawn_target" && param == parameter),
                "spawn {parameter} accepted or misattributed {invalid:?}: {spawn_error:?}"
            );
            assert_eq!(
                entity_counts(&mut spawn_world),
                before_counts,
                "spawn {parameter}"
            );
            assert!(spawn_world.get_entity(unrelated).is_ok());

            let (mut subject, subject_entity) = app_with_tm(&config);
            let (mut control, control_entity) = app_with_tm(&config);
            register_parameters(subject.world_mut());
            register_parameters(control.world_mut());
            for (app, instance) in [
                (&mut subject, subject_entity),
                (&mut control, control_entity),
            ] {
                app.update();
                let modulation = module_input(app, instance, "write_modulation");
                let clock = module_input(app, instance, "clock");
                set_input(app, instance, modulation, Value::Bipolar(0.25));
                set_input(app, instance, clock, Value::Gate(true));
                app.update();
            }
            let mut oracle = TuringMachine::with_seed(
                oxurack_core::ModuleSpawnContext::new(0, "tm").instance_seed(),
            );
            oracle.set_write(0.75);
            oracle.set_length(12);
            oracle.set_length_position(6);
            oracle.set_scale(EngineScale::new(vec![0, 2, 5, 7, 9], "Configured"));
            oracle.set_root(7);
            oracle.set_note_range(40..=84);
            oracle.set_scale_output_scale(EngineScale::new(vec![0, 3, 5, 7, 10], "Output"));
            oracle.set_scale_output_root(8);
            let mut expected_published = oracle.read_outputs(false);
            oracle.modulate_write(0.25);
            let mut expected_pending = Some(oracle.tick());
            let mut pending_event = false;
            let mut last_clock = true;
            let before = deep_observation(subject.world(), subject_entity);
            assert!(before.pending.is_some(), "precondition: pending snapshot");
            assert_eq!(before, deep_observation(control.world(), control_entity));
            assert_matches_standalone(
                subject.world(),
                subject_entity,
                &oracle,
                &expected_pending,
                &expected_published,
                false,
            );
            let error = registered_set(
                subject.world_mut(),
                subject_entity,
                parameter,
                invalid.clone(),
            )
            .unwrap_err();
            assert!(
                matches!(&error,
                CoreError::InvalidParameterValue { module, param, .. }
                    if module == "tm" && param == parameter),
                "setter {parameter} accepted or misattributed {invalid:?}: {error:?}"
            );
            assert_eq!(
                deep_observation(subject.world(), subject_entity),
                before,
                "setter {parameter}"
            );

            // Keep the consumed high edge and compare the original pending
            // snapshot against the separately configured standalone engine.
            subject.update();
            control.update();
            expected_published = expected_pending.take().unwrap();
            expected_pending = Some(oracle.read_outputs(true));
            assert_matches_standalone(
                subject.world(),
                subject_entity,
                &oracle,
                &expected_pending,
                &expected_published,
                true,
            );
            assert_eq!(
                deep_observation(subject.world(), subject_entity),
                deep_observation(control.world(), control_entity)
            );
            for value in [false, true] {
                expected_published = expected_pending.take().unwrap();
                let published_event = pending_event;
                let subject_clock = module_input(&subject, subject_entity, "clock");
                let control_clock = module_input(&control, control_entity, "clock");
                set_input(
                    &mut subject,
                    subject_entity,
                    subject_clock,
                    Value::Gate(value),
                );
                set_input(
                    &mut control,
                    control_entity,
                    control_clock,
                    Value::Gate(value),
                );
                subject.update();
                control.update();
                let edge = value && !last_clock;
                last_clock = value;
                if edge {
                    oracle.tick();
                }
                expected_pending = Some(oracle.read_outputs(value));
                pending_event = edge;
                assert_matches_standalone(
                    subject.world(),
                    subject_entity,
                    &oracle,
                    &expected_pending,
                    &expected_published,
                    published_event,
                );
                assert_eq!(
                    deep_observation(subject.world(), subject_entity),
                    deep_observation(control.world(), control_entity),
                    "continuation after rejected {parameter}={invalid:?}"
                );
            }
            expected_published = expected_pending.take().unwrap();
            let published_event = pending_event;
            subject.update();
            control.update();
            expected_pending = Some(oracle.read_outputs(true));
            assert_matches_standalone(
                subject.world(),
                subject_entity,
                &oracle,
                &expected_pending,
                &expected_published,
                published_event,
            );
            assert_eq!(
                deep_observation(subject.world(), subject_entity),
                deep_observation(control.world(), control_entity),
                "published continuation after rejected {parameter}={invalid:?}",
            );
        }
    }

    #[test]
    fn validation_covers_boundaries_wrong_variants_and_all_registered_accessors() {
        let valid_scale = oxurack_core::Scale {
            root: 11,
            intervals: vec![11],
            name: None,
        };
        let valid = [
            ("write_probability", ParameterValue::Float(0.0)),
            ("length", ParameterValue::Int(2)),
            ("length_position", ParameterValue::Int(0)),
            ("scale", ParameterValue::Scale(valid_scale.clone())),
            ("root", ParameterValue::Int(0)),
            ("note_min", ParameterValue::Int(0)),
            ("note_max", ParameterValue::Int(127)),
            (
                "scale_output_scale",
                ParameterValue::Scale(valid_scale.clone()),
            ),
            ("scale_output_root", ParameterValue::Int(11)),
        ];
        let mut world = World::new();
        let entity = TuringMachineModule::spawn(&mut world, "tm", &parameters(&valid))
            .expect("boundary values should be accepted");
        assert_eq!(get_length(&world, entity).unwrap(), ParameterValue::Int(2));
        assert_eq!(
            get_length_position(&world, entity).unwrap(),
            ParameterValue::Int(0)
        );
        assert_eq!(get_root(&world, entity).unwrap(), ParameterValue::Int(0));
        assert_eq!(
            get_note_min(&world, entity).unwrap(),
            ParameterValue::Int(0)
        );
        assert_eq!(
            get_note_max(&world, entity).unwrap(),
            ParameterValue::Int(127)
        );
        assert_eq!(
            get_scale_output_root(&world, entity).unwrap(),
            ParameterValue::Int(11)
        );

        for (parameter, value) in [
            ("write_probability", ParameterValue::Bool(true)),
            ("length", ParameterValue::Bool(true)),
            ("length_position", ParameterValue::Bool(true)),
            ("scale", ParameterValue::Bool(true)),
            ("root", ParameterValue::Bool(true)),
            ("note_min", ParameterValue::Bool(true)),
            ("note_max", ParameterValue::Bool(true)),
            ("scale_output_scale", ParameterValue::Bool(true)),
            ("scale_output_root", ParameterValue::Bool(true)),
        ] {
            let error = set_parameter(&mut world, entity, parameter, value).unwrap_err();
            assert!(matches!(
                error,
                CoreError::InvalidParameterValue { param, .. } if param == parameter
            ));
        }

        for (parameter, value) in [
            ("write_probability", ParameterValue::Float(-0.01)),
            ("write_probability", ParameterValue::Float(1.01)),
            ("write_probability", ParameterValue::Float(f32::NAN)),
            ("length", ParameterValue::Int(1)),
            ("length", ParameterValue::Int(17)),
            ("length_position", ParameterValue::Int(-1)),
            ("length_position", ParameterValue::Int(9)),
            ("root", ParameterValue::Int(-1)),
            ("root", ParameterValue::Int(12)),
            ("note_min", ParameterValue::Int(-1)),
            ("note_max", ParameterValue::Int(128)),
            ("scale_output_root", ParameterValue::Int(12)),
        ] {
            let error = set_parameter(&mut world, entity, parameter, value).unwrap_err();
            assert!(matches!(
                error,
                CoreError::InvalidParameterValue { param, .. } if param == parameter
            ));
        }

        for malformed in [
            oxurack_core::Scale {
                root: 0,
                intervals: vec![],
                name: None,
            },
            oxurack_core::Scale {
                root: 0,
                intervals: vec![2, 1],
                name: None,
            },
            oxurack_core::Scale {
                root: 0,
                intervals: vec![1, 1],
                name: None,
            },
            oxurack_core::Scale {
                root: 0,
                intervals: vec![12],
                name: None,
            },
            oxurack_core::Scale {
                root: 12,
                intervals: vec![0],
                name: None,
            },
        ] {
            let error = set_parameter(
                &mut world,
                entity,
                "scale",
                ParameterValue::Scale(malformed),
            )
            .unwrap_err();
            assert!(matches!(
                error,
                CoreError::InvalidParameterValue { param, .. } if param == "scale"
            ));
        }

        let kind = oxurack_core::ModuleKind::from("turing_machine");
        let mut registry = ParameterRegistry::default();
        for &(parameter, setter) in TuringMachineModule::parameter_setters() {
            registry.register(kind.clone(), parameter, setter);
        }
        for &(parameter, getter) in TuringMachineModule::parameter_getters() {
            registry.register_getter(kind.clone(), parameter, getter);
        }
        world.insert_resource(registry);
        let registry = world.resource::<ParameterRegistry>();
        for parameter in PARAMETER_NAMES {
            registry
                .get_parameter(&world, entity, &kind, parameter)
                .unwrap_or_else(|error| panic!("registered getter {parameter} failed: {error}"));
        }
        assert_eq!(
            optional_output(Some(127)),
            (Value::Raw(127), Value::Gate(true))
        );
        assert_eq!(optional_output(None), (Value::Raw(0), Value::Gate(false)));
    }

    #[test]
    fn every_registered_accessor_rejects_missing_and_non_turing_entities() {
        let mut world = World::new();
        world.insert_resource(ParameterRegistry::default());
        register_parameters(&mut world);
        let missing = world.spawn_empty().id();
        assert!(world.despawn(missing));
        let bare = world.spawn_empty().id();
        let other_module = spawn_module_entity(&mut world, "other", "other-instance");
        let valid_values = [
            ParameterValue::Float(0.25),
            ParameterValue::String("normal".into()),
            ParameterValue::String("mk2-v1".into()),
            ParameterValue::Int(16),
            ParameterValue::Int(7),
            ParameterValue::Scale(core_chromatic()),
            ParameterValue::Int(0),
            ParameterValue::Int(36),
            ParameterValue::Int(84),
            ParameterValue::Scale(core_chromatic()),
            ParameterValue::Int(0),
            ParameterValue::Float(1.0),
            ParameterValue::Float(1.0),
            ParameterValue::Float(1.0),
            ParameterValue::Float(1.0),
            ParameterValue::Float(1.0),
            ParameterValue::Float(0.5),
        ];
        for (index, name) in PARAMETER_NAMES.into_iter().enumerate() {
            for entity in [missing, bare, other_module] {
                assert!(
                    matches!(
                        registered_get(&world, entity, name),
                        Err(CoreError::UnknownModule(_))
                    ),
                    "getter {name} accepted entity {entity:?}"
                );
                assert!(
                    matches!(
                        registered_set(&mut world, entity, name, valid_values[index].clone()),
                        Err(CoreError::UnknownModule(_))
                    ),
                    "setter {name} accepted entity {entity:?}"
                );
            }
        }
    }

    #[test]
    fn consume_publishes_one_sample_later_and_wide_gates_do_not_retrigger() {
        let (mut app, entity) = app_with_tm(&[]);
        app.update();
        let clock = module_input(&app, entity, "clock");
        set_input(&mut app, entity, clock, Value::Gate(true));
        app.update();
        assert_eq!(output_value(&app, entity, "step"), Value::Gate(false));
        app.update();
        assert_eq!(output_value(&app, entity, "step"), Value::Gate(true));
        let steps = app
            .world()
            .get::<TuringMachineState>(entity)
            .unwrap()
            .engine
            .step_count();
        app.update();
        assert_eq!(output_value(&app, entity, "step"), Value::Gate(false));
        assert_eq!(
            app.world()
                .get::<TuringMachineState>(entity)
                .unwrap()
                .engine
                .step_count(),
            steps
        );
    }

    #[test]
    fn real_produce_publication_maps_options_and_holds_all_values_on_idle() {
        let (mut app, entity) = app_with_tm(&[]);
        let snapshot = StepOutputs {
            note: Some(0),
            velocity: None,
            gate: true,
            scale_note: Some(127),
            pulses: [true, false, true, false, false, true],
            gates: [false, true, false, true, false, true, false, true],
            div2: true,
            div4: false,
            noise_cc: 83,
            register_bits: 0xA35C,
            length: 12,
            write_probability: 0.375,
            dac_byte: 0x5c,
            main_cv: 92.0 / 255.0,
            inversion_probability: 0.3125,
            pulses_mk2: crate::PulsesOutputs {
                stages: [true, false, true, false, false, true, false],
                pulse_1_2: false,
                pulse_2_4: false,
                pulse_4_7: false,
                pulse_1_2_4_7: false,
            },
            volts: 0.8,
            volts_note: Some(64),
        };
        app.world_mut()
            .get_mut::<TuringMachineState>(entity)
            .unwrap()
            .pending = Some(PendingPublication {
            outputs: snapshot,
            step: true,
        });
        app.world_mut()
            .run_system_once(produce_turing_machine_outputs)
            .unwrap();
        let expected = [
            ("step", Value::Gate(true)),
            ("note", Value::Raw(0)),
            ("note_valid", Value::Gate(true)),
            ("velocity", Value::Raw(0)),
            ("velocity_valid", Value::Gate(false)),
            ("gate", Value::Gate(true)),
            ("scale_note", Value::Raw(127)),
            ("scale_note_valid", Value::Gate(true)),
            ("pulse_1", Value::Gate(true)),
            ("pulse_2", Value::Gate(false)),
            ("pulse_3", Value::Gate(true)),
            ("pulse_4", Value::Gate(false)),
            ("pulse_5", Value::Gate(false)),
            ("pulse_6", Value::Gate(true)),
            ("gate_1", Value::Gate(false)),
            ("gate_2", Value::Gate(true)),
            ("gate_3", Value::Gate(false)),
            ("gate_4", Value::Gate(true)),
            ("gate_5", Value::Gate(false)),
            ("gate_6", Value::Gate(true)),
            ("gate_7", Value::Gate(false)),
            ("gate_8", Value::Gate(true)),
            ("div2", Value::Gate(true)),
            ("div4", Value::Gate(false)),
            ("noise_cc", Value::Raw(83)),
            ("register_bits", Value::Raw(0xA35C)),
            ("length", Value::Raw(12)),
            ("write_probability", Value::Float(0.375)),
            ("dac_byte", Value::Raw(0x5c)),
            ("main_cv", Value::Float(92.0 / 255.0)),
            ("inversion_probability", Value::Float(0.3125)),
            ("pulse_stage_1", Value::Gate(true)),
            ("pulse_stage_2", Value::Gate(false)),
            ("pulse_stage_3", Value::Gate(true)),
            ("pulse_stage_4", Value::Gate(false)),
            ("pulse_stage_5", Value::Gate(false)),
            ("pulse_stage_6", Value::Gate(true)),
            ("pulse_stage_7", Value::Gate(false)),
            ("pulse_1_2", Value::Gate(false)),
            ("pulse_2_4", Value::Gate(false)),
            ("pulse_4_7", Value::Gate(false)),
            ("pulse_1_2_4_7", Value::Gate(false)),
            ("volts", Value::Float(0.8)),
            ("volts_note", Value::Raw(64)),
            ("volts_note_valid", Value::Gate(true)),
        ];
        for (name, value) in expected {
            assert_eq!(output_value(&app, entity, name), value, "published {name}");
        }
        let mut held = deep_observation(app.world(), entity).ports;
        held[0].1 = Value::Gate(false);
        app.world_mut()
            .run_system_once(produce_turing_machine_outputs)
            .unwrap();
        assert_eq!(output_value(&app, entity, "step"), Value::Gate(false));
        assert_eq!(
            deep_observation(app.world(), entity).ports,
            held,
            "idle Produce holds snapshot fields"
        );

        app.world_mut()
            .get_mut::<TuringMachineState>(entity)
            .unwrap()
            .pending = Some(PendingPublication {
            outputs: StepOutputs {
                note: None,
                velocity: None,
                scale_note: None,
                ..StepOutputs::default()
            },
            step: true,
        });
        app.world_mut()
            .run_system_once(produce_turing_machine_outputs)
            .unwrap();
        for (name, value) in [
            ("note", Value::Raw(0)),
            ("note_valid", Value::Gate(false)),
            ("velocity", Value::Raw(0)),
            ("velocity_valid", Value::Gate(false)),
            ("scale_note", Value::Raw(0)),
            ("scale_note_valid", Value::Gate(false)),
        ] {
            assert_eq!(output_value(&app, entity, name), value, "absent {name}");
        }
    }

    #[test]
    fn consume_priority_consumes_losing_edges_and_matches_scripted_engine() {
        let (mut app, entity) = app_with_tm(&[]);
        let clock = module_input(&app, entity, "clock");
        let reset = module_input(&app, entity, "reset");
        let move_step = module_input(&app, entity, "move");
        let modulation = module_input(&app, entity, "write_modulation");
        let script = [
            (true, false, false),
            (true, false, false),
            (false, false, false),
            (true, false, true),
            (true, false, true),
            (false, false, false),
            (true, true, true),
            (true, true, true),
            (false, false, false),
            (true, false, false),
            (false, false, false),
        ];
        let mut reference = TuringMachine::with_seed(
            oxurack_core::ModuleSpawnContext::new(0, "tm").instance_seed(),
        );
        reference.set_inversion_probability(DEFAULT_INVERSION_PROBABILITY);
        let mut pending: Option<PendingPublication> = None;
        let mut published = reference.read_outputs(false);
        let mut published_event = false;
        let (mut previous_clock, mut previous_reset, mut previous_move) = (false, false, false);
        for (sample, (clock_level, reset_level, move_level)) in script.into_iter().enumerate() {
            if let Some(snapshot) = pending.take() {
                published = snapshot.outputs;
                published_event = snapshot.step;
            }
            set_input(&mut app, entity, clock, Value::Gate(clock_level));
            set_input(&mut app, entity, reset, Value::Gate(reset_level));
            set_input(&mut app, entity, move_step, Value::Gate(move_level));
            set_input(&mut app, entity, modulation, Value::Bipolar(0.0));
            app.update();

            let clock_edge = clock_level && !previous_clock;
            let reset_edge = reset_level && !previous_reset;
            let move_edge = move_level && !previous_move;
            previous_clock = clock_level;
            previous_reset = reset_level;
            previous_move = move_level;
            let mut event = false;
            if reset_edge {
                reference.reset();
                event = true;
            } else if move_edge {
                reference.move_step();
                event = true;
            } else if clock_edge {
                reference.tick();
                event = true;
            }
            pending = Some(PendingPublication {
                outputs: reference.read_outputs(clock_level),
                step: event,
            });

            let actual = deep_observation(app.world(), entity);
            assert_eq!(actual.pending, pending, "pending at sample {sample}");
            assert_eq!(
                actual.step_count,
                reference.step_count(),
                "count at sample {sample}"
            );
            assert_eq!(
                actual.register_bits,
                reference.register_bits(),
                "register at sample {sample}"
            );
            assert_eq!(actual.length, reference.current_length());
            assert_eq!(actual.write_probability, reference.write_probability());
            assert_eq!(
                actual.ports,
                values_for_snapshot(&published, published_event),
                "published sample {sample}"
            );
        }
    }

    #[test]
    fn standalone_move_and_reset_actions_work_without_competing_edges() {
        let (mut app, entity) = app_with_tm(&[
            ("length", ParameterValue::Int(8)),
            ("root", ParameterValue::Int(5)),
        ]);
        let clock = module_input(&app, entity, "clock");
        let reset = module_input(&app, entity, "reset");
        let move_step = module_input(&app, entity, "move");
        let mut reference = TuringMachine::with_seed(
            oxurack_core::ModuleSpawnContext::new(0, "tm").instance_seed(),
        );
        reference.set_inversion_probability(DEFAULT_INVERSION_PROBABILITY);
        reference.set_length(8);
        reference.set_root(5);

        set_input(&mut app, entity, move_step, Value::Gate(true));
        app.update();
        reference.move_step();
        let move_pending = deep_observation(app.world(), entity)
            .pending
            .clone()
            .unwrap();
        assert!(move_pending.step);
        assert_eq!(
            move_pending.outputs.register_bits,
            reference.register_bits()
        );
        assert_eq!(deep_observation(app.world(), entity).step_count, 0);

        set_input(&mut app, entity, move_step, Value::Gate(false));
        app.update();
        let before_reset = deep_observation(app.world(), entity);
        set_input(&mut app, entity, reset, Value::Gate(true));
        app.update();
        let after_reset = deep_observation(app.world(), entity);
        reference.reset();
        assert!(after_reset.pending.as_ref().unwrap().step);
        assert_eq!(
            after_reset.pending.as_ref().unwrap().outputs.register_bits,
            0
        );
        assert_eq!(after_reset.step_count, reference.step_count());
        assert_eq!(after_reset.register_bits, reference.register_bits());
        assert_eq!(after_reset.length, before_reset.length);
        assert_eq!(after_reset.length_position, before_reset.length_position);
        assert_eq!(after_reset.root, before_reset.root);
        app.update();
        assert_eq!(output_value(&app, entity, "step"), Value::Gate(true));
        assert_eq!(after_reset.pending.as_ref().unwrap().outputs.note, None);

        set_input(&mut app, entity, reset, Value::Gate(false));
        app.update();
        set_input(&mut app, entity, clock, Value::Gate(true));
        app.update();
        let expected = reference.tick();
        let actual = deep_observation(app.world(), entity)
            .pending
            .clone()
            .unwrap();
        assert_eq!(actual.outputs.register_bits, expected.register_bits);
        assert!(actual.step);
    }

    #[test]
    fn held_modulation_reconciles_targets_and_registered_base_edits() {
        let (mut app, entity) = app_with_tm(&[("write_probability", ParameterValue::Float(0.5))]);
        register_parameters(app.world_mut());
        let modulation = module_input(&app, entity, "write_modulation");
        let clock = module_input(&app, entity, "clock");
        for offset in [-1.0, -0.25, 0.0, 0.25, 1.0] {
            let expected = (0.5_f32 + offset).clamp(0.0, 1.0);
            set_input(&mut app, entity, modulation, Value::Bipolar(offset));
            for _ in 0..3 {
                app.update();
                assert_eq!(
                    registered_get(app.world(), entity, "write_probability").unwrap(),
                    ParameterValue::Float(0.5),
                    "held offset {offset} does not change the configured knob",
                );
                assert_eq!(
                    app.world()
                        .get::<TuringMachineState>(entity)
                        .unwrap()
                        .engine
                        .write_probability(),
                    expected,
                    "held offset {offset} must not accumulate",
                );
            }
            set_input(&mut app, entity, clock, Value::Gate(false));
            app.update();
            set_input(&mut app, entity, clock, Value::Gate(true));
            app.update();
            let pending = app
                .world()
                .get::<TuringMachineState>(entity)
                .unwrap()
                .pending
                .as_ref()
                .unwrap();
            assert_eq!(
                pending.outputs.write_probability, expected,
                "snapshot at offset {offset}"
            );
            set_input(&mut app, entity, clock, Value::Gate(false));
            app.update();
        }

        set_input(&mut app, entity, modulation, Value::Bipolar(0.25));
        app.update();
        set_input(&mut app, entity, clock, Value::Gate(true));
        app.update();
        let old_pending = app
            .world()
            .get::<TuringMachineState>(entity)
            .unwrap()
            .pending
            .clone()
            .unwrap();
        assert_eq!(old_pending.outputs.write_probability, 0.75);
        registered_set(
            app.world_mut(),
            entity,
            "write_probability",
            ParameterValue::Float(0.25),
        )
        .unwrap();
        assert_eq!(
            registered_get(app.world(), entity, "write_probability").unwrap(),
            ParameterValue::Float(0.25)
        );
        assert_eq!(
            app.world()
                .get::<TuringMachineState>(entity)
                .unwrap()
                .engine
                .write_probability(),
            0.5
        );
        assert_eq!(
            app.world()
                .get::<TuringMachineState>(entity)
                .unwrap()
                .pending
                .as_ref(),
            Some(&old_pending)
        );
        set_input(&mut app, entity, clock, Value::Gate(false));
        app.update();
        assert_eq!(
            output_value(&app, entity, "write_probability"),
            Value::Float(0.75)
        );
        set_input(&mut app, entity, clock, Value::Gate(true));
        app.update();
        assert_eq!(
            app.world()
                .get::<TuringMachineState>(entity)
                .unwrap()
                .pending
                .as_ref()
                .unwrap()
                .outputs
                .write_probability,
            0.5
        );
        assert_eq!(
            output_value(&app, entity, "write_probability"),
            Value::Float(0.5)
        );
        set_input(&mut app, entity, clock, Value::Gate(false));
        app.update();
        assert_eq!(
            output_value(&app, entity, "write_probability"),
            Value::Float(0.5)
        );
    }

    #[test]
    fn two_real_sum_cables_drive_write_modulation_through_core_phases() {
        let (mut app, entity) = app_with_tm(&[("write_probability", ParameterValue::Float(0.5))]);
        let target = module_input(&app, entity, "write_modulation");
        let (source_a, source_b) = {
            let world = app.world_mut();
            let module_a = spawn_module_entity(world, "bipolar_test_source", "source_a");
            let module_b = spawn_module_entity(world, "bipolar_test_source", "source_b");
            let port_a = spawn_port_on_module(
                world,
                module_a,
                "out",
                PortDirection::Output,
                ValueKind::Bipolar,
                MergePolicy::Reject,
            );
            let port_b = spawn_port_on_module(
                world,
                module_b,
                "out",
                PortDirection::Output,
                ValueKind::Bipolar,
                MergePolicy::Reject,
            );
            let cable_a = Cable {
                source_port: port_a,
                target_port: target,
                transform: None,
                enabled: true,
            };
            let cable_b = Cable {
                source_port: port_b,
                target_port: target,
                transform: None,
                enabled: true,
            };
            let cable_a_entity = world.spawn(cable_a.clone()).id();
            let cable_b_entity = world.spawn(cable_b.clone()).id();
            world
                .resource_mut::<CableIndex>()
                .add_cable(cable_a_entity, &cable_a);
            world
                .resource_mut::<CableIndex>()
                .add_cable(cable_b_entity, &cable_b);
            oxurack_core::mark_propagation_order_dirty(world);
            (port_a, port_b)
        };

        for (left, right, expected_modulation) in
            [(0.75, 0.75, 1.0), (-0.75, -0.75, -1.0), (0.25, -0.25, 0.0)]
        {
            for _ in 0..3 {
                app.world_mut().get_mut::<CurrentValue>(source_a).unwrap().0 = Value::Bipolar(left);
                app.world_mut().get_mut::<CurrentValue>(source_b).unwrap().0 =
                    Value::Bipolar(right);
                app.update();
                let merged = app
                    .world()
                    .get::<CurrentValue>(module_input(&app, entity, "write_modulation"))
                    .unwrap()
                    .0;
                assert_eq!(merged, Value::Bipolar(expected_modulation));
                assert_eq!(
                    app.world()
                        .get::<TuringMachineState>(entity)
                        .unwrap()
                        .engine
                        .write_probability(),
                    (0.5_f32 + expected_modulation).clamp(0.0, 1.0),
                );
            }
        }
    }

    #[test]
    fn pause_preserves_consumed_high_edges_pending_outputs_and_sample_time() {
        for input_name in ["clock", "reset", "move"] {
            let (mut subject, subject_entity) = app_with_tm(&[]);
            let (mut reference, reference_entity) = app_with_tm(&[]);
            let subject_input = module_input(&subject, subject_entity, input_name);
            let reference_input = module_input(&reference, reference_entity, input_name);
            set_input(
                &mut subject,
                subject_entity,
                subject_input,
                Value::Gate(true),
            );
            set_input(
                &mut reference,
                reference_entity,
                reference_input,
                Value::Gate(true),
            );
            subject.update();
            reference.update();
            assert_eq!(
                deep_observation(subject.world(), subject_entity),
                deep_observation(reference.world(), reference_entity),
            );
            let before_pause = deep_observation(subject.world(), subject_entity);
            let before_time = *subject.world().resource::<oxurack_core::SampleTime>();
            subject
                .world_mut()
                .resource_mut::<oxurack_core::SimulationRunning>()
                .0 = false;
            for _ in 0..4 {
                subject.update();
            }
            assert_eq!(
                *subject.world().resource::<oxurack_core::SampleTime>(),
                before_time
            );
            assert_eq!(
                deep_observation(subject.world(), subject_entity),
                before_pause
            );

            subject
                .world_mut()
                .resource_mut::<oxurack_core::SimulationRunning>()
                .0 = true;
            subject.update();
            reference.update();
            assert_eq!(
                deep_observation(subject.world(), subject_entity),
                deep_observation(reference.world(), reference_entity),
                "resume with {input_name} held high must not invent an edge",
            );
            subject.update();
            reference.update();
            assert_eq!(
                deep_observation(subject.world(), subject_entity),
                deep_observation(reference.world(), reference_entity),
                "continued run with {input_name} held high",
            );
        }
    }

    #[test]
    fn module_has_all_cached_ports() {
        let mut world = World::new();
        let entity = TuringMachineModule::spawn(&mut world, "tm", &parameters(&[])).unwrap();
        let port_count = {
            let mut ports = QueryState::<&Port>::new(&mut world);
            ports.iter(&world).count()
        };
        let state = world.get::<TuringMachineState>(entity).unwrap();
        assert_eq!(port_count, 51);
        assert_eq!(state.ports.pulses.len(), 6);
        assert_eq!(state.ports.gates.len(), 8);
    }

    fn entity_counts(world: &mut World) -> (usize, usize, usize) {
        let mut modules = QueryState::<&Module>::new(world);
        let mut ports = QueryState::<&Port>::new(world);
        let mut entities = QueryState::<Entity>::new(world);
        (
            modules.iter(world).count(),
            ports.iter(world).count(),
            entities.iter(world).count(),
        )
    }
}
