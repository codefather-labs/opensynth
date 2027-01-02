//! 8 studio-ready Massive-grade factory presets showcasing 8-frame wavetable morphing + bend,
//! 7-voice stereo unison, dual-ADSR modulation, Moog/SVF filtering, Dimension Chorus,
//! musical Ping-Pong Delay, and lush StereoReverb.

use crate::{MacroMapping, Preset, PresetCable, PresetMetadata, PresetModule, PresetParam, SCHEMA_VERSION};

pub fn flagship_presets() -> Vec<Preset> {
    vec![
        massive_neuro_reese(),
        minimoog_9k_bass(),
        roland_jp_supersaw(),
        retrowave_juno_brass(),
        massive_wavetable_growl(),
        blade_runner_cs80_pad(),
        acid_303_pluck(),
        microfreak_expressive_pad(),
    ]
}

/// Full 360-preset studio library (8 flagship + 292 M3 studio + 20 M4 FX + 40 Iconic Legends & Hits).
pub fn factory_presets() -> Vec<Preset> {
    let mut all = flagship_presets();
    all.extend(crate::library::expanded_library_presets());
    all.extend(crate::m4_presets::m4_effector_presets());
    all.extend(crate::legends::legendary_presets());
    all.extend(crate::unleashed::unleashed_stage_a_presets());
    all
}

/// 1. Massive Neuro Reese: 7v Stereo Wavetable Growl + Bend + Sub -> Dual Filter -> Wavefolder -> Dimension Chorus -> Output
pub fn massive_neuro_reese() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "Massive Neuro Reese".into(),
            category: "Growl & Neuro".into(),
            author: "OpenSynth Factory".into(),
            tags: vec!["bass".into(), "reese".into(), "massive".into(), "neuro".into()],
            desired_voices: 8,
            target_hint: Some("desktop".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "WavetableOsc".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.72 },  // Neuro Reese Growl frame (frame 5)
                    PresetParam { id: 1, value: 0.62 },  // Lush 7-voice stereo unison detune
                    PresetParam { id: 2, value: -12.0 }, // Deep bass octave
                    PresetParam { id: 3, value: 0.42 },  // Massive Bend+ phase warp
                    PresetParam { id: 4, value: 0.55 },  // Chest-rattling -1 oct sub
                ],
                ui_pos: [240.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "Lfo".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.65 }, // Slow breathing Reese movement
                    PresetParam { id: 1, value: 0.55 },
                    PresetParam { id: 2, value: 0.0 },
                ],
                ui_pos: [20.0, 220.0],
            },
            PresetModule {
                id: 4,
                kind: "AdsrEnv".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.008 },
                    PresetParam { id: 1, value: 0.35 },
                    PresetParam { id: 2, value: 0.85 },
                    PresetParam { id: 3, value: 0.28 },
                    PresetParam { id: 4, value: 0.45 },
                ],
                ui_pos: [240.0, 220.0],
            },
            PresetModule {
                id: 5,
                kind: "MoogLadderFilter".into(),
                params: vec![
                    PresetParam { id: 0, value: 980.0 },
                    PresetParam { id: 1, value: 0.36 },
                    PresetParam { id: 2, value: 1.45 },
                    PresetParam { id: 3, value: 0.40 },
                    PresetParam { id: 4, value: 0.85 },
                    PresetParam { id: 5, value: 0.22 },
                ],
                ui_pos: [460.0, 20.0],
            },
            PresetModule {
                id: 6,
                kind: "AttenuverterMix".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.95 },
                    PresetParam { id: 2, value: 0.0 },
                    PresetParam { id: 3, value: 0.10 }, // Subtle clean analog warmth
                ],
                ui_pos: [680.0, 20.0],
            },
            PresetModule {
                id: 7,
                kind: "HarmonicExciter".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.42 }, // Tube even harmonics
                    PresetParam { id: 1, value: 0.34 }, // Tape odd bite
                    PresetParam { id: 2, value: 0.28 }, // Studio air
                    PresetParam { id: 3, value: 0.45 }, // Sub warmth
                    PresetParam { id: 4, value: 0.55 }, // Mix
                ],
                ui_pos: [460.0, 220.0],
            },
            PresetModule {
                id: 8,
                kind: "BbdChorus".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.45 },
                    PresetParam { id: 1, value: 0.72 },
                    PresetParam { id: 2, value: 0.48 }, // Massive Dimension Expander width
                ],
                ui_pos: [680.0, 220.0],
            },
            PresetModule {
                id: 9,
                kind: "OutputSink".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.95 },
                    PresetParam { id: 1, value: 0.10 }, // Clean studio headroom
                    PresetParam { id: 2, value: 0.55 }, // Clean M/S stereo width
                    PresetParam { id: 3, value: 0.0 },
                ],
                ui_pos: [900.0, 120.0],
            },
        ],
        cables: vec![
            PresetCable { from_node: 1, from_port: 4, to_node: 4, to_port: 0, amount: 1.0 },
            // LFO -> Wavetable Morph & Filter Cutoff
            PresetCable { from_node: 3, from_port: 2, to_node: 2, to_port: 1, amount: 0.14 },
            PresetCable { from_node: 3, from_port: 2, to_node: 5, to_port: 1, amount: 0.45 },
            // Env -> VCA & Filter punch
            PresetCable { from_node: 4, from_port: 5, to_node: 6, to_port: 2, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 5, to_node: 5, to_port: 1, amount: 0.75 },
            // TRUE STEREO Audio: WT (L+R) -> Ladder (L+R) -> VCA (L+R) -> HarmonicExciter (L+R) -> Dimension Chorus -> Output
            PresetCable { from_node: 2, from_port: 3, to_node: 5, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 2, from_port: 4, to_node: 5, to_port: 5, amount: 1.0 },
            PresetCable { from_node: 5, from_port: 4, to_node: 6, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 5, from_port: 6, to_node: 6, to_port: 4, amount: 1.0 },
            PresetCable { from_node: 6, from_port: 3, to_node: 7, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 6, from_port: 5, to_node: 7, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 7, from_port: 6, to_node: 8, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 8, from_port: 5, to_node: 9, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 8, from_port: 6, to_node: 9, to_port: 1, amount: 1.0 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "Reese Bite".into(), target_node: 5, target_param: 0, min: 180.0, max: 7500.0 },
            MacroMapping { macro_index: 1, label: "WT Morph".into(), target_node: 2, target_param: 0, min: 0.0, max: 1.0 },
            MacroMapping { macro_index: 2, label: "Chorus Width".into(), target_node: 8, target_param: 2, min: 0.0, max: 0.9 },
            MacroMapping { macro_index: 3, label: "LFO Motion".into(), target_node: 3, target_param: 0, min: 0.1, max: 8.0 },
        ],
    }
}

