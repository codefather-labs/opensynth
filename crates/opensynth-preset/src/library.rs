//! 292 Additional Categorized Studio Presets (combined with the 8 flagship presets = 300 total:
//! exactly 30 unique, musically voiced, clean-headroom presets across each of the 10 categories).
//!
//! Uses all OpenSynth DSP modules including the Milestone 3 analog suite:
//! `SampleAndHold` + Slew, `RingMod`, `CombFilter`, `AnalogPhaser`, and `ExpressiveInput` Glide.

use crate::{
    MacroMapping, Preset, PresetCable, PresetMetadata, PresetModule, PresetParam, SCHEMA_VERSION,
};

#[derive(Clone, Copy)]
enum Topology {
    /// AnalogOsc -> MoogLadderFilter -> VCA -> BbdChorus -> StereoReverb -> Output
    AnalogClassic,
    /// WavetableOsc -> MoogLadderFilter -> VCA -> AnalogPhaser -> StereoReverb -> Output
    WavetablePhaser,
    /// WavetableOsc -> CombFilter -> VCA -> StereoDelay -> StereoReverb -> Output
    CombResonator,
    /// FmOsc -> RingMod -> SvfFilter -> VCA -> StereoReverb -> Output
    FmRingMod,
    /// SupersawOsc -> SvfFilter -> VCA -> BbdChorus -> StereoDelay -> Output
    SupersawWide,
    /// WavetableOsc + SampleAndHold(->cutoff/morph) -> MoogLadderFilter -> VCA -> AnalogPhaser -> Output
    AnalogSampleHold,
}

#[derive(Clone, Copy)]
struct PatchRecipe {
    name: &'static str,
    category: &'static str,
    tags: &'static [&'static str],
    topo: Topology,
    osc_p0: f32,      // waveform / morph / detune / fm_ratio
    osc_p1: f32,      // detune_semi / unison / mix / fm_index
    osc_p2: f32,      // pw / detune_semi / feedback
    osc_p3: f32,      // sub_mix / bend
    glide_ms: f32,    // portamento glide in ms
    cutoff: f32,      // filter cutoff or comb freq
    res: f32,         // resonance or comb feedback
    drive: f32,       // clean filter drive (1.0..2.2)
    attack: f32,      // ADSR attack
    decay: f32,       // ADSR decay
    sustain: f32,     // ADSR sustain
    release: f32,     // ADSR release
    mod_rate: f32,    // LFO / S&H / Phaser / RingMod freq
    mod_depth: f32,   // modulation depth / slew / ring mix
    fx_mix: f32,      // chorus / phaser / delay mix
    reverb_mix: f32,  // reverb mix
    env_to_flt: f32,  // env -> filter amount
}

