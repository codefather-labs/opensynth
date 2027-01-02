//! 8 Flagship OpenSynth Unleashed Stage A presets showcasing:
//! - Per-Voice 8x (384 kHz) HIIR Oversampling & `TubeSaturator8x` (4 analog topologies)
//! - Multi-Physics `ModalResonator` (String, Wind Air Column, Drum Membrane, Solid Body Bell/Glass)

use crate::{MacroMapping, Preset, PresetCable, PresetMetadata, PresetModule, PresetParam, SCHEMA_VERSION};

pub fn unleashed_stage_a_presets() -> Vec<Preset> {
    vec![
        unleashed_384khz_tube_bass(),
        unleashed_8x_analog_brass(),
        unleashed_8x_west_coast_fold(),
        modal_bowed_cello_string(),
        modal_bamboo_wind_column(),
        modal_tribal_tabla_membrane(),
        modal_cathedral_bronze_bell(),
        unleashed_hybrid_modal_tube_lead(),
    ]
}

fn unleashed_384khz_tube_bass() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "Unleashed 384kHz Tube Bass".into(),
            category: "Bass & Sub".into(),
            author: "OpenSynth Unleashed".into(),
            tags: vec!["unleashed".into(), "8x".into(), "tube".into(), "bass".into()],
            desired_voices: 8,
            target_hint: Some("desktop".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "AnalogOsc".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.0 },   // Saw
                    PresetParam { id: 1, value: -12.0 }, // Deep bass octave
                    PresetParam { id: 2, value: 0.5 },
                    PresetParam { id: 3, value: 0.55 },  // Sub level
                ],
                ui_pos: [200.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "TubeSaturator8x".into(),
                params: vec![
                    PresetParam { id: 0, value: 5.2 },  // Rich 384kHz tube drive
                    PresetParam { id: 1, value: 0.45 }, // Warm 2nd-harmonic bias
                    PresetParam { id: 2, value: 0.0 },  // TubeTriode
                    PresetParam { id: 3, value: 0.72 },
                    PresetParam { id: 4, value: 1.0 },
                ],
                ui_pos: [380.0, 20.0],
            },
            PresetModule {
                id: 4,
                kind: "MoogLadderFilter".into(),
                params: vec![
                    PresetParam { id: 0, value: 920.0 },
                    PresetParam { id: 1, value: 0.38 },
                    PresetParam { id: 2, value: 1.9 },
                ],
                ui_pos: [560.0, 20.0],
            },
            PresetModule {
                id: 5,
                kind: "AdsrEnv".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.004 },
                    PresetParam { id: 1, value: 0.24 },
                    PresetParam { id: 2, value: 0.68 },
                    PresetParam { id: 3, value: 0.16 },
                ],
                ui_pos: [200.0, 200.0],
            },
            PresetModule { id: 6, kind: "OutputSink".into(), params: vec![], ui_pos: [740.0, 20.0] },
        ],
        cables: vec![
            PresetCable { from_node: 2, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 4, to_node: 4, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 5, from_port: 5, to_node: 4, to_port: 1, amount: 0.65 },
            PresetCable { from_node: 4, from_port: 4, to_node: 6, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 6, to_node: 6, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 5, from_port: 5, to_node: 6, to_port: 2, amount: 1.0 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "Tube Drive".into(), target_node: 3, target_param: 0, min: 1.5, max: 14.0 },
            MacroMapping { macro_index: 1, label: "Cutoff".into(), target_node: 4, target_param: 0, min: 120.0, max: 8000.0 },
            MacroMapping { macro_index: 2, label: "Tube Bias".into(), target_node: 3, target_param: 1, min: 0.0, max: 1.0 },
            MacroMapping { macro_index: 3, label: "Resonance".into(), target_node: 4, target_param: 1, min: 0.0, max: 0.88 },
        ],
    }
}