/// 2. Minimoog 9K Bass: Twin-VCO AnalogOsc + Fatness + Sub + Dual ADSR (Amp + Filter) + 24dB Ladder + Room Reverb
pub fn minimoog_9k_bass() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "Minimoog 9K Fat Sub".into(),
            category: "Bass & Sub".into(),
            author: "OpenSynth Factory".into(),
            tags: vec!["bass".into(), "analog".into(), "minimoog".into()],
            desired_voices: 4,
            target_hint: Some("mcu".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "AnalogOsc".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.22 },  // fat saw-square blend
                    PresetParam { id: 1, value: -12.0 }, // -1 octave bass
                    PresetParam { id: 2, value: 0.38 },  // punchy pulse width
                    PresetParam { id: 3, value: 0.62 },  // thick sub
                    PresetParam { id: 4, value: 0.25 },  // analog drift
                    PresetParam { id: 6, value: 0.58 },  // twin VCO analog fatness
                ],
                ui_pos: [240.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "AdsrEnv".into(), // Amp Env
                params: vec![
                    PresetParam { id: 0, value: 0.004 },
                    PresetParam { id: 1, value: 0.28 },
                    PresetParam { id: 2, value: 0.78 },
                    PresetParam { id: 3, value: 0.22 },
                    PresetParam { id: 4, value: 0.55 },
                ],
                ui_pos: [240.0, 220.0],
            },
            PresetModule {
                id: 7,
                kind: "AdsrEnv".into(), // Dedicated snappy Filter Env!
                params: vec![
                    PresetParam { id: 0, value: 0.003 },
                    PresetParam { id: 1, value: 0.16 },
                    PresetParam { id: 2, value: 0.18 },
                    PresetParam { id: 3, value: 0.14 },
                    PresetParam { id: 4, value: 0.85 },
                ],
                ui_pos: [20.0, 220.0],
            },
            PresetModule {
                id: 4,
                kind: "MoogLadderFilter".into(),
                params: vec![
                    PresetParam { id: 0, value: 380.0 },
                    PresetParam { id: 1, value: 0.36 },
                    PresetParam { id: 2, value: 1.35 },
                    PresetParam { id: 3, value: 0.35 },
                    PresetParam { id: 4, value: 1.0 },
                    PresetParam { id: 5, value: 0.22 },
                ],
                ui_pos: [480.0, 20.0],
            },
            PresetModule {
                id: 5,
                kind: "AttenuverterMix".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.95 },
                    PresetParam { id: 2, value: 0.0 },
                    PresetParam { id: 3, value: 0.08 },
                ],
                ui_pos: [720.0, 20.0],
            },
            PresetModule {
                id: 8,
                kind: "StereoReverb".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.42 },
                    PresetParam { id: 1, value: 0.45 },
                    PresetParam { id: 2, value: 0.55 },
                    PresetParam { id: 3, value: 0.18 }, // tight studio room glue
                ],
                ui_pos: [720.0, 220.0],
            },
            PresetModule {
                id: 6,
                kind: "OutputSink".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.95 },
                    PresetParam { id: 1, value: 0.12 },
                    PresetParam { id: 2, value: 0.32 },
                    PresetParam { id: 3, value: 0.01 },
                ],
                ui_pos: [940.0, 20.0],
            },
        ],
        cables: vec![
            PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 1, from_port: 4, to_node: 7, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 2, from_port: 4, to_node: 4, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 5, from_port: 3, to_node: 8, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 8, from_port: 4, to_node: 6, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 8, from_port: 5, to_node: 6, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 5, to_node: 5, to_port: 2, amount: 1.0 },
            PresetCable { from_node: 7, from_port: 5, to_node: 4, to_port: 1, amount: 1.45 },
            PresetCable { from_node: 1, from_port: 2, to_node: 4, to_port: 2, amount: 0.35 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "Filter Cutoff".into(), target_node: 4, target_param: 0, min: 80.0, max: 6000.0 },
            MacroMapping { macro_index: 1, label: "VCO Fatness".into(), target_node: 2, target_param: 6, min: 0.0, max: 1.0 },
            MacroMapping { macro_index: 2, label: "Room Reverb".into(), target_node: 8, target_param: 3, min: 0.0, max: 0.7 },
            MacroMapping { macro_index: 3, label: "Ladder Drive".into(), target_node: 4, target_param: 2, min: 0.8, max: 3.5 },
        ],
    }
}