fn build_recipe(r: &PatchRecipe) -> Preset {
    let mut tags: Vec<String> = r.tags.iter().map(|s| (*s).to_string()).collect();
    tags.push(r.category.to_lowercase());

    match r.topo {
        Topology::AnalogClassic => Preset {
            schema_version: SCHEMA_VERSION,
            metadata: PresetMetadata {
                name: r.name.into(),
                category: r.category.into(),
                author: "OpenSynth Studio".into(),
                tags,
                desired_voices: 12,
                target_hint: Some("desktop".into()),
            },
            modules: vec![
                PresetModule {
                    id: 1,
                    kind: "ExpressiveInput".into(),
                    params: vec![PresetParam { id: 0, value: r.glide_ms }],
                    ui_pos: [20.0, 20.0],
                },
                PresetModule {
                    id: 2,
                    kind: "AnalogOsc".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.osc_p0.clamp(0.0, 2.0) },
                        PresetParam { id: 1, value: r.osc_p1.clamp(-24.0, 24.0) },
                        PresetParam { id: 2, value: r.osc_p2.clamp(0.08, 0.92) },
                        PresetParam { id: 3, value: r.osc_p3.clamp(0.0, 0.85) },
                        PresetParam { id: 4, value: 0.14 },
                        PresetParam { id: 6, value: 0.38 },
                    ],
                    ui_pos: [220.0, 20.0],
                },
                PresetModule {
                    id: 3,
                    kind: "AdsrEnv".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.attack },
                        PresetParam { id: 1, value: r.decay },
                        PresetParam { id: 2, value: r.sustain },
                        PresetParam { id: 3, value: r.release },
                        PresetParam { id: 4, value: 0.50 },
                    ],
                    ui_pos: [220.0, 220.0],
                },
                PresetModule {
                    id: 4,
                    kind: "Lfo".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.mod_rate },
                        PresetParam { id: 1, value: r.mod_depth },
                        PresetParam { id: 2, value: 0.0 },
                    ],
                    ui_pos: [20.0, 220.0],
                },
                PresetModule {
                    id: 5,
                    kind: "MoogLadderFilter".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.cutoff },
                        PresetParam { id: 1, value: r.res },
                        PresetParam { id: 2, value: r.drive },
                        PresetParam { id: 3, value: 0.50 },
                        PresetParam { id: 4, value: 0.90 },
                        PresetParam { id: 5, value: 0.38 },
                    ],
                    ui_pos: [440.0, 20.0],
                },
                PresetModule {
                    id: 6,
                    kind: "AttenuverterMix".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.15 },
                        PresetParam { id: 2, value: 0.0 },
                        PresetParam { id: 3, value: 0.08 },
                    ],
                    ui_pos: [660.0, 20.0],
                },
                PresetModule {
                    id: 7,
                    kind: "BbdChorus".into(),
                    params: vec![
                        PresetParam { id: 0, value: 0.45 },
                        PresetParam { id: 1, value: 0.60 },
                        PresetParam { id: 2, value: (r.fx_mix * 0.85).clamp(0.08, 0.42) },
                    ],
                    ui_pos: [440.0, 220.0],
                },
                PresetModule {
                    id: 8,
                    kind: "StereoReverb".into(),
                    params: vec![
                        PresetParam { id: 0, value: 0.82 },
                        PresetParam { id: 1, value: 0.72 },
                        PresetParam { id: 2, value: 0.52 },
                        PresetParam { id: 3, value: (r.reverb_mix * 0.72).clamp(0.06, 0.30) },
                    ],
                    ui_pos: [660.0, 220.0],
                },
                PresetModule {
                    id: 9,
                    kind: "OutputSink".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.15 },
                        PresetParam { id: 1, value: 0.08 },
                        PresetParam { id: 2, value: 0.55 },
                        PresetParam { id: 3, value: 0.0 },
                    ],
                    ui_pos: [880.0, 120.0],
                },
            ],
            cables: vec![
                PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 4, from_port: 2, to_node: 2, to_port: 2, amount: 0.35 },
                PresetCable { from_node: 4, from_port: 2, to_node: 5, to_port: 1, amount: 0.25 },
                PresetCable { from_node: 3, from_port: 5, to_node: 5, to_port: 1, amount: r.env_to_flt },
                PresetCable { from_node: 2, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 5, from_port: 4, to_node: 6, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 3, from_port: 5, to_node: 6, to_port: 2, amount: 1.0 },
                PresetCable { from_node: 6, from_port: 3, to_node: 7, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 6, to_node: 8, to_port: 1, amount: 1.0 },
                PresetCable { from_node: 8, from_port: 4, to_node: 9, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 8, from_port: 5, to_node: 9, to_port: 1, amount: 1.0 },
            ],
            macros: vec![
                MacroMapping { macro_index: 0, label: "Cutoff".into(), target_node: 5, target_param: 0, min: 140.0, max: 9500.0 },
                MacroMapping { macro_index: 1, label: "Tone / PW".into(), target_node: 2, target_param: 2, min: 0.1, max: 0.9 },
                MacroMapping { macro_index: 2, label: "Reverb".into(), target_node: 8, target_param: 3, min: 0.0, max: 0.8 },
                MacroMapping { macro_index: 3, label: "LFO Rate".into(), target_node: 4, target_param: 0, min: 0.1, max: 10.0 },
            ],
        },

        Topology::WavetablePhaser => Preset {
            schema_version: SCHEMA_VERSION,
            metadata: PresetMetadata {
                name: r.name.into(),
                category: r.category.into(),
                author: "OpenSynth Studio".into(),
                tags,
                desired_voices: 12,
                target_hint: Some("desktop".into()),
            },
            modules: vec![
                PresetModule {
                    id: 1,
                    kind: "ExpressiveInput".into(),
                    params: vec![PresetParam { id: 0, value: r.glide_ms }],
                    ui_pos: [20.0, 20.0],
                },
                PresetModule {
                    id: 2,
                    kind: "WavetableOsc".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.osc_p0.clamp(0.0, 1.0) },
                        PresetParam { id: 1, value: r.osc_p1.clamp(0.05, 0.55) },
                        PresetParam { id: 2, value: r.osc_p2.clamp(-24.0, 24.0) },
                        PresetParam { id: 3, value: r.osc_p3.clamp(-0.85, 0.85) },
                        PresetParam { id: 4, value: 0.30 },
                    ],
                    ui_pos: [220.0, 20.0],
                },
                PresetModule {
                    id: 3,
                    kind: "AdsrEnv".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.attack },
                        PresetParam { id: 1, value: r.decay },
                        PresetParam { id: 2, value: r.sustain },
                        PresetParam { id: 3, value: r.release },
                        PresetParam { id: 4, value: 0.45 },
                    ],
                    ui_pos: [220.0, 220.0],
                },
                PresetModule {
                    id: 4,
                    kind: "MoogLadderFilter".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.cutoff },
                        PresetParam { id: 1, value: r.res },
                        PresetParam { id: 2, value: r.drive },
                        PresetParam { id: 3, value: 0.50 },
                        PresetParam { id: 4, value: 0.85 },
                        PresetParam { id: 5, value: 0.35 },
                    ],
                    ui_pos: [440.0, 20.0],
                },
                PresetModule {
                    id: 5,
                    kind: "AttenuverterMix".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.15 },
                        PresetParam { id: 2, value: 0.0 },
                        PresetParam { id: 3, value: 0.06 },
                    ],
                    ui_pos: [660.0, 20.0],
                },
                PresetModule {
                    id: 6,
                    kind: "AnalogPhaser".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.mod_rate.clamp(0.08, 3.2) },
                        PresetParam { id: 1, value: r.mod_depth.clamp(0.15, 0.80) },
                        PresetParam { id: 2, value: 0.38 },
                        PresetParam { id: 3, value: 780.0 },
                        PresetParam { id: 4, value: (r.fx_mix * 0.75).clamp(0.15, 0.38) },
                    ],
                    ui_pos: [440.0, 220.0],
                },
                PresetModule {
                    id: 7,
                    kind: "StereoReverb".into(),
                    params: vec![
                        PresetParam { id: 0, value: 0.86 },
                        PresetParam { id: 1, value: 0.78 },
                        PresetParam { id: 2, value: 0.50 },
                        PresetParam { id: 3, value: (r.reverb_mix * 0.70).clamp(0.10, 0.32) },
                    ],
                    ui_pos: [660.0, 220.0],
                },
                PresetModule {
                    id: 8,
                    kind: "OutputSink".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.15 },
                        PresetParam { id: 1, value: 0.08 },
                        PresetParam { id: 2, value: 0.60 },
                        PresetParam { id: 3, value: 0.0 },
                    ],
                    ui_pos: [880.0, 120.0],
                },
            ],
            cables: vec![
                PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 1, from_port: 1, to_node: 2, to_port: 1, amount: 0.35 },
                PresetCable { from_node: 3, from_port: 5, to_node: 4, to_port: 1, amount: r.env_to_flt },
                PresetCable { from_node: 2, from_port: 3, to_node: 4, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 2, from_port: 4, to_node: 4, to_port: 5, amount: 1.0 },
                PresetCable { from_node: 4, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 4, from_port: 6, to_node: 5, to_port: 4, amount: 1.0 },
                PresetCable { from_node: 3, from_port: 5, to_node: 5, to_port: 2, amount: 1.0 },
                PresetCable { from_node: 5, from_port: 3, to_node: 6, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 5, from_port: 5, to_node: 6, to_port: 1, amount: 1.0 },
                PresetCable { from_node: 6, from_port: 4, to_node: 7, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 6, from_port: 5, to_node: 7, to_port: 1, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 1, amount: 1.0 },
            ],
            macros: vec![
                MacroMapping { macro_index: 0, label: "Cutoff".into(), target_node: 4, target_param: 0, min: 180.0, max: 10000.0 },
                MacroMapping { macro_index: 1, label: "WT Morph".into(), target_node: 2, target_param: 0, min: 0.0, max: 1.0 },
                MacroMapping { macro_index: 2, label: "Space".into(), target_node: 7, target_param: 3, min: 0.0, max: 0.85 },
                MacroMapping { macro_index: 3, label: "Phaser Rate".into(), target_node: 6, target_param: 0, min: 0.08, max: 5.0 },
            ],
        },

        Topology::CombResonator => {
            let is_fx_or_growl = matches!(r.category, "FX & Sci-Fi" | "Growl & Neuro");
            let comb_freq = if is_fx_or_growl {
                r.cutoff.clamp(80.0, 900.0)
            } else {
                // True 1:1 harmonic pitch tracking anchored at C4 (261.63 Hz)
                261.63
            };
            let comb_fb = if is_fx_or_growl {
                r.res.clamp(-0.84, 0.84)
            } else {
                r.res.abs().clamp(0.35, 0.68)
            };
            Preset {
                schema_version: SCHEMA_VERSION,
                metadata: PresetMetadata {
                    name: r.name.into(),
                    category: r.category.into(),
                    author: "OpenSynth Studio".into(),
                    tags,
                    desired_voices: 12,
                    target_hint: Some("desktop".into()),
                },
                modules: vec![
                    PresetModule {
                        id: 1,
                        kind: "ExpressiveInput".into(),
                        params: vec![PresetParam { id: 0, value: r.glide_ms }],
                        ui_pos: [20.0, 20.0],
                    },
                    PresetModule {
                        id: 2,
                        kind: "WavetableOsc".into(),
                        params: vec![
                            PresetParam { id: 0, value: r.osc_p0.clamp(0.0, 1.0) },
                            PresetParam { id: 1, value: r.osc_p1.clamp(0.05, 0.40) },
                            PresetParam { id: 2, value: r.osc_p2.clamp(-24.0, 24.0) },
                            PresetParam { id: 3, value: r.osc_p3.clamp(-0.6, 0.6) },
                            PresetParam { id: 4, value: 0.22 },
                        ],
                        ui_pos: [220.0, 20.0],
                    },
                    PresetModule {
                        id: 3,
                        kind: "AdsrEnv".into(),
                        params: vec![
                            PresetParam { id: 0, value: r.attack },
                            PresetParam { id: 1, value: r.decay },
                            PresetParam { id: 2, value: r.sustain },
                            PresetParam { id: 3, value: r.release },
                            PresetParam { id: 4, value: 0.60 },
                        ],
                        ui_pos: [220.0, 220.0],
                    },
                    PresetModule {
                        id: 4,
                        kind: "CombFilter".into(),
                        params: vec![
                            PresetParam { id: 0, value: comb_freq },
                            PresetParam { id: 1, value: comb_fb },
                            PresetParam { id: 2, value: 0.60 },
                            PresetParam { id: 3, value: 0.44 },
                            PresetParam { id: 4, value: 1.0 },
                        ],
                        ui_pos: [440.0, 20.0],
                    },
                    PresetModule {
                        id: 9,
                        kind: "MoogLadderFilter".into(),
                        params: vec![
                            PresetParam { id: 0, value: (r.cutoff * 1.6).clamp(900.0, 5200.0) },
                            PresetParam { id: 1, value: 0.16 },
                            PresetParam { id: 2, value: 1.15 },
                            PresetParam { id: 3, value: 0.55 },
                            PresetParam { id: 4, value: 0.75 },
                            PresetParam { id: 5, value: 0.32 },
                        ],
                        ui_pos: [550.0, 20.0],
                    },
                    PresetModule {
                        id: 5,
                        kind: "AttenuverterMix".into(),
                        params: vec![
                            PresetParam { id: 0, value: 1.18 },
                            PresetParam { id: 2, value: 0.0 },
                            PresetParam { id: 3, value: 0.05 },
                        ],
                        ui_pos: [660.0, 20.0],
                    },
                    PresetModule {
                        id: 6,
                        kind: "StereoDelay".into(),
                        params: vec![
                            PresetParam { id: 0, value: 0.24 },
                            PresetParam { id: 1, value: 0.36 },
                            PresetParam { id: 2, value: (r.fx_mix * 0.72).clamp(0.10, 0.34) },
                        ],
                        ui_pos: [440.0, 220.0],
                    },
                    PresetModule {
                        id: 7,
                        kind: "StereoReverb".into(),
                        params: vec![
                            PresetParam { id: 0, value: 0.84 },
                            PresetParam { id: 1, value: 0.74 },
                            PresetParam { id: 2, value: 0.52 },
                            PresetParam { id: 3, value: (r.reverb_mix * 0.68).clamp(0.10, 0.30) },
                        ],
                        ui_pos: [660.0, 220.0],
                    },
                    PresetModule {
                        id: 8,
                        kind: "OutputSink".into(),
                        params: vec![
                            PresetParam { id: 0, value: 1.22 },
                            PresetParam { id: 1, value: 0.10 },
                            PresetParam { id: 2, value: 0.58 },
                            PresetParam { id: 3, value: 0.0 },
                        ],
                        ui_pos: [880.0, 120.0],
                    },
                ],
                cables: vec![
                    PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
                    PresetCable { from_node: 2, from_port: 3, to_node: 4, to_port: 0, amount: 1.0 },
                    PresetCable { from_node: 4, from_port: 3, to_node: 9, to_port: 0, amount: 1.0 },
                    PresetCable { from_node: 3, from_port: 5, to_node: 9, to_port: 1, amount: (r.env_to_flt * 0.75).clamp(0.35, 1.1) },
                    PresetCable { from_node: 9, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
                    PresetCable { from_node: 3, from_port: 5, to_node: 5, to_port: 2, amount: 1.0 },
                    PresetCable { from_node: 5, from_port: 3, to_node: 6, to_port: 0, amount: 1.0 },
                    PresetCable { from_node: 6, from_port: 4, to_node: 7, to_port: 0, amount: 1.0 },
                    PresetCable { from_node: 6, from_port: 5, to_node: 7, to_port: 1, amount: 1.0 },
                    PresetCable { from_node: 7, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 },
                    PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 1, amount: 1.0 },
                ],
                macros: vec![
                    MacroMapping { macro_index: 0, label: "Warm Cutoff".into(), target_node: 9, target_param: 0, min: 300.0, max: 9500.0 },
                    MacroMapping { macro_index: 1, label: "Comb Body".into(), target_node: 4, target_param: 1, min: -0.80, max: 0.80 },
                    MacroMapping { macro_index: 2, label: "Reverb".into(), target_node: 7, target_param: 3, min: 0.0, max: 0.75 },
                    MacroMapping { macro_index: 3, label: "Delay Mix".into(), target_node: 6, target_param: 2, min: 0.0, max: 0.60 },
                ],
            }
        }

        Topology::FmRingMod => {
            let is_fx = r.category == "FX & Sci-Fi";
            let ring_freq = if is_fx {
                r.mod_rate.clamp(60.0, 2400.0)
            } else {
                // Musical harmonic interval tracking (1x unison or 2x octave at C4=261.63)
                if (r.osc_p0 as usize) % 2 == 0 { 261.63 } else { 523.25 }
            };
            let ring_mix = if is_fx {
                r.mod_depth.clamp(0.18, 0.75)
            } else {
                // Subtle warm harmonic shimmer (eliminates harsh 8-bit inharmonic clang)
                (r.mod_depth * 0.25).clamp(0.04, 0.16)
            };
            let base_fm_idx = if is_fx {
                r.osc_p1.clamp(0.8, 4.5)
            } else {
                // Low static FM index + ADSR envelope burst into index_cv for lush DX7/bell decay
                (r.osc_p1 * 0.30).clamp(0.12, 1.35)
            };
            Preset {
                schema_version: SCHEMA_VERSION,
                metadata: PresetMetadata {
                    name: r.name.into(),
                    category: r.category.into(),
                    author: "OpenSynth Studio".into(),
                    tags,
                    desired_voices: 12,
                    target_hint: Some("desktop".into()),
                },
                modules: vec![
                    PresetModule {
                        id: 1,
                        kind: "ExpressiveInput".into(),
                        params: vec![PresetParam { id: 0, value: r.glide_ms }],
                        ui_pos: [20.0, 20.0],
                    },
                    PresetModule {
                        id: 2,
                        kind: "FmOsc".into(),
                        params: vec![
                            PresetParam { id: 0, value: r.osc_p0.clamp(0.5, 8.0) },
                            PresetParam { id: 1, value: base_fm_idx },
                            PresetParam { id: 2, value: r.osc_p2.clamp(0.0, 0.28) },
                        ],
                        ui_pos: [220.0, 20.0],
                    },
                    PresetModule {
                        id: 3,
                        kind: "RingMod".into(),
                        params: vec![
                            PresetParam { id: 0, value: ring_freq },
                            PresetParam { id: 1, value: ring_mix },
                            PresetParam { id: 2, value: 0.28 },
                            PresetParam { id: 3, value: 0.45 },
                            PresetParam { id: 4, value: if is_fx { 0.25 } else { 1.0 } },
                        ],
                        ui_pos: [440.0, 20.0],
                    },
                    PresetModule {
                        id: 4,
                        kind: "AdsrEnv".into(),
                        params: vec![
                            PresetParam { id: 0, value: r.attack },
                            PresetParam { id: 1, value: r.decay },
                            PresetParam { id: 2, value: r.sustain },
                            PresetParam { id: 3, value: r.release },
                            PresetParam { id: 4, value: 0.55 },
                        ],
                        ui_pos: [220.0, 220.0],
                    },
                    PresetModule {
                        id: 5,
                        kind: "SvfFilter".into(),
                        params: vec![
                            PresetParam { id: 0, value: r.cutoff.clamp(600.0, 6500.0) },
                            PresetParam { id: 1, value: r.res.clamp(0.08, 0.35) },
                            PresetParam { id: 2, value: r.drive.clamp(1.0, 1.45) },
                            PresetParam { id: 3, value: 0.0 },
                        ],
                        ui_pos: [660.0, 20.0],
                    },
                    PresetModule {
                        id: 6,
                        kind: "AttenuverterMix".into(),
                        params: vec![
                            PresetParam { id: 0, value: 1.22 },
                            PresetParam { id: 2, value: 0.0 },
                            PresetParam { id: 3, value: 0.06 },
                        ],
                        ui_pos: [440.0, 220.0],
                    },
                    PresetModule {
                        id: 7,
                        kind: "StereoReverb".into(),
                        params: vec![
                            PresetParam { id: 0, value: 0.85 },
                            PresetParam { id: 1, value: 0.78 },
                            PresetParam { id: 2, value: 0.52 },
                            PresetParam { id: 3, value: (r.reverb_mix * 0.68).clamp(0.10, 0.32) },
                        ],
                        ui_pos: [660.0, 220.0],
                    },
                    PresetModule {
                        id: 8,
                        kind: "OutputSink".into(),
                        params: vec![
                            PresetParam { id: 0, value: 1.22 },
                            PresetParam { id: 1, value: 0.10 },
                            PresetParam { id: 2, value: 0.62 },
                            PresetParam { id: 3, value: 0.0 },
                        ],
                        ui_pos: [880.0, 120.0],
                    },
                ],
                cables: vec![
                    PresetCable { from_node: 1, from_port: 4, to_node: 4, to_port: 0, amount: 1.0 },
                    // Envelope-modulated FM index so bells/EPs decay organically instead of static 8-bit buzz
                    PresetCable { from_node: 4, from_port: 5, to_node: 2, to_port: 2, amount: 0.42 },
                    PresetCable { from_node: 2, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
                    PresetCable { from_node: 3, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
                    PresetCable { from_node: 4, from_port: 5, to_node: 5, to_port: 1, amount: r.env_to_flt },
                    PresetCable { from_node: 5, from_port: 4, to_node: 6, to_port: 0, amount: 1.0 },
                    PresetCable { from_node: 4, from_port: 5, to_node: 6, to_port: 2, amount: 1.0 },
                    PresetCable { from_node: 6, from_port: 3, to_node: 7, to_port: 0, amount: 1.0 },
                    PresetCable { from_node: 7, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 },
                    PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 1, amount: 1.0 },
                ],
                macros: vec![
                    MacroMapping { macro_index: 0, label: "Filter Cutoff".into(), target_node: 5, target_param: 0, min: 240.0, max: 12000.0 },
                    MacroMapping { macro_index: 1, label: "FM Index".into(), target_node: 2, target_param: 1, min: 0.1, max: 5.0 },
                    MacroMapping { macro_index: 2, label: "Ring Mix".into(), target_node: 3, target_param: 1, min: 0.0, max: 0.85 },
                    MacroMapping { macro_index: 3, label: "Reverb".into(), target_node: 7, target_param: 3, min: 0.0, max: 0.75 },
                ],
            }
        }

        Topology::SupersawWide => Preset {
            schema_version: SCHEMA_VERSION,
            metadata: PresetMetadata {
                name: r.name.into(),
                category: r.category.into(),
                author: "OpenSynth Studio".into(),
                tags,
                desired_voices: 16,
                target_hint: Some("desktop".into()),
            },
            modules: vec![
                PresetModule {
                    id: 1,
                    kind: "ExpressiveInput".into(),
                    params: vec![PresetParam { id: 0, value: r.glide_ms }],
                    ui_pos: [20.0, 20.0],
                },
                PresetModule {
                    id: 2,
                    kind: "SupersawOsc".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.osc_p0.clamp(0.15, 0.85) },
                        PresetParam { id: 1, value: r.osc_p1.clamp(0.55, 1.0) },
                    ],
                    ui_pos: [220.0, 20.0],
                },
                PresetModule {
                    id: 3,
                    kind: "AdsrEnv".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.attack },
                        PresetParam { id: 1, value: r.decay },
                        PresetParam { id: 2, value: r.sustain },
                        PresetParam { id: 3, value: r.release },
                        PresetParam { id: 4, value: 0.45 },
                    ],
                    ui_pos: [220.0, 220.0],
                },
                PresetModule {
                    id: 4,
                    kind: "SvfFilter".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.cutoff },
                        PresetParam { id: 1, value: r.res },
                        PresetParam { id: 2, value: 1.05 },
                        PresetParam { id: 3, value: 0.0 },
                    ],
                    ui_pos: [440.0, 20.0],
                },
                PresetModule {
                    id: 5,
                    kind: "AttenuverterMix".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.35 },
                        PresetParam { id: 2, value: 0.0 },
                        PresetParam { id: 3, value: 0.0 },
                    ],
                    ui_pos: [660.0, 20.0],
                },
                PresetModule {
                    id: 6,
                    kind: "BbdChorus".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.mod_rate.clamp(0.2, 2.5) },
                        PresetParam { id: 1, value: 0.72 },
                        PresetParam { id: 2, value: r.fx_mix },
                    ],
                    ui_pos: [440.0, 220.0],
                },
                PresetModule {
                    id: 7,
                    kind: "StereoDelay".into(),
                    params: vec![
                        PresetParam { id: 0, value: 0.24 },
                        PresetParam { id: 1, value: 0.42 },
                        PresetParam { id: 2, value: r.reverb_mix },
                    ],
                    ui_pos: [660.0, 220.0],
                },
                PresetModule {
                    id: 8,
                    kind: "OutputSink".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.40 },
                        PresetParam { id: 1, value: 0.05 },
                        PresetParam { id: 2, value: 0.65 },
                        PresetParam { id: 3, value: 0.0 },
                    ],
                    ui_pos: [880.0, 120.0],
                },
            ],
            cables: vec![
                PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 2, from_port: 3, to_node: 4, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 2, from_port: 4, to_node: 4, to_port: 5, amount: 1.0 },
                PresetCable { from_node: 3, from_port: 5, to_node: 4, to_port: 1, amount: r.env_to_flt },
                PresetCable { from_node: 4, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 4, from_port: 6, to_node: 5, to_port: 4, amount: 1.0 },
                PresetCable { from_node: 3, from_port: 5, to_node: 5, to_port: 2, amount: 1.0 },
                PresetCable { from_node: 5, from_port: 3, to_node: 6, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 5, from_port: 5, to_node: 6, to_port: 1, amount: 1.0 },
                PresetCable { from_node: 6, from_port: 5, to_node: 7, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 6, from_port: 6, to_node: 7, to_port: 1, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 1, amount: 1.0 },
            ],
            macros: vec![
                MacroMapping { macro_index: 0, label: "SVF Cutoff".into(), target_node: 4, target_param: 0, min: 300.0, max: 14000.0 },
                MacroMapping { macro_index: 1, label: "Supersaw Detune".into(), target_node: 2, target_param: 0, min: 0.05, max: 0.95 },
                MacroMapping { macro_index: 2, label: "Echo Mix".into(), target_node: 7, target_param: 2, min: 0.0, max: 0.7 },
                MacroMapping { macro_index: 3, label: "Chorus Mix".into(), target_node: 6, target_param: 2, min: 0.0, max: 0.85 },
            ],
        },

        Topology::AnalogSampleHold => Preset {
            schema_version: SCHEMA_VERSION,
            metadata: PresetMetadata {
                name: r.name.into(),
                category: r.category.into(),
                author: "OpenSynth Studio".into(),
                tags,
                desired_voices: 12,
                target_hint: Some("desktop".into()),
            },
            modules: vec![
                PresetModule {
                    id: 1,
                    kind: "ExpressiveInput".into(),
                    params: vec![PresetParam { id: 0, value: r.glide_ms }],
                    ui_pos: [20.0, 20.0],
                },
                PresetModule {
                    id: 2,
                    kind: "WavetableOsc".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.osc_p0.clamp(0.0, 1.0) },
                        PresetParam { id: 1, value: r.osc_p1.clamp(0.08, 0.50) },
                        PresetParam { id: 2, value: r.osc_p2.clamp(-24.0, 24.0) },
                        PresetParam { id: 3, value: r.osc_p3.clamp(-0.75, 0.75) },
                        PresetParam { id: 4, value: 0.25 },
                    ],
                    ui_pos: [220.0, 20.0],
                },
                PresetModule {
                    id: 3,
                    kind: "SampleAndHold".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.mod_rate.clamp(0.5, 24.0) },
                        PresetParam { id: 1, value: r.mod_depth.clamp(0.0, 0.9) }, // analog slew
                        PresetParam { id: 2, value: 0.85 },
                        PresetParam { id: 3, value: 0.40 },
                    ],
                    ui_pos: [20.0, 220.0],
                },
                PresetModule {
                    id: 4,
                    kind: "AdsrEnv".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.attack },
                        PresetParam { id: 1, value: r.decay },
                        PresetParam { id: 2, value: r.sustain },
                        PresetParam { id: 3, value: r.release },
                        PresetParam { id: 4, value: 0.50 },
                    ],
                    ui_pos: [220.0, 220.0],
                },
                PresetModule {
                    id: 5,
                    kind: "MoogLadderFilter".into(),
                    params: vec![
                        PresetParam { id: 0, value: r.cutoff },
                        PresetParam { id: 1, value: r.res },
                        PresetParam { id: 2, value: r.drive },
                        PresetParam { id: 3, value: 0.40 },
                        PresetParam { id: 4, value: 0.85 },
                        PresetParam { id: 5, value: 0.16 },
                    ],
                    ui_pos: [440.0, 20.0],
                },
                PresetModule {
                    id: 6,
                    kind: "AttenuverterMix".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.15 },
                        PresetParam { id: 2, value: 0.0 },
                        PresetParam { id: 3, value: 0.06 },
                    ],
                    ui_pos: [660.0, 20.0],
                },
                PresetModule {
                    id: 7,
                    kind: "AnalogPhaser".into(),
                    params: vec![
                        PresetParam { id: 0, value: 0.45 },
                        PresetParam { id: 1, value: 0.70 },
                        PresetParam { id: 2, value: 0.45 },
                        PresetParam { id: 3, value: 900.0 },
                        PresetParam { id: 4, value: r.fx_mix },
                    ],
                    ui_pos: [440.0, 220.0],
                },
                PresetModule {
                    id: 8,
                    kind: "StereoReverb".into(),
                    params: vec![
                        PresetParam { id: 0, value: 0.76 },
                        PresetParam { id: 1, value: 0.72 },
                        PresetParam { id: 2, value: 0.34 },
                        PresetParam { id: 3, value: r.reverb_mix },
                    ],
                    ui_pos: [660.0, 220.0],
                },
                PresetModule {
                    id: 9,
                    kind: "OutputSink".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.15 },
                        PresetParam { id: 1, value: 0.08 },
                        PresetParam { id: 2, value: 0.58 },
                        PresetParam { id: 3, value: 0.0 },
                    ],
                    ui_pos: [880.0, 120.0],
                },
            ],
            cables: vec![
                PresetCable { from_node: 1, from_port: 4, to_node: 4, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 3, from_port: 3, to_node: 5, to_port: 1, amount: 0.55 },
                PresetCable { from_node: 3, from_port: 3, to_node: 2, to_port: 1, amount: 0.22 },
                PresetCable { from_node: 4, from_port: 5, to_node: 5, to_port: 1, amount: r.env_to_flt },
                PresetCable { from_node: 2, from_port: 3, to_node: 5, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 5, from_port: 4, to_node: 6, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 4, from_port: 5, to_node: 6, to_port: 2, amount: 1.0 },
                PresetCable { from_node: 6, from_port: 3, to_node: 7, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 1, amount: 1.0 },
                PresetCable { from_node: 8, from_port: 4, to_node: 9, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 8, from_port: 5, to_node: 9, to_port: 1, amount: 1.0 },
            ],
            macros: vec![
                MacroMapping { macro_index: 0, label: "Cutoff".into(), target_node: 5, target_param: 0, min: 180.0, max: 9000.0 },
                MacroMapping { macro_index: 1, label: "S&H Rate".into(), target_node: 3, target_param: 0, min: 0.4, max: 28.0 },
                MacroMapping { macro_index: 2, label: "S&H Slew".into(), target_node: 3, target_param: 1, min: 0.0, max: 0.95 },
                MacroMapping { macro_index: 3, label: "Space".into(), target_node: 8, target_param: 3, min: 0.0, max: 0.85 },
            ],
        },
    }
}