fn unleashed_8x_analog_brass() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "Unleashed 8x Analog Brass".into(),
            category: "Keys & Brass".into(),
            author: "OpenSynth Unleashed".into(),
            tags: vec!["unleashed".into(), "8x".into(), "brass".into(), "supersaw".into()],
            desired_voices: 12,
            target_hint: Some("desktop".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "SupersawOsc".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.36 },
                    PresetParam { id: 1, value: 0.72 },
                ],
                ui_pos: [200.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "TubeSaturator8x".into(),
                params: vec![
                    PresetParam { id: 0, value: 4.0 },
                    PresetParam { id: 1, value: 0.32 },
                    PresetParam { id: 2, value: 1.0 }, // DiscreteTransistor
                    PresetParam { id: 3, value: 0.76 },
                    PresetParam { id: 4, value: 0.85 },
                ],
                ui_pos: [380.0, 20.0],
            },
            PresetModule {
                id: 4,
                kind: "MoogLadderFilter".into(),
                params: vec![
                    PresetParam { id: 0, value: 1450.0 },
                    PresetParam { id: 1, value: 0.25 },
                    PresetParam { id: 2, value: 1.6 },
                ],
                ui_pos: [560.0, 20.0],
            },
            PresetModule {
                id: 5,
                kind: "BbdChorus".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.48 },
                    PresetParam { id: 1, value: 0.52 },
                    PresetParam { id: 2, value: 0.42 },
                ],
                ui_pos: [740.0, 20.0],
            },
            PresetModule {
                id: 6,
                kind: "AdsrEnv".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.055 },
                    PresetParam { id: 1, value: 0.35 },
                    PresetParam { id: 2, value: 0.75 },
                    PresetParam { id: 3, value: 0.28 },
                ],
                ui_pos: [200.0, 200.0],
            },
            PresetModule { id: 7, kind: "OutputSink".into(), params: vec![], ui_pos: [920.0, 20.0] },
        ],
        cables: vec![
            PresetCable { from_node: 2, from_port: 3, to_node: 3, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 2, from_port: 4, to_node: 3, to_port: 5, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 4, to_node: 4, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 6, to_node: 4, to_port: 5, amount: 1.0 },
            PresetCable { from_node: 6, from_port: 5, to_node: 4, to_port: 1, amount: 0.55 },
            PresetCable { from_node: 4, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 6, to_node: 5, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 5, from_port: 5, to_node: 7, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 5, from_port: 6, to_node: 7, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 6, from_port: 5, to_node: 7, to_port: 2, amount: 1.0 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "Transistor Drive".into(), target_node: 3, target_param: 0, min: 1.0, max: 12.0 },
            MacroMapping { macro_index: 1, label: "Brass Cutoff".into(), target_node: 4, target_param: 0, min: 300.0, max: 11000.0 },
            MacroMapping { macro_index: 2, label: "Detune".into(), target_node: 2, target_param: 0, min: 0.05, max: 0.9 },
            MacroMapping { macro_index: 3, label: "Chorus Mix".into(), target_node: 5, target_param: 2, min: 0.0, max: 0.85 },
        ],
    }
}

fn unleashed_8x_west_coast_fold() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "Unleashed 8x West-Coast Fold".into(),
            category: "Leads & Solos".into(),
            author: "OpenSynth Unleashed".into(),
            tags: vec!["unleashed".into(), "8x".into(), "wavefolder".into(), "buchla".into()],
            desired_voices: 8,
            target_hint: Some("desktop".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "AnalogOsc".into(),
                params: vec![
                    PresetParam { id: 0, value: 2.0 }, // Triangle into 8x wavefolder = glassy Buchla timbre
                    PresetParam { id: 1, value: 0.0 },
                ],
                ui_pos: [200.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "TubeSaturator8x".into(),
                params: vec![
                    PresetParam { id: 0, value: 7.5 },
                    PresetParam { id: 1, value: 0.62 },
                    PresetParam { id: 2, value: 3.0 }, // AnalogWavefold at 384 kHz
                    PresetParam { id: 3, value: 0.84 },
                    PresetParam { id: 4, value: 1.0 },
                ],
                ui_pos: [380.0, 20.0],
            },
            PresetModule {
                id: 4,
                kind: "Lfo".into(),
                params: vec![
                    PresetParam { id: 0, value: 1.4 },
                    PresetParam { id: 1, value: 0.45 },
                ],
                ui_pos: [200.0, 200.0],
            },
            PresetModule {
                id: 5,
                kind: "AdsrEnv".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.008 },
                    PresetParam { id: 1, value: 0.32 },
                    PresetParam { id: 2, value: 0.65 },
                    PresetParam { id: 3, value: 0.25 },
                ],
                ui_pos: [380.0, 200.0],
            },
            PresetModule { id: 6, kind: "OutputSink".into(), params: vec![], ui_pos: [600.0, 20.0] },
        ],
        cables: vec![
            PresetCable { from_node: 2, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 2, to_node: 3, to_port: 2, amount: 0.55 },
            PresetCable { from_node: 3, from_port: 4, to_node: 6, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 6, to_node: 6, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 5, from_port: 5, to_node: 6, to_port: 2, amount: 1.0 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "Fold Depth".into(), target_node: 3, target_param: 0, min: 1.5, max: 15.0 },
            MacroMapping { macro_index: 1, label: "Symmetry".into(), target_node: 3, target_param: 1, min: 0.0, max: 1.0 },
            MacroMapping { macro_index: 2, label: "Fold Tone".into(), target_node: 3, target_param: 3, min: 0.15, max: 1.0 },
            MacroMapping { macro_index: 3, label: "LFO Rate".into(), target_node: 4, target_param: 0, min: 0.2, max: 10.0 },
        ],
    }
}