/// 3. Roland JP-90s Supersaw: 7-Saw Stack -> Bright SVF -> Dimension Chorus -> Musical Ping-Pong Delay -> Lush Hall Reverb
pub fn roland_jp_supersaw() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "Roland JP-90s Supersaw".into(),
            category: "Leads & Solos".into(),
            author: "OpenSynth Factory".into(),
            tags: vec!["lead".into(), "supersaw".into(), "roland".into(), "trance".into()],
            desired_voices: 16,
            target_hint: Some("desktop".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "SupersawOsc".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.62 },
                    PresetParam { id: 1, value: 0.92 },
                ],
                ui_pos: [240.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "AdsrEnv".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.012 },
                    PresetParam { id: 1, value: 0.38 },
                    PresetParam { id: 2, value: 0.82 },
                    PresetParam { id: 3, value: 0.65 },
                    PresetParam { id: 4, value: 0.45 },
                ],
                ui_pos: [240.0, 220.0],
            },
            PresetModule {
                id: 4,
                kind: "SvfFilter".into(),
                params: vec![
                    PresetParam { id: 0, value: 4800.0 },
                    PresetParam { id: 1, value: 0.20 },
                    PresetParam { id: 2, value: 1.0 },
                    PresetParam { id: 3, value: 0.0 },
                ],
                ui_pos: [460.0, 20.0],
            },
            PresetModule {
                id: 5,
                kind: "AttenuverterMix".into(),
                params: vec![
                    PresetParam { id: 0, value: 1.25 },
                    PresetParam { id: 2, value: 0.0 },
                    PresetParam { id: 3, value: 0.0 },
                ],
                ui_pos: [680.0, 20.0],
            },
            PresetModule {
                id: 6,
                kind: "BbdChorus".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.65 },
                    PresetParam { id: 1, value: 0.78 },
                    PresetParam { id: 2, value: 0.58 },
                ],
                ui_pos: [460.0, 220.0],
            },
            PresetModule {
                id: 7,
                kind: "StereoDelay".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.24 }, // Musical 1/8th ping-pong echo
                    PresetParam { id: 1, value: 0.42 },
                    PresetParam { id: 2, value: 0.30 },
                ],
                ui_pos: [680.0, 220.0],
            },
            PresetModule {
                id: 9,
                kind: "StereoReverb".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.84 },
                    PresetParam { id: 1, value: 0.82 },
                    PresetParam { id: 2, value: 0.30 },
                    PresetParam { id: 3, value: 0.38 },
                ],
                ui_pos: [900.0, 220.0],
            },
            PresetModule {
                id: 8,
                kind: "OutputSink".into(),
                params: vec![
                    PresetParam { id: 0, value: 1.15 },
                    PresetParam { id: 1, value: 0.05 },
                    PresetParam { id: 2, value: 0.62 },
                    PresetParam { id: 3, value: 0.01 },
                ],
                ui_pos: [900.0, 20.0],
            },
        ],
        cables: vec![
            PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 2, from_port: 3, to_node: 4, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 2, from_port: 4, to_node: 4, to_port: 5, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 6, to_node: 5, to_port: 4, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 5, to_node: 5, to_port: 2, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 5, to_node: 4, to_port: 1, amount: 0.55 },
            PresetCable { from_node: 5, from_port: 3, to_node: 6, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 5, from_port: 5, to_node: 6, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 6, from_port: 5, to_node: 7, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 6, from_port: 6, to_node: 7, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 7, from_port: 4, to_node: 9, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 7, from_port: 5, to_node: 9, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 9, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 9, from_port: 5, to_node: 8, to_port: 1, amount: 1.0 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "SVF Brightness".into(), target_node: 4, target_param: 0, min: 400.0, max: 12000.0 },
            MacroMapping { macro_index: 1, label: "Saw Detune".into(), target_node: 2, target_param: 0, min: 0.05, max: 0.95 },
            MacroMapping { macro_index: 2, label: "Hall Space".into(), target_node: 9, target_param: 3, min: 0.0, max: 0.75 },
            MacroMapping { macro_index: 3, label: "Echo Mix".into(), target_node: 7, target_param: 2, min: 0.0, max: 0.65 },
        ],
    }
}