/// Generate 292 categorized, musically voiced studio presets (exact 30 per category when combined with 8 flagships).
pub fn expanded_library_presets() -> Vec<Preset> {
    let mut out = Vec::with_capacity(292);

    // 1. Bass & Sub (29 + Minimoog 9K Fat Sub = 30)
    let bass_names = [
        "Deep 808 Sub Glide", "SH-101 Acid Roller", "Moog Taurus Pedal", "UK Garage Organ Bass",
        "FM Donk Slap Bass", "Synthwave Octave Pulse", "Analog Rubber Sub", "Juno Sub Chorus Bass",
        "Dark Techno Rumble", "Clean Sine Sub 808", "Prophet Punch Bass", "Phaser Funk Bass",
        "Velvet House Sub", "Detroit Electro Bass", "Buchla S&H Sub", "Comb Slap Bass",
        "Ring Sub Growler", "Warm Tape Bassline", "Retro Arcade Bass", "Subway Chest Sub",
        "Gliding Mono Saw Bass", "Crisp Pluck Bass", "Analog Square Punch", "Deep House Reese Lite",
        "Berlin Club Sub", "Liquid DnB Warm Sub", "Minimal Tech Pluck Bass", "Vintage Oberheim Bass",
        "Midnight Drive Sub",
    ];
    for (i, &name) in bass_names.iter().enumerate() {
        let f = i as f32;
        let topo = match i % 6 {
            0 | 3 => Topology::AnalogClassic,
            1 => Topology::WavetablePhaser,
            2 => Topology::FmRingMod,
            4 => Topology::CombResonator,
            _ => Topology::AnalogSampleHold,
        };
        out.push(build_recipe(&PatchRecipe {
            name,
            category: "Bass & Sub",
            tags: &["bass", "sub"],
            topo,
            osc_p0: match topo {
                Topology::AnalogClassic => (f * 0.13) % 1.4,
                Topology::FmRingMod => 1.0 + (i % 4) as f32 * 0.5,
                _ => (0.04 + f * 0.022) % 0.65,
            },
            osc_p1: match topo {
                Topology::AnalogClassic => -12.0,
                Topology::FmRingMod => 1.1 + (i % 5) as f32 * 0.45,
                _ => 0.14 + (i % 6) as f32 * 0.05,
            },
            osc_p2: match topo {
                Topology::AnalogClassic => 0.22 + (i % 7) as f32 * 0.08,
                Topology::FmRingMod => 0.08 + (i % 4) as f32 * 0.06,
                _ => -12.0,
            },
            osc_p3: 0.35 + (i % 5) as f32 * 0.08,
            glide_ms: if i % 3 == 0 { 45.0 + (i % 4) as f32 * 25.0 } else { 0.0 },
            cutoff: 240.0 + (i as f32) * 34.0,
            res: 0.22 + (i % 6) as f32 * 0.08,
            drive: 1.15 + (i % 4) as f32 * 0.15,
            attack: 0.003 + (i % 4) as f32 * 0.004,
            decay: 0.22 + (i % 5) as f32 * 0.07,
            sustain: 0.68 + (i % 4) as f32 * 0.06,
            release: 0.18 + (i % 4) as f32 * 0.05,
            mod_rate: 0.35 + (i % 7) as f32 * 0.65,
            mod_depth: 0.18 + (i % 5) as f32 * 0.10,
            fx_mix: 0.12 + (i % 4) as f32 * 0.09,
            reverb_mix: 0.08 + (i % 3) as f32 * 0.06,
            env_to_flt: 0.65 + (i % 5) as f32 * 0.18,
        }));
    }

    // 2. Growl & Neuro (28 + Massive Neuro Reese + Modern Talking Growl = 30)
    let growl_names = [
        "Neuro Comb Monster", "Phaser Reese Sweeper", "Cyberpunk Formant Bass", "Metallic Ring Growl",
        "Hard-Sync Screamer", "Tearout Folded Reese", "S&H Glitch Neuro", "Liquid Neuro Roller",
        "Vocal Vowel Snarl", "Dark Wobble Sub", "FM Talking Monster", "Comb Flanger Reese",
        "Industrial Saw Growl", "Deep Neuro Swell", "Phased Formant Bite", "Acid Ring Growler",
        "Stepped S&H Wobble", "Aggressive Sync Bass", "Sub-Heavy Neuro Core", "Laser Comb Growl",
        "Hollow Pipe Neuro", "Gritty Analog Reese", "Formant Phaser Bass", "Hyper-Unison Growl",
        "Gliding Neuro Lead-Bass", "FM Metal Growl", "Noisia-Style Comb Bass", "Wide Stereo Neuro",
    ];
    for (i, &name) in growl_names.iter().enumerate() {
        let f = i as f32;
        let topo = match i % 5 {
            0 => Topology::WavetablePhaser,
            1 => Topology::CombResonator,
            2 => Topology::FmRingMod,
            3 => Topology::AnalogSampleHold,
            _ => Topology::AnalogClassic,
        };
        out.push(build_recipe(&PatchRecipe {
            name,
            category: "Growl & Neuro",
            tags: &["growl", "neuro", "massive"],
            topo,
            osc_p0: match topo {
                Topology::FmRingMod => 1.5 + (i % 5) as f32 * 0.75,
                Topology::AnalogClassic => 0.35 + (i % 5) as f32 * 0.25,
                _ => 0.42 + (f * 0.019) % 0.56,
            },
            osc_p1: match topo {
                Topology::FmRingMod => 2.2 + (i % 5) as f32 * 0.65,
                Topology::AnalogClassic => -12.0,
                _ => 0.26 + (i % 5) as f32 * 0.05,
            },
            osc_p2: match topo {
                Topology::FmRingMod => 0.18 + (i % 4) as f32 * 0.07,
                Topology::AnalogClassic => 0.18 + (i % 6) as f32 * 0.10,
                _ => -12.0,
            },
            osc_p3: -0.45 + (i % 7) as f32 * 0.18,
            glide_ms: if i % 2 == 0 { 65.0 + (i % 3) as f32 * 30.0 } else { 0.0 },
            cutoff: 320.0 + f * 48.0,
            res: if matches!(topo, Topology::CombResonator) {
                if i % 2 == 0 { 0.76 } else { -0.74 }
            } else {
                0.34 + (i % 5) as f32 * 0.09
            },
            drive: 1.45 + (i % 4) as f32 * 0.18,
            attack: 0.008 + (i % 4) as f32 * 0.007,
            decay: 0.30 + (i % 4) as f32 * 0.08,
            sustain: 0.78 + (i % 3) as f32 * 0.05,
            release: 0.24 + (i % 4) as f32 * 0.06,
            mod_rate: 1.2 + (i % 7) as f32 * 1.1,
            mod_depth: 0.35 + (i % 5) as f32 * 0.10,
            fx_mix: 0.32 + (i % 4) as f32 * 0.10,
            reverb_mix: 0.16 + (i % 4) as f32 * 0.06,
            env_to_flt: 0.75 + (i % 4) as f32 * 0.20,
        }));
    }

    // 3. Leads & Solos (29 + Roland JP-90s Supersaw = 30)
    let lead_names = [
        "Euphoric Trance Saw", "Minimoog Lucky Solo", "Cyberpunk Sync Lead", "Retrowave Hero Lead",
        "Gliding Square Solo", "Phaser Psy-Lead", "Crystalline FM Lead", "Stadium Anthemic Saw",
        "Analog Glide Lead", "Vocal Formant Lead", "Ring Mod Sci-Fi Lead", "Comb Violin Lead",
        "S&H Random Arp Lead", "80s Hair-Metal Synth", "Warm Detuned Saw Lead", "Chiptune Pulse Lead",
        "Silky Portamento Lead", "Bright Eurodance Saw", "Screaming Hard-Sync", "Neon Highway Lead",
        "Progressive House Lead", "Smooth Sine Whistle", "Acid Techno Lead", "Juno Chorus Solo",
        "Dream Trance Supersaw", "Metallic Comb Solo", "Funky Moog Clav-Lead", "Epic Cinema Brass Lead",
        "Hyperpop Glass Lead",
    ];
    for (i, &name) in lead_names.iter().enumerate() {
        let f = i as f32;
        let topo = match i % 6 {
            0 => Topology::SupersawWide,
            1 => Topology::AnalogClassic,
            2 => Topology::WavetablePhaser,
            3 => Topology::FmRingMod,
            4 => Topology::CombResonator,
            _ => Topology::AnalogSampleHold,
        };
        out.push(build_recipe(&PatchRecipe {
            name,
            category: "Leads & Solos",
            tags: &["lead", "solo"],
            topo,
            osc_p0: match topo {
                Topology::SupersawWide => 0.32 + (i % 6) as f32 * 0.09,
                Topology::AnalogClassic => (f * 0.17) % 1.8,
                Topology::FmRingMod => 1.0 + (i % 5) as f32 * 0.5,
                _ => 0.15 + (f * 0.028) % 0.80,
            },
            osc_p1: match topo {
                Topology::SupersawWide => 0.72 + (i % 4) as f32 * 0.07,
                Topology::AnalogClassic => 0.0,
                Topology::FmRingMod => 1.2 + (i % 5) as f32 * 0.5,
                _ => 0.22 + (i % 5) as f32 * 0.05,
            },
            osc_p2: match topo {
                Topology::AnalogClassic => 0.25 + (i % 6) as f32 * 0.10,
                Topology::FmRingMod => 0.12 + (i % 4) as f32 * 0.06,
                _ => 0.0,
            },
            osc_p3: 0.15 + (i % 5) as f32 * 0.10,
            glide_ms: if i % 2 == 0 { 55.0 + (i % 4) as f32 * 25.0 } else { 15.0 },
            cutoff: 1200.0 + f * 180.0,
            res: 0.22 + (i % 5) as f32 * 0.09,
            drive: 1.15 + (i % 3) as f32 * 0.15,
            attack: 0.008 + (i % 4) as f32 * 0.008,
            decay: 0.32 + (i % 4) as f32 * 0.08,
            sustain: 0.78 + (i % 3) as f32 * 0.06,
            release: 0.35 + (i % 5) as f32 * 0.10,
            mod_rate: 0.45 + (i % 6) as f32 * 0.55,
            mod_depth: 0.25 + (i % 5) as f32 * 0.10,
            fx_mix: 0.35 + (i % 4) as f32 * 0.09,
            reverb_mix: 0.28 + (i % 4) as f32 * 0.07,
            env_to_flt: 0.55 + (i % 4) as f32 * 0.18,
        }));
    }

    // 4. Pads & Atmos (29 + Blade Runner CS-80 Pad = 30)
    let pad_names = [
        "Aurora Borealis Pad", "Warm Juno Strings", "Deep Space Drone", "Phased Analog Sweep",
        "Cathedral Choir Formant", "Silky Tape Strings", "Glass Horizon Pad", "Comb Hollow Atmos",
        "S&H Evolving Clouds", "Vangelis Sunset Swell", "Ambient Ocean Wash", "Dark Noir Underscore",
        "Supersaw Trance Pad", "Ethereal FM Shimmer", "Vintage Solina Ensemble", "Velvet Sub-Pad",
        "Dreamscape Phaser Pad", "Arctic Wind Texture", "Golden Hour Poly-Pad", "Analog Drift Swell",
        "Sci-Fi Nebula Pad", "Resonant Comb Choir", "Lush 80s Movie Pad", "Slew-S&H Organic Pad",
        "Celestial Bell-Pad", "Warm Brass Swell Pad", "Midnight Rain Atmos", "Analog Tape Meadow",
        "Infinite Cathedral Pad",
    ];
    for (i, &name) in pad_names.iter().enumerate() {
        let f = i as f32;
        let topo = match i % 6 {
            0 | 3 => Topology::WavetablePhaser,
            1 => Topology::AnalogClassic,
            2 => Topology::SupersawWide,
            4 => Topology::CombResonator,
            _ => Topology::AnalogSampleHold,
        };
        out.push(build_recipe(&PatchRecipe {
            name,
            category: "Pads & Atmos",
            tags: &["pad", "ambient", "cinematic"],
            topo,
            osc_p0: match topo {
                Topology::SupersawWide => 0.38 + (i % 5) as f32 * 0.08,
                Topology::AnalogClassic => 0.20 + (f * 0.14) % 1.6,
                _ => 0.08 + (f * 0.031) % 0.84,
            },
            osc_p1: match topo {
                Topology::SupersawWide => 0.78 + (i % 3) as f32 * 0.06,
                Topology::AnalogClassic => 0.0,
                _ => 0.24 + (i % 5) as f32 * 0.04,
            },
            osc_p2: match topo {
                Topology::AnalogClassic => 0.30 + (i % 5) as f32 * 0.10,
                _ => 0.0,
            },
            osc_p3: -0.20 + (i % 5) as f32 * 0.12,
            glide_ms: 0.0,
            cutoff: 680.0 + f * 95.0,
            res: 0.20 + (i % 5) as f32 * 0.08,
            drive: 1.08 + (i % 3) as f32 * 0.08,
            attack: 0.05 + (i % 4) as f32 * 0.015,
            decay: 0.60 + (i % 4) as f32 * 0.12,
            sustain: 0.85,
            release: 1.15 + (i % 4) as f32 * 0.22,
            mod_rate: 0.18 + (i % 6) as f32 * 0.22,
            mod_depth: 0.40 + (i % 5) as f32 * 0.10,
            fx_mix: 0.42 + (i % 4) as f32 * 0.08,
            reverb_mix: 0.42 + (i % 4) as f32 * 0.08,
            env_to_flt: 0.65 + (i % 4) as f32 * 0.15,
        }));
    }

    // 5. Keys & Brass (29 + Retrowave Juno Brass = 30)
    let keys_names = [
        "DX7 Electric Piano", "Prophet-5 Poly Brass", "Warm Rhodes Tine", "Funky Clavinet Pulse",
        "Juno-106 Chorus Keys", "Oberheim OB-Xa Brass", "Lo-Fi Tape Keys", "Phased Wurli EP",
        "Vintage Drawbar Organ", "80s Pop Synth Brass", "FM Bell Piano", "Analog Harpsichord",
        "Silky Electric Grand", "Comb Acoustic Keys", "Ring Mod Electric EP", "Retro Arcade Organ",
        "Warm Poly Saw Keys", "Brite Synth Horn", "Neo-Soul Chorus Keys", "Smooth Jazz Organ",
        "Analog Brass Fanfare", "Detuned Lo-Fi Piano", "Glass Tine Keys", "Classic House Organ",
        "S&H Vintage Keys", "Velvet Poly Brass", "Cinematic French Horn", "Crisp FM Clav",
        "Sunset Synthwave Keys",
    ];
    for (i, &name) in keys_names.iter().enumerate() {
        let f = i as f32;
        let topo = match i % 5 {
            0 => Topology::AnalogClassic,
            1 => Topology::FmRingMod,
            2 => Topology::WavetablePhaser,
            3 => Topology::CombResonator,
            _ => Topology::SupersawWide,
        };
        out.push(build_recipe(&PatchRecipe {
            name,
            category: "Keys & Brass",
            tags: &["keys", "brass", "retro"],
            topo,
            osc_p0: match topo {
                Topology::FmRingMod => 1.0 + (i % 4) as f32 * 1.0,
                Topology::AnalogClassic => 0.15 + (f * 0.15) % 1.7,
                Topology::SupersawWide => 0.25 + (i % 5) as f32 * 0.08,
                _ => 0.12 + (f * 0.025) % 0.72,
            },
            osc_p1: match topo {
                Topology::FmRingMod => 0.9 + (i % 5) as f32 * 0.45,
                Topology::AnalogClassic => 0.0,
                Topology::SupersawWide => 0.68 + (i % 3) as f32 * 0.08,
                _ => 0.18 + (i % 5) as f32 * 0.04,
            },
            osc_p2: match topo {
                Topology::AnalogClassic => 0.30 + (i % 6) as f32 * 0.09,
                Topology::FmRingMod => 0.08 + (i % 4) as f32 * 0.05,
                _ => 0.0,
            },
            osc_p3: 0.20 + (i % 4) as f32 * 0.08,
            glide_ms: 0.0,
            cutoff: 950.0 + f * 120.0,
            res: 0.18 + (i % 5) as f32 * 0.07,
            drive: 1.12 + (i % 3) as f32 * 0.10,
            attack: 0.006 + (i % 5) as f32 * 0.012,
            decay: 0.38 + (i % 4) as f32 * 0.10,
            sustain: 0.65 + (i % 4) as f32 * 0.07,
            release: 0.36 + (i % 4) as f32 * 0.10,
            mod_rate: 0.32 + (i % 6) as f32 * 0.42,
            mod_depth: 0.15 + (i % 4) as f32 * 0.10,
            fx_mix: 0.28 + (i % 4) as f32 * 0.08,
            reverb_mix: 0.24 + (i % 4) as f32 * 0.07,
            env_to_flt: 0.72 + (i % 4) as f32 * 0.16,
        }));
    }

    // 6. Plucks & Arps (29 + Acid 303 Resonant Pluck = 30)
    let pluck_names = [
        "Deadmau5 Chord Pluck", "Trance Gate Arp", "Karplus Acoustic Harp", "Tropical Marimba Pluck",
        "Analog Pizzicato", "Cyberpunk 16th Arp", "Comb Nylon Guitar", "FM Kalimba Pluck",
        "Phased Synth Pluck", "S&H Random Blip Arp", "Deep House Mallet", "Crisp Saw Pluck",
        "Melodic Techno Arp", "Silky Harp Echo", "Woody Resonant Pluck", "Ring Mod Zap Pluck",
        "80s Bass-Pluck Arp", "Dreamy Delay Pluck", "Detuned Supersaw Pluck", "Koto String Comb",
        "Clean Sine Pluck", "Punchy Square Arp", "Bouncy Electro Pluck", "Berlin Seq Pluck",
        "Glassy FM Harp", "Warm Analog Banjo", "Minimal Tech Blip", "Retro Sequencer Pluck",
        "Neon Pulse Arp",
    ];
    for (i, &name) in pluck_names.iter().enumerate() {
        let f = i as f32;
        let topo = match i % 6 {
            0 => Topology::CombResonator,
            1 => Topology::AnalogClassic,
            2 => Topology::SupersawWide,
            3 => Topology::FmRingMod,
            4 => Topology::WavetablePhaser,
            _ => Topology::AnalogSampleHold,
        };
        out.push(build_recipe(&PatchRecipe {
            name,
            category: "Plucks & Arps",
            tags: &["pluck", "arp"],
            topo,
            osc_p0: match topo {
                Topology::FmRingMod => 2.0 + (i % 4) as f32 * 0.5,
                Topology::AnalogClassic => 0.15 + (f * 0.16) % 1.6,
                Topology::SupersawWide => 0.35 + (i % 5) as f32 * 0.08,
                _ => 0.10 + (f * 0.029) % 0.80,
            },
            osc_p1: match topo {
                Topology::FmRingMod => 1.5 + (i % 4) as f32 * 0.6,
                Topology::AnalogClassic => 0.0,
                Topology::SupersawWide => 0.72 + (i % 3) as f32 * 0.07,
                _ => 0.18 + (i % 5) as f32 * 0.04,
            },
            osc_p2: match topo {
                Topology::AnalogClassic => 0.20 + (i % 6) as f32 * 0.10,
                Topology::FmRingMod => 0.10 + (i % 3) as f32 * 0.06,
                _ => 0.0,
            },
            osc_p3: 0.15 + (i % 5) as f32 * 0.08,
            glide_ms: 0.0,
            cutoff: 480.0 + f * 75.0,
            res: 0.28 + (i % 5) as f32 * 0.10,
            drive: 1.15 + (i % 3) as f32 * 0.12,
            attack: 0.002 + (i % 3) as f32 * 0.002,
            decay: 0.18 + (i % 5) as f32 * 0.04,
            sustain: 0.30 + (i % 4) as f32 * 0.08,
            release: 0.22 + (i % 4) as f32 * 0.06,
            mod_rate: 1.5 + (i % 6) as f32 * 1.4,
            mod_depth: 0.20 + (i % 5) as f32 * 0.08,
            fx_mix: 0.30 + (i % 4) as f32 * 0.08,
            reverb_mix: 0.26 + (i % 4) as f32 * 0.07,
            env_to_flt: 1.05 + (i % 4) as f32 * 0.22,
        }));
    }

    // 7. Bells & Glass (30)
    let bell_names = [
        "Tubular FM Bell", "Crystal Wind Chimes", "Music Box Sparkle", "Metallic Ring Bell",
        "Ice Cavern Glass", "Celesta Shimmer", "Comb Vibraphone", "Frozen Lake Bell",
        "DX7 Classic Bell", "Phased Glass Mallet", "S&H Twinkle Chime", "Temple Gong FM",
        "Diamond Glockenspiel", "Crystalline Harp Bell", "Ring Mod Toy Piano", "Warm Wooden Marimba",
        "Arctic Crystal Pluck", "Harmonic Bell Choir", "Steel Drum Comb", "Fairy Dust Bell",
        "Silver Spoon Chime", "Digital Glass Kalimba", "Lullaby Bell Box", "Cosmic Bell Echo",
        "Brass Bell Resonate", "Shimmering Wineglass", "Hollow Bamboo Bell", "FM Tubular Chime",
        "Aurora Ice Bell", "Astral Glass Mallet",
    ];
    for (i, &name) in bell_names.iter().enumerate() {
        let f = i as f32;
        let topo = match i % 4 {
            0 | 2 => Topology::FmRingMod,
            1 => Topology::CombResonator,
            _ => Topology::WavetablePhaser,
        };
        out.push(build_recipe(&PatchRecipe {
            name,
            category: "Bells & Glass",
            tags: &["bell", "glass", "fm"],
            topo,
            osc_p0: match topo {
                Topology::FmRingMod => 2.0 + (i % 6) as f32 * 0.75,
                _ => 0.72 + (f * 0.011) % 0.26,
            },
            osc_p1: match topo {
                Topology::FmRingMod => 1.6 + (i % 5) as f32 * 0.65,
                _ => 0.16 + (i % 5) as f32 * 0.04,
            },
            osc_p2: match topo {
                Topology::FmRingMod => 0.06 + (i % 4) as f32 * 0.05,
                _ => 0.0,
            },
            osc_p3: 0.10 + (i % 5) as f32 * 0.10,
            glide_ms: 0.0,
            cutoff: 1600.0 + f * 190.0,
            res: if matches!(topo, Topology::CombResonator) { 0.80 } else { 0.24 + (i % 4) as f32 * 0.08 },
            drive: 1.05 + (i % 3) as f32 * 0.08,
            attack: 0.002 + (i % 4) as f32 * 0.004,
            decay: 0.45 + (i % 5) as f32 * 0.12,
            sustain: 0.42 + (i % 4) as f32 * 0.08,
            release: 0.85 + (i % 4) as f32 * 0.20,
            mod_rate: 180.0 + f * 42.0,
            mod_depth: 0.22 + (i % 5) as f32 * 0.10,
            fx_mix: 0.28 + (i % 4) as f32 * 0.08,
            reverb_mix: 0.38 + (i % 4) as f32 * 0.08,
            env_to_flt: 0.60 + (i % 4) as f32 * 0.16,
        }));
    }

    // 8. Chords & Stabs (30)
    let chord_names = [
        "Berlin Dub Techno Stab", "90s Rave Hoover", "Classic House Organ Stab", "Deep Chord Echo",
        "Phased Techno Stab", "Supersaw Festival Chord", "Detuned Warehouse Stab", "Analog Brass Stab",
        "Comb Dub Chord", "Juno Pad Stab", "Minimal Chord Hit", "Trance Euphoria Stab",
        "FM House Chord", "Warm Tape Dub Stab", "Acid Techno Chord", "S&H Modulated Stab",
        "UK Garage Chord", "Lo-Fi Dusty Chord", "Cyberpunk Brass Hit", "Retro Synthwave Stab",
        "Ring Mod Industrial Hit", "Lush 7th Chord Pad", "Dark Club Chord", "Bright Piano Stab",
        "Phaser Funk Chord", "Shimmering Reverb Stab", "Detroit Chord Delay", "Analog Saw Hit",
        "Big Room Chord Blast", "Velvet Night Stab",
    ];
    for (i, &name) in chord_names.iter().enumerate() {
        let f = i as f32;
        let topo = match i % 6 {
            0 => Topology::SupersawWide,
            1 => Topology::AnalogClassic,
            2 => Topology::WavetablePhaser,
            3 => Topology::CombResonator,
            4 => Topology::FmRingMod,
            _ => Topology::AnalogSampleHold,
        };
        out.push(build_recipe(&PatchRecipe {
            name,
            category: "Chords & Stabs",
            tags: &["chord", "stab", "house", "techno"],
            topo,
            osc_p0: match topo {
                Topology::SupersawWide => 0.42 + (i % 5) as f32 * 0.08,
                Topology::AnalogClassic => 0.10 + (f * 0.14) % 1.5,
                Topology::FmRingMod => 1.5 + (i % 4) as f32 * 0.5,
                _ => 0.15 + (f * 0.024) % 0.72,
            },
            osc_p1: match topo {
                Topology::SupersawWide => 0.78 + (i % 3) as f32 * 0.06,
                Topology::AnalogClassic => 0.0,
                Topology::FmRingMod => 1.3 + (i % 4) as f32 * 0.45,
                _ => 0.25 + (i % 4) as f32 * 0.05,
            },
            osc_p2: match topo {
                Topology::AnalogClassic => 0.28 + (i % 5) as f32 * 0.10,
                Topology::FmRingMod => 0.10 + (i % 3) as f32 * 0.05,
                _ => 0.0,
            },
            osc_p3: 0.20 + (i % 5) as f32 * 0.08,
            glide_ms: 0.0,
            cutoff: 620.0 + f * 90.0,
            res: 0.28 + (i % 5) as f32 * 0.09,
            drive: 1.18 + (i % 3) as f32 * 0.14,
            attack: 0.004 + (i % 4) as f32 * 0.004,
            decay: 0.22 + (i % 5) as f32 * 0.05,
            sustain: 0.45 + (i % 4) as f32 * 0.08,
            release: 0.32 + (i % 4) as f32 * 0.09,
            mod_rate: 0.65 + (i % 6) as f32 * 0.55,
            mod_depth: 0.28 + (i % 5) as f32 * 0.09,
            fx_mix: 0.35 + (i % 4) as f32 * 0.09,
            reverb_mix: 0.34 + (i % 4) as f32 * 0.08,
            env_to_flt: 0.95 + (i % 4) as f32 * 0.20,
        }));
    }

    // 9. FX & Sci-Fi (30)
    let fx_names = [
        "S&H Computer Telemetry", "Ring Mod Alien Signal", "Sci-Fi Laser Sweep", "Comb Jet Flanger",
        "Analog Phaser UFO", "Sub Drop Impact", "Cyberpunk Glitch Pulse", "R2D2 Random S&H",
        "Metallic Sonar Ping", "Dark Horror Drone", "Hyperdrive Riser", "Buchla Bongo Chaos",
        "Radio Static Morph", "Spaceship Engine Hum", "Time Warp Phaser", "Resonant Comb Wind",
        "FM Robot Chatter", "Deep Cavern Echo", "Plasma Beam Zap", "Quantum Slew Texture",
        "Hologram Shimmer FX", "Industrial Steam Comb", "Satellite Beacon FM", "Magnetic Field Pulse",
        "Gravity Well Sub", "Electric Arc Ring", "Alien Choir Texture", "Neon Rain S&H",
        "Portal Opening Swell", "Starship Bridge Hum",
    ];
    for (i, &name) in fx_names.iter().enumerate() {
        let f = i as f32;
        let topo = match i % 4 {
            0 => Topology::AnalogSampleHold,
            1 => Topology::FmRingMod,
            2 => Topology::CombResonator,
            _ => Topology::WavetablePhaser,
        };
        out.push(build_recipe(&PatchRecipe {
            name,
            category: "FX & Sci-Fi",
            tags: &["fx", "scifi", "analog"],
            topo,
            osc_p0: match topo {
                Topology::FmRingMod => 2.5 + (i % 6) as f32 * 0.85,
                _ => 0.25 + (f * 0.025) % 0.72,
            },
            osc_p1: match topo {
                Topology::FmRingMod => 2.8 + (i % 5) as f32 * 0.55,
                _ => 0.28 + (i % 5) as f32 * 0.05,
            },
            osc_p2: match topo {
                Topology::FmRingMod => 0.22 + (i % 4) as f32 * 0.06,
                _ => -6.0 + (i % 5) as f32 * 3.0,
            },
            osc_p3: -0.60 + (i % 7) as f32 * 0.20,
            glide_ms: 140.0 + (i % 4) as f32 * 60.0,
            cutoff: 420.0 + f * 85.0,
            res: if matches!(topo, Topology::CombResonator) {
                if i % 2 == 0 { 0.84 } else { -0.82 }
            } else {
                0.48 + (i % 5) as f32 * 0.08
            },
            drive: 1.25 + (i % 4) as f32 * 0.15,
            attack: 0.015 + (i % 5) as f32 * 0.018,
            decay: 0.45 + (i % 4) as f32 * 0.14,
            sustain: 0.72 + (i % 3) as f32 * 0.06,
            release: 0.75 + (i % 4) as f32 * 0.20,
            mod_rate: 4.0 + f * 0.75,
            mod_depth: 0.35 + (i % 5) as f32 * 0.12,
            fx_mix: 0.48 + (i % 4) as f32 * 0.08,
            reverb_mix: 0.42 + (i % 4) as f32 * 0.08,
            env_to_flt: 0.85 + (i % 4) as f32 * 0.22,
        }));
    }

    // 10. MPE & Expressive (29 + MicroFreak Expressive Glass = 30)
    let mpe_names = [
        "Touch-Morph Velvet Lead", "Pressure-Swell Cello", "Slide-Y Formant Voice", "Capacitive Glass Harp",
        "Expressive Glide Bass", "Aftertouch Phaser Pad", "MPE Bowed Comb String", "Dynamic FM Flute",
        "Finger-Vibrato Solo", "MicroFreak Wave-Slide", "Pressure-Bite Brass", "Touch-Space Shimmer",
        "Silky MPE Violin", "Slide-Y Acid Squelch", "Expressive Neon Lead", "Capacitive Choir Swell",
        "Touch-Slew Analog Pad", "MPE Kalimba Morph", "Pressure-Ring Bell", "Glide-X Synth Flute",
        "Expressive Horizon Pad", "Dynamic Velvet Horn", "Touch-Comb Dulcimer", "MPE Sub-Bass Glide",
        "Aftertouch Dream Saw", "Slide-Y Crystal Arp", "Expressive Retro Lead", "Capacitive Tape Strings",
        "MPE Starlight Solo",
    ];
    for (i, &name) in mpe_names.iter().enumerate() {
        let f = i as f32;
        let topo = match i % 5 {
            0 => Topology::WavetablePhaser,
            1 => Topology::AnalogClassic,
            2 => Topology::CombResonator,
            3 => Topology::FmRingMod,
            _ => Topology::AnalogSampleHold,
        };
        out.push(build_recipe(&PatchRecipe {
            name,
            category: "MPE & Expressive",
            tags: &["mpe", "expressive", "touch", "android"],
            topo,
            osc_p0: match topo {
                Topology::FmRingMod => 1.0 + (i % 5) as f32 * 0.5,
                Topology::AnalogClassic => 0.25 + (f * 0.14) % 1.5,
                _ => 0.18 + (f * 0.026) % 0.78,
            },
            osc_p1: match topo {
                Topology::FmRingMod => 1.1 + (i % 5) as f32 * 0.45,
                Topology::AnalogClassic => 0.0,
                _ => 0.20 + (i % 5) as f32 * 0.05,
            },
            osc_p2: match topo {
                Topology::AnalogClassic => 0.28 + (i % 5) as f32 * 0.10,
                Topology::FmRingMod => 0.08 + (i % 3) as f32 * 0.06,
                _ => 0.0,
            },
            osc_p3: -0.25 + (i % 6) as f32 * 0.12,
            glide_ms: 40.0 + (i % 5) as f32 * 22.0,
            cutoff: 880.0 + f * 115.0,
            res: 0.26 + (i % 5) as f32 * 0.08,
            drive: 1.14 + (i % 3) as f32 * 0.10,
            attack: 0.025 + (i % 5) as f32 * 0.015,
            decay: 0.42 + (i % 4) as f32 * 0.10,
            sustain: 0.80,
            release: 0.65 + (i % 4) as f32 * 0.15,
            mod_rate: 0.35 + (i % 6) as f32 * 0.45,
            mod_depth: 0.28 + (i % 5) as f32 * 0.10,
            fx_mix: 0.34 + (i % 4) as f32 * 0.08,
            reverb_mix: 0.36 + (i % 4) as f32 * 0.08,
            env_to_flt: 0.70 + (i % 4) as f32 * 0.16,
        }));
    }

    out
}