fn modal_bowed_cello_string() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "Modal Bowed Cello String".into(),
            category: "MPE & Expressive".into(),
            author: "OpenSynth Unleashed".into(),
            tags: vec!["modal".into(), "physical".into(), "string".into(), "cello".into()],
            desired_voices: 8,
            target_hint: Some("desktop".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "ModalResonator".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.0 },  // String
                    PresetParam { id: 1, value: 0.22 }, // Warm gut/steel stiffness
                    PresetParam { id: 2, value: 0.36 }, // Lush sustain
                    PresetParam { id: 3, value: 0.58 }, // Warm cello brightness
                    PresetParam { id: 4, value: 0.78 }, // Continuous bow friction exciter
                    PresetParam { id: 5, value: 0.24 }, // Bow position
                    PresetParam { id: 6, value: 0.65 }, // Stereo body spread
                    PresetParam { id: 7, value: 1.0 },
                ],
                ui_pos: [240.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "TubeSaturator8x".into(),
                params: vec![
                    PresetParam { id: 0, value: 2.2 },
                    PresetParam { id: 1, value: 0.28 },
                    PresetParam { id: 2, value: 2.0 }, // TapeBias warmth
                    PresetParam { id: 3, value: 0.74 },
                    PresetParam { id: 4, value: 0.70 },
                ],
                ui_pos: [460.0, 20.0],
            },
            PresetModule {
                id: 4,
                kind: "AdsrEnv".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.09 },
                    PresetParam { id: 1, value: 0.25 },
                    PresetParam { id: 2, value: 0.85 },
                    PresetParam { id: 3, value: 0.45 },
                ],
                ui_pos: [240.0, 200.0],
            },
            PresetModule { id: 5, kind: "OutputSink".into(), params: vec![], ui_pos: [680.0, 20.0] },
        ],
        cables: vec![
            PresetCable { from_node: 2, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 2, from_port: 5, to_node: 3, to_port: 5, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 6, to_node: 5, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 5, to_node: 5, to_port: 2, amount: 1.0 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "Bow Pressure".into(), target_node: 2, target_param: 4, min: 0.1, max: 1.0 },
            MacroMapping { macro_index: 1, label: "String Stiff".into(), target_node: 2, target_param: 1, min: 0.0, max: 1.0 },
            MacroMapping { macro_index: 2, label: "Damping".into(), target_node: 2, target_param: 2, min: 0.1, max: 0.85 },
            MacroMapping { macro_index: 3, label: "Tape Warmth".into(), target_node: 3, target_param: 0, min: 1.0, max: 8.0 },
        ],
    }
}