/// 4. Retrowave Juno Brass: PWM AnalogOsc + Slow LFO -> PW + Warm Ladder + Juno Chorus + Lush Hall Reverb
pub fn retrowave_juno_brass() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "Retrowave Juno Brass".into(),
            category: "Keys & Brass".into(),
            author: "OpenSynth Factory".into(),
            tags: vec!["synthwave".into(), "retrowave".into(), "juno".into(), "brass".into()],
            desired_voices: 12,
            target_hint: Some("desktop".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "AnalogOsc".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.55 }, // Warm saw + pulse blend
                    PresetParam { id: 1, value: 0.0 },
                    PresetParam { id: 2, value: 0.45 },
                    PresetParam { id: 3, value: 0.30 },
                    PresetParam { id: 4, value: 0.14 }, // Subtle in-tune vintage drift
                    PresetParam { id: 6, value: 0.35 }, // Clean twin VCO warmth
                ],
                ui_pos: [240.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "Lfo".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.28 }, // Lush slow PWM chorus sweep
                    PresetParam { id: 1, value: 0.85 },
                    PresetParam { id: 2, value: 0.0 },
                ],
                ui_pos: [20.0, 220.0],
            },
            PresetModule {
                id: 4,
                kind: "AdsrEnv".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.055 }, // Classic brass swell attack
                    PresetParam { id: 1, value: 0.42 },
                    PresetParam { id: 2, value: 0.78 },
                    PresetParam { id: 3, value: 0.55 },
                    PresetParam { id: 4, value: 0.40 },
                ],
                ui_pos: [240.0, 220.0],
            },
            PresetModule {
                id: 5,
                kind: "MoogLadderFilter".into(),
                params: vec![
                    PresetParam { id: 0, value: 1150.0 },
                    PresetParam { id: 1, value: 0.24 },
                    PresetParam { id: 2, value: 1.20 },
                    PresetParam { id: 3, value: 0.55 },
                    PresetParam { id: 4, value: 0.70 },
                    PresetParam { id: 5, value: 0.18 },
                ],
                ui_pos: [460.0, 20.0],
            },
            PresetModule {
                id: 6,
                kind: "AttenuverterMix".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.92 },
                    PresetParam { id: 2, value: 0.0 },
                    PresetParam { id: 3, value: 0.05 },
                ],
                ui_pos: [680.0, 20.0],
            },
            PresetModule {
                id: 7,
                kind: "BbdChorus".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.52 },
                    PresetParam { id: 1, value: 0.82 },
                    PresetParam { id: 2, value: 0.62 },
                ],
                ui_pos: [460.0, 220.0],
            },
            PresetModule {
                id: 8,
                kind: "StereoReverb".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.88 },
                    PresetParam { id: 1, value: 0.84 },
                    PresetParam { id: 2, value: 0.35 },
                    PresetParam { id: 3, value: 0.42 },
                ],
                ui_pos: [680.0, 220.0],
            },
            PresetModule {
                id: 9,
                kind: "OutputSink".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.90 },
                    PresetParam { id: 1, value: 0.12 }, // Clean retro warmth
                    PresetParam { id: 2, value: 0.58 },
                    PresetParam { id: 3, value: 0.02 },
                ],
                ui_pos: [900.0, 120.0],
            },
        ],
        cables: vec![
            PresetCable { from_node: 1, from_port: 4, to_node: 4, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 2, to_node: 2, to_port: 2, amount: 0.75 },
            PresetCable { from_node: 2, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 5, to_node: 5, to_port: 1, amount: 1.05 },
            PresetCable { from_node: 5, from_port: 4, to_node: 6, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 5, to_node: 6, to_port: 2, amount: 1.0 },
            PresetCable { from_node: 6, from_port: 3, to_node: 7, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 7, from_port: 6, to_node: 8, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 8, from_port: 4, to_node: 9, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 8, from_port: 5, to_node: 9, to_port: 1, amount: 1.0 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "Brass Cutoff".into(), target_node: 5, target_param: 0, min: 220.0, max: 7000.0 },
            MacroMapping { macro_index: 1, label: "Pulse Width".into(), target_node: 2, target_param: 2, min: 0.1, max: 0.9 },
            MacroMapping { macro_index: 2, label: "Juno Hall".into(), target_node: 8, target_param: 3, min: 0.0, max: 0.75 },
            MacroMapping { macro_index: 3, label: "Chorus Depth".into(), target_node: 7, target_param: 1, min: 0.0, max: 1.0 },
        ],
    }
}

/// 5. Modern Talking Growl (Massive Wavetable Growl): Vocal Formant WT + FM -> Bandpass SVF + Ladder + Wavefolder + Reverb
pub fn massive_wavetable_growl() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "Modern Talking Growl".into(),
            category: "Growl & Neuro".into(),
            author: "OpenSynth Factory".into(),
            tags: vec!["bass".into(), "wavetable".into(), "massive".into(), "dubstep".into()],
            desired_voices: 8,
            target_hint: Some("android".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "WavetableOsc".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.44 },  // Modern Talking Vocal Formant frame (frame 3)
                    PresetParam { id: 1, value: 0.48 },  // 7v stereo unison
                    PresetParam { id: 2, value: -12.0 },
                    PresetParam { id: 3, value: 0.55 },  // Bend+ mouth formant bite
                    PresetParam { id: 4, value: 0.45 },  // Heavy sub
                ],
                ui_pos: [240.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "FmOsc".into(),
                params: vec![
                    PresetParam { id: 0, value: 3.0 },
                    PresetParam { id: 1, value: 3.2 },
                    PresetParam { id: 2, value: 0.30 },
                ],
                ui_pos: [240.0, 220.0],
            },
            PresetModule {
                id: 4,
                kind: "Lfo".into(),
                params: vec![
                    PresetParam { id: 0, value: 3.5 },
                    PresetParam { id: 1, value: 0.90 },
                    PresetParam { id: 2, value: 0.0 },
                ],
                ui_pos: [20.0, 220.0],
            },
            PresetModule {
                id: 5,
                kind: "AdsrEnv".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.015 },
                    PresetParam { id: 1, value: 0.30 },
                    PresetParam { id: 2, value: 0.85 },
                    PresetParam { id: 3, value: 0.25 },
                    PresetParam { id: 4, value: 0.45 },
                ],
                ui_pos: [460.0, 220.0],
            },
            PresetModule {
                id: 6,
                kind: "AttenuverterMix".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.90 },
                    PresetParam { id: 1, value: 0.45 },
                    PresetParam { id: 2, value: 0.0 },
                    PresetParam { id: 3, value: 0.12 },
                ],
                ui_pos: [460.0, 20.0],
            },
            PresetModule {
                id: 7,
                kind: "SvfFilter".into(),
                params: vec![
                    PresetParam { id: 0, value: 1200.0 },
                    PresetParam { id: 1, value: 0.55 },
                    PresetParam { id: 2, value: 1.35 },
                    PresetParam { id: 3, value: 1.0 }, // Resonant bandpass talking formant!
                ],
                ui_pos: [680.0, 20.0],
            },
            PresetModule {
                id: 8,
                kind: "MoogLadderFilter".into(),
                params: vec![
                    PresetParam { id: 0, value: 2800.0 },
                    PresetParam { id: 1, value: 0.32 },
                    PresetParam { id: 2, value: 1.65 },
                    PresetParam { id: 5, value: 0.25 },
                ],
                ui_pos: [900.0, 20.0],
            },
            PresetModule {
                id: 9,
                kind: "OverdriveWavefolder".into(),
                params: vec![
                    PresetParam { id: 0, value: 1.85 },
                    PresetParam { id: 1, value: 0.15 },
                    PresetParam { id: 2, value: 0.35 },
                ],
                ui_pos: [680.0, 220.0],
            },
            PresetModule {
                id: 11,
                kind: "StereoReverb".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.52 },
                    PresetParam { id: 1, value: 0.55 },
                    PresetParam { id: 2, value: 0.45 },
                    PresetParam { id: 3, value: 0.22 },
                ],
                ui_pos: [900.0, 220.0],
            },
            PresetModule {
                id: 10,
                kind: "OutputSink".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.95 },
                    PresetParam { id: 1, value: 0.12 },
                    PresetParam { id: 2, value: 0.45 },
                    PresetParam { id: 3, value: 0.01 },
                ],
                ui_pos: [1100.0, 120.0],
            },
        ],
        cables: vec![
            PresetCable { from_node: 1, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 2, to_node: 5, to_port: 1, amount: 0.04 },
            PresetCable { from_node: 4, from_port: 2, to_node: 2, to_port: 1, amount: 0.22 },
            PresetCable { from_node: 4, from_port: 2, to_node: 7, to_port: 1, amount: 0.75 },
            PresetCable { from_node: 2, from_port: 3, to_node: 6, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 4, to_node: 6, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 5, from_port: 5, to_node: 6, to_port: 2, amount: 1.0 },
            PresetCable { from_node: 6, from_port: 3, to_node: 7, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 7, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 8, from_port: 4, to_node: 9, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 9, from_port: 3, to_node: 11, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 11, from_port: 4, to_node: 10, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 11, from_port: 5, to_node: 10, to_port: 1, amount: 1.0 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "Formant Freq".into(), target_node: 7, target_param: 0, min: 280.0, max: 4500.0 },
            MacroMapping { macro_index: 1, label: "WT Morph".into(), target_node: 2, target_param: 0, min: 0.0, max: 1.0 },
            MacroMapping { macro_index: 2, label: "Growl Drive".into(), target_node: 9, target_param: 0, min: 1.0, max: 4.5 },
            MacroMapping { macro_index: 3, label: "Wobble Rate".into(), target_node: 4, target_param: 0, min: 0.5, max: 12.0 },
        ],
    }
}