fn modal_bamboo_wind_column() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "Modal Bamboo Wind Column".into(),
            category: "Pads & Atmos".into(),
            author: "OpenSynth Unleashed".into(),
            tags: vec!["modal".into(), "physical".into(), "wind".into(), "air-column".into()],
            desired_voices: 8,
            target_hint: Some("desktop".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "ModalResonator".into(),
                params: vec![
                    PresetParam { id: 0, value: 1.0 },  // AirColumn
                    PresetParam { id: 1, value: 0.30 }, // Hollow bamboo bore
                    PresetParam { id: 2, value: 0.45 },
                    PresetParam { id: 3, value: 0.72 },
                    PresetParam { id: 4, value: 0.85 }, // Continuous breath air jet
                    PresetParam { id: 5, value: 0.38 },
                    PresetParam { id: 6, value: 0.70 },
                    PresetParam { id: 7, value: 1.0 },
                ],
                ui_pos: [240.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "Lfo".into(),
                params: vec![
                    PresetParam { id: 0, value: 4.8 }, // Natural breath vibrato
                    PresetParam { id: 1, value: 0.25 },
                ],
                ui_pos: [240.0, 200.0],
            },
            PresetModule {
                id: 4,
                kind: "AdsrEnv".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.12 },
                    PresetParam { id: 1, value: 0.28 },
                    PresetParam { id: 2, value: 0.82 },
                    PresetParam { id: 3, value: 0.50 },
                ],
                ui_pos: [440.0, 200.0],
            },
            PresetModule { id: 5, kind: "OutputSink".into(), params: vec![], ui_pos: [520.0, 20.0] },
        ],
        cables: vec![
            PresetCable { from_node: 3, from_port: 2, to_node: 2, to_port: 2, amount: 0.35 },
            PresetCable { from_node: 2, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 2, from_port: 5, to_node: 5, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 5, to_node: 5, to_port: 2, amount: 1.0 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "Bore Morph".into(), target_node: 2, target_param: 1, min: 0.0, max: 1.0 },
            MacroMapping { macro_index: 1, label: "Breath Jet".into(), target_node: 2, target_param: 4, min: 0.15, max: 1.0 },
            MacroMapping { macro_index: 2, label: "Brightness".into(), target_node: 2, target_param: 3, min: 0.15, max: 1.0 },
            MacroMapping { macro_index: 3, label: "Vibrato".into(), target_node: 3, target_param: 0, min: 1.0, max: 8.5 },
        ],
    }
}

fn modal_tribal_tabla_membrane() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "Modal Tribal Tabla Membrane".into(),
            category: "Plucks & Arps".into(),
            author: "OpenSynth Unleashed".into(),
            tags: vec!["modal".into(), "physical".into(), "membrane".into(), "percussion".into()],
            desired_voices: 12,
            target_hint: Some("desktop".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "ModalResonator".into(),
                params: vec![
                    PresetParam { id: 0, value: 2.0 },  // Membrane (inharmonic Bessel zeros)
                    PresetParam { id: 1, value: 0.44 }, // Skin tension
                    PresetParam { id: 2, value: 0.56 }, // Snappy percussive decay
                    PresetParam { id: 3, value: 0.74 },
                    PresetParam { id: 4, value: 0.08 }, // Pure mallet strike impulse
                    PresetParam { id: 5, value: 0.34 }, // Off-center hand strike
                    PresetParam { id: 6, value: 0.62 },
                    PresetParam { id: 7, value: 1.0 },
                ],
                ui_pos: [240.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "TubeSaturator8x".into(),
                params: vec![
                    PresetParam { id: 0, value: 3.4 },
                    PresetParam { id: 1, value: 0.35 },
                    PresetParam { id: 2, value: 0.0 },
                    PresetParam { id: 3, value: 0.80 },
                    PresetParam { id: 4, value: 0.75 },
                ],
                ui_pos: [460.0, 20.0],
            },
            PresetModule { id: 4, kind: "OutputSink".into(), params: vec![], ui_pos: [680.0, 20.0] },
        ],
        cables: vec![
            PresetCable { from_node: 2, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 2, from_port: 5, to_node: 3, to_port: 5, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 4, to_node: 4, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 6, to_node: 4, to_port: 1, amount: 1.0 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "Skin Tension".into(), target_node: 2, target_param: 1, min: 0.0, max: 1.0 },
            MacroMapping { macro_index: 1, label: "Strike Pos".into(), target_node: 2, target_param: 5, min: 0.08, max: 0.92 },
            MacroMapping { macro_index: 2, label: "Decay".into(), target_node: 2, target_param: 2, min: 0.15, max: 0.90 },
            MacroMapping { macro_index: 3, label: "Tube Punch".into(), target_node: 3, target_param: 0, min: 1.0, max: 10.0 },
        ],
    }
}