/// 6. Blade Runner CS-80 Pad: Lush Slow-Bloom 7v Stereo Wavetable + Ladder -> Ping-Pong Delay -> Giant Hall Reverb
pub fn blade_runner_cs80_pad() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "Blade Runner CS-80 Pad".into(),
            category: "Pads & Atmos".into(),
            author: "OpenSynth Factory".into(),
            tags: vec!["pad".into(), "cinematic".into(), "cs80".into(), "reverb".into()],
            desired_voices: 12,
            target_hint: Some("desktop".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "WavetableOsc".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.18 }, // Rich warm analog saw
                    PresetParam { id: 1, value: 0.38 }, // Lush in-tune 7-voice shimmer
                    PresetParam { id: 2, value: 0.0 },
                    PresetParam { id: 3, value: -0.15 },
                    PresetParam { id: 4, value: 0.25 },
                ],
                ui_pos: [240.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "AdsrEnv".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.10 }, // Lush cinematic swell
                    PresetParam { id: 1, value: 0.65 },
                    PresetParam { id: 2, value: 0.88 },
                    PresetParam { id: 3, value: 1.4 },
                    PresetParam { id: 4, value: 0.35 },
                ],
                ui_pos: [240.0, 220.0],
            },
            PresetModule {
                id: 4,
                kind: "MoogLadderFilter".into(),
                params: vec![
                    PresetParam { id: 0, value: 920.0 },
                    PresetParam { id: 1, value: 0.26 },
                    PresetParam { id: 2, value: 1.25 },
                    PresetParam { id: 3, value: 0.50 },
                    PresetParam { id: 4, value: 0.65 },
                    PresetParam { id: 5, value: 0.12 },
                ],
                ui_pos: [460.0, 20.0],
            },
            PresetModule {
                id: 5,
                kind: "AttenuverterMix".into(),
                params: vec![
                    PresetParam { id: 0, value: 1.20 },
                    PresetParam { id: 2, value: 0.0 },
                    PresetParam { id: 3, value: 0.0 },
                ],
                ui_pos: [680.0, 20.0],
            },
            PresetModule {
                id: 6,
                kind: "StereoDelay".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.28 },
                    PresetParam { id: 1, value: 0.48 },
                    PresetParam { id: 2, value: 0.32 },
                ],
                ui_pos: [460.0, 220.0],
            },
            PresetModule {
                id: 7,
                kind: "StereoReverb".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.96 }, // Massive cathedral hall
                    PresetParam { id: 1, value: 0.90 },
                    PresetParam { id: 2, value: 0.28 },
                    PresetParam { id: 3, value: 0.58 },
                ],
                ui_pos: [680.0, 220.0],
            },
            PresetModule {
                id: 8,
                kind: "OutputSink".into(),
                params: vec![
                    PresetParam { id: 0, value: 1.20 },
                    PresetParam { id: 1, value: 0.08 },
                    PresetParam { id: 2, value: 0.68 },
                    PresetParam { id: 3, value: 0.02 },
                ],
                ui_pos: [900.0, 120.0],
            },
        ],
        cables: vec![
            PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 1, from_port: 2, to_node: 4, to_port: 1, amount: 0.85 },
            PresetCable { from_node: 3, from_port: 5, to_node: 4, to_port: 1, amount: 0.95 },
            PresetCable { from_node: 2, from_port: 3, to_node: 4, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 5, to_node: 5, to_port: 2, amount: 1.0 },
            PresetCable { from_node: 5, from_port: 3, to_node: 6, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 6, from_port: 4, to_node: 7, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 6, from_port: 5, to_node: 7, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 7, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 1, amount: 1.0 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "Pad Cutoff".into(), target_node: 4, target_param: 0, min: 200.0, max: 7500.0 },
            MacroMapping { macro_index: 1, label: "Shimmer Morph".into(), target_node: 2, target_param: 0, min: 0.0, max: 0.9 },
            MacroMapping { macro_index: 2, label: "Cathedral Mix".into(), target_node: 7, target_param: 3, min: 0.0, max: 0.85 },
            MacroMapping { macro_index: 3, label: "Echo Mix".into(), target_node: 6, target_param: 2, min: 0.0, max: 0.65 },
        ],
    }
}