fn modal_cathedral_bronze_bell() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "Modal Cathedral Bronze Bell".into(),
            category: "Bells & Glass".into(),
            author: "OpenSynth Unleashed".into(),
            tags: vec!["modal".into(), "physical".into(), "bell".into(), "solid-body".into()],
            desired_voices: 12,
            target_hint: Some("desktop".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "ModalResonator".into(),
                params: vec![
                    PresetParam { id: 0, value: 3.0 },  // SolidBody
                    PresetParam { id: 1, value: 0.92 }, // Cathedral bronze bell ratios
                    PresetParam { id: 2, value: 0.14 }, // Long majestic shimmer decay
                    PresetParam { id: 3, value: 0.82 }, // Sparkling metallic overtones
                    PresetParam { id: 4, value: 0.06 }, // Hard clapper strike
                    PresetParam { id: 5, value: 0.22 },
                    PresetParam { id: 6, value: 0.85 }, // Wide cathedral stereo modes
                    PresetParam { id: 7, value: 1.0 },
                ],
                ui_pos: [240.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "StereoReverb".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.78 },
                    PresetParam { id: 1, value: 0.40 },
                    PresetParam { id: 2, value: 0.35 },
                ],
                ui_pos: [460.0, 20.0],
            },
            PresetModule { id: 4, kind: "OutputSink".into(), params: vec![], ui_pos: [680.0, 20.0] },
        ],
        cables: vec![
            PresetCable { from_node: 2, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 2, from_port: 5, to_node: 3, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 4, to_node: 4, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 5, to_node: 4, to_port: 1, amount: 1.0 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "Bar <-> Bell".into(), target_node: 2, target_param: 1, min: 0.0, max: 1.0 },
            MacroMapping { macro_index: 1, label: "Shimmer".into(), target_node: 2, target_param: 3, min: 0.2, max: 1.0 },
            MacroMapping { macro_index: 2, label: "Ring Time".into(), target_node: 2, target_param: 2, min: 0.05, max: 0.75 },
            MacroMapping { macro_index: 3, label: "Cathedral".into(), target_node: 3, target_param: 1, min: 0.0, max: 0.80 },
        ],
    }
}

fn unleashed_hybrid_modal_tube_lead() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "Unleashed Hybrid Modal+8x Lead".into(),
            category: "Leads & Solos".into(),
            author: "OpenSynth Unleashed".into(),
            tags: vec!["unleashed".into(), "modal".into(), "8x".into(), "hybrid".into()],
            desired_voices: 8,
            target_hint: Some("desktop".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "WavetableOsc".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.35 },
                    PresetParam { id: 1, value: 0.28 },
                ],
                ui_pos: [180.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "ModalResonator".into(),
                params: vec![
                    PresetParam { id: 0, value: 3.0 },  // SolidBody glass/metal resonator excited by WavetableOsc!
                    PresetParam { id: 1, value: 0.42 },
                    PresetParam { id: 2, value: 0.48 },
                    PresetParam { id: 3, value: 0.78 },
                    PresetParam { id: 4, value: 0.25 },
                    PresetParam { id: 5, value: 0.30 },
                    PresetParam { id: 6, value: 0.72 },
                    PresetParam { id: 7, value: 0.65 },
                ],
                ui_pos: [360.0, 20.0],
            },
            PresetModule {
                id: 4,
                kind: "TubeSaturator8x".into(),
                params: vec![
                    PresetParam { id: 0, value: 4.8 },
                    PresetParam { id: 1, value: 0.40 },
                    PresetParam { id: 2, value: 0.0 },
                    PresetParam { id: 3, value: 0.78 },
                    PresetParam { id: 4, value: 0.90 },
                ],
                ui_pos: [540.0, 20.0],
            },
            PresetModule {
                id: 5,
                kind: "AdsrEnv".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.008 },
                    PresetParam { id: 1, value: 0.28 },
                    PresetParam { id: 2, value: 0.75 },
                    PresetParam { id: 3, value: 0.28 },
                ],
                ui_pos: [180.0, 200.0],
            },
            PresetModule { id: 6, kind: "OutputSink".into(), params: vec![], ui_pos: [740.0, 20.0] },
        ],
        cables: vec![
            PresetCable { from_node: 2, from_port: 4, to_node: 3, to_port: 0, amount: 0.85 },
            PresetCable { from_node: 3, from_port: 4, to_node: 4, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 5, to_node: 4, to_port: 5, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 4, to_node: 6, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 6, to_node: 6, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 5, from_port: 5, to_node: 6, to_port: 2, amount: 1.0 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "Modal Mix".into(), target_node: 3, target_param: 7, min: 0.0, max: 1.0 },
            MacroMapping { macro_index: 1, label: "8x Tube Drive".into(), target_node: 4, target_param: 0, min: 1.0, max: 14.0 },
            MacroMapping { macro_index: 2, label: "Glass Stiff".into(), target_node: 3, target_param: 1, min: 0.0, max: 1.0 },
            MacroMapping { macro_index: 3, label: "WT Morph".into(), target_node: 2, target_param: 0, min: 0.0, max: 1.0 },
        ],
    }
}