/// 7. Acid 303 Resonant Pluck: Snappy Exponential Filter Env + High-Res Ladder + Overdrive + Ping-Pong Delay
pub fn acid_303_pluck() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "Acid 303 Resonant Pluck".into(),
            category: "Plucks & Arps".into(),
            author: "OpenSynth Factory".into(),
            tags: vec!["acid".into(), "303".into(), "pluck".into(), "techno".into()],
            desired_voices: 8,
            target_hint: Some("android".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "AnalogOsc".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.35 },
                    PresetParam { id: 1, value: -12.0 },
                    PresetParam { id: 2, value: 0.25 },
                    PresetParam { id: 3, value: 0.25 },
                    PresetParam { id: 6, value: 0.20 },
                ],
                ui_pos: [240.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "AdsrEnv".into(), // Snappy pluck amp
                params: vec![
                    PresetParam { id: 0, value: 0.002 },
                    PresetParam { id: 1, value: 0.24 },
                    PresetParam { id: 2, value: 0.22 },
                    PresetParam { id: 3, value: 0.16 },
                    PresetParam { id: 4, value: 0.90 },
                ],
                ui_pos: [240.0, 220.0],
            },
            PresetModule {
                id: 4,
                kind: "MoogLadderFilter".into(),
                params: vec![
                    PresetParam { id: 0, value: 260.0 },
                    PresetParam { id: 1, value: 0.72 }, // Clean squelchy 303 resonance
                    PresetParam { id: 2, value: 1.55 },
                    PresetParam { id: 3, value: 0.45 },
                    PresetParam { id: 4, value: 0.90 },
                    PresetParam { id: 5, value: 0.22 },
                ],
                ui_pos: [460.0, 20.0],
            },
            PresetModule {
                id: 5,
                kind: "AttenuverterMix".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.95 },
                    PresetParam { id: 2, value: 0.0 },
                    PresetParam { id: 3, value: 0.12 },
                ],
                ui_pos: [680.0, 20.0],
            },
            PresetModule {
                id: 6,
                kind: "OverdriveWavefolder".into(),
                params: vec![
                    PresetParam { id: 0, value: 1.65 },
                    PresetParam { id: 1, value: 0.05 },
                    PresetParam { id: 2, value: 0.22 },
                ],
                ui_pos: [460.0, 220.0],
            },
            PresetModule {
                id: 7,
                kind: "StereoDelay".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.18 },
                    PresetParam { id: 1, value: 0.50 },
                    PresetParam { id: 2, value: 0.36 },
                ],
                ui_pos: [680.0, 220.0],
            },
            PresetModule {
                id: 8,
                kind: "OutputSink".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.95 },
                    PresetParam { id: 1, value: 0.10 },
                    PresetParam { id: 2, value: 0.48 },
                    PresetParam { id: 3, value: 0.01 },
                ],
                ui_pos: [900.0, 120.0],
            },
        ],
        cables: vec![
            PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 2, from_port: 4, to_node: 4, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 5, to_node: 4, to_port: 1, amount: 1.85 },
            PresetCable { from_node: 4, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 5, to_node: 5, to_port: 2, amount: 1.0 },
            PresetCable { from_node: 5, from_port: 3, to_node: 6, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 6, from_port: 3, to_node: 7, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 7, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 1, amount: 1.0 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "303 Cutoff".into(), target_node: 4, target_param: 0, min: 100.0, max: 5000.0 },
            MacroMapping { macro_index: 1, label: "Resonance".into(), target_node: 4, target_param: 1, min: 0.1, max: 0.92 },
            MacroMapping { macro_index: 2, label: "Delay Mix".into(), target_node: 7, target_param: 2, min: 0.0, max: 0.7 },
            MacroMapping { macro_index: 3, label: "Acid Drive".into(), target_node: 6, target_param: 0, min: 1.0, max: 4.0 },
        ],
    }
}

/// 8. MicroFreak Expressive Glass: FM Glass Wavetable + Full MPE X/Y/Z + Dimension Chorus + Lush Reverb
pub fn microfreak_expressive_pad() -> Preset {
    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: "MicroFreak Expressive Glass".into(),
            category: "MPE & Expressive".into(),
            author: "OpenSynth Factory".into(),
            tags: vec!["pad".into(), "mpe".into(), "microfreak".into(), "glass".into()],
            desired_voices: 12,
            target_hint: Some("android".into()),
        },
        modules: vec![
            PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![], ui_pos: [20.0, 20.0] },
            PresetModule {
                id: 2,
                kind: "WavetableOsc".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.84 }, // FM Glass Bell frame (frame 6)
                    PresetParam { id: 1, value: 0.36 }, // Crisp in-tune 7v stereo spread
                    PresetParam { id: 2, value: 0.0 },
                    PresetParam { id: 3, value: 0.20 },
                    PresetParam { id: 4, value: 0.20 },
                ],
                ui_pos: [240.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "AdsrEnv".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.06 },
                    PresetParam { id: 1, value: 0.48 },
                    PresetParam { id: 2, value: 0.82 },
                    PresetParam { id: 3, value: 0.95 },
                    PresetParam { id: 4, value: 0.45 },
                ],
                ui_pos: [240.0, 220.0],
            },
            PresetModule {
                id: 4,
                kind: "SvfFilter".into(),
                params: vec![
                    PresetParam { id: 0, value: 1600.0 },
                    PresetParam { id: 1, value: 0.28 },
                    PresetParam { id: 2, value: 1.0 },
                    PresetParam { id: 3, value: 0.0 },
                ],
                ui_pos: [460.0, 20.0],
            },
            PresetModule {
                id: 5,
                kind: "AttenuverterMix".into(),
                params: vec![
                    PresetParam { id: 0, value: 1.25 },
                    PresetParam { id: 2, value: 0.0 },
                    PresetParam { id: 3, value: 0.0 },
                ],
                ui_pos: [680.0, 20.0],
            },
            PresetModule {
                id: 6,
                kind: "BbdChorus".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.45 },
                    PresetParam { id: 1, value: 0.80 },
                    PresetParam { id: 2, value: 0.58 },
                ],
                ui_pos: [460.0, 220.0],
            },
            PresetModule {
                id: 8,
                kind: "StereoReverb".into(),
                params: vec![
                    PresetParam { id: 0, value: 0.90 },
                    PresetParam { id: 1, value: 0.86 },
                    PresetParam { id: 2, value: 0.25 },
                    PresetParam { id: 3, value: 0.48 },
                ],
                ui_pos: [680.0, 220.0],
            },
            PresetModule {
                id: 7,
                kind: "OutputSink".into(),
                params: vec![
                    PresetParam { id: 0, value: 1.25 },
                    PresetParam { id: 1, value: 0.05 },
                    PresetParam { id: 2, value: 0.65 },
                    PresetParam { id: 3, value: 0.01 },
                ],
                ui_pos: [900.0, 120.0],
            },
        ],
        cables: vec![
            PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 1, from_port: 1, to_node: 2, to_port: 1, amount: 0.75 },
            PresetCable { from_node: 1, from_port: 2, to_node: 4, to_port: 1, amount: 1.15 },
            PresetCable { from_node: 1, from_port: 2, to_node: 4, to_port: 2, amount: 0.35 },
            PresetCable { from_node: 2, from_port: 3, to_node: 4, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 4, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 3, from_port: 5, to_node: 5, to_port: 2, amount: 1.0 },
            PresetCable { from_node: 5, from_port: 3, to_node: 6, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 6, from_port: 5, to_node: 8, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 6, from_port: 6, to_node: 8, to_port: 1, amount: 1.0 },
            PresetCable { from_node: 8, from_port: 4, to_node: 7, to_port: 0, amount: 1.0 },
            PresetCable { from_node: 8, from_port: 5, to_node: 7, to_port: 1, amount: 1.0 },
        ],
        macros: vec![
            MacroMapping { macro_index: 0, label: "Glass Cutoff".into(), target_node: 4, target_param: 0, min: 300.0, max: 11000.0 },
            MacroMapping { macro_index: 1, label: "Glass Morph".into(), target_node: 2, target_param: 0, min: 0.0, max: 1.0 },
            MacroMapping { macro_index: 2, label: "Hall Reverb".into(), target_node: 8, target_param: 3, min: 0.0, max: 0.85 },
            MacroMapping { macro_index: 3, label: "Chorus Mix".into(), target_node: 6, target_param: 2, min: 0.0, max: 0.85 },
        ],
    }
}
