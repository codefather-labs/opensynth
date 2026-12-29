//! 40 Hand-Crafted Iconic Legends & Pop/Club Hit Presets ("Legends & Hits" category):
//! - 10 × 90s Pop / Eurodance / Shura Era (Korg M1 Organ 2, M1 House Piano, D-50 Fantasia, DX7 EP, Lately Bass, Alpha Juno Hoover, JP-8000, Juno-106, Shura Disco Pluck, Polysix)
//! - 10 × Modern Russian Pop / Eldzhey / Deep & Slap House / Phonk (Slap House Bass, Rose Wine Pluck, Minimal Organ, Sayonara Granular Pad, FM Donk, Vocal Formant Lead, Imanbek Sub, Drift Phonk Cowbell & 808)
//! - 10 × 80s/90s World Synth Legends (OB-Xa Jump, Blinding Lights Juno, Daft Punk 303 & Talkbox, Prophet-5 Stranger Arp, Minimoog Shine On, CS-80 Vangelis, Depeche Mode Seq, DX7 Take On Me, TB-303 Acid)
//! - 10 × Modern Electronic & Cinema Icons (Deadmau5 Strobe, Hans Zimmer Braaam, Avicii Supersaw, Flume Granular Chord, Tame Impala Tape Keys, Skrillex Formant, Noisia Comb Reese, Kavinsky Bass, Porter Shimmer, Prodigy Bode Acid)

use crate::{
    MacroMapping, Preset, PresetCable, PresetMetadata, PresetModule, PresetParam, SCHEMA_VERSION,
};

#[derive(Clone, Copy)]
enum LegendEngine {
    /// FmOsc (with ADSR->index_cv) -> MoogLadderFilter -> VCA -> TapeSatComp -> StereoReverb -> Output
    FmClassic,
    /// AnalogOsc -> MoogLadderFilter -> VCA -> BbdChorus -> TapeSatComp -> Output
    AnalogIcon,
    /// SupersawOsc -> SvfFilter -> VCA -> StereoEqTilt -> ShimmerPitchDelay -> Output
    SupersawAnthem,
    /// WavetableOsc -> FormantFilter -> VCA -> TapeSatComp -> StereoReverb -> Output
    VocalFormant,
    /// WavetableOsc -> MoogLadderFilter -> VCA -> GranularCloud -> ShimmerPitchDelay -> Output
    GranularCinema,
    /// WavetableOsc -> CombFilter -> MoogLadderFilter -> VCA -> StereoEqTilt -> Output
    NeuroComb,
    /// AnalogOsc -> MoogLadderFilter -> VCA -> FreqShifter -> TapeSatComp -> Output
    BodeAcid,
}

struct LegendSpec {
    name: &'static str,
    tags: &'static [&'static str],
    engine: LegendEngine,
    p0: f32,       // waveform / fm_ratio / morph / supersaw detune
    p1: f32,       // detune_semi / fm_index / unison / supersaw mix
    p2: f32,       // pw / fm_fb / detune_semi
    p3: f32,       // sub_mix / bend
    glide_ms: f32,
    cutoff: f32,
    res: f32,
    drive: f32,
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    env_flt: f32,
    fx_a: f32,     // primary FX intensity (chorus mix / tape drive / vowel / grain mix / bode hz)
    fx_b: f32,     // secondary FX intensity (reverb mix / shimmer / width / comp)
}

fn build_legend(s: &LegendSpec) -> Preset {
    let mut tags: Vec<String> = s.tags.iter().map(|t| (*t).to_string()).collect();
    tags.push("legends".into());
    tags.push("hits".into());

    // Independent snappy exponential Filter/Mod ADSR (Node 9) for authentic analog punch
    // while Amp ADSR (Node 3) sustains the warm body without plastic organ flatness.
    let flt_env = PresetModule {
        id: 9,
        kind: "AdsrEnv".into(),
        params: vec![
            PresetParam { id: 0, value: (s.attack * 0.45).max(0.001) },
            PresetParam { id: 1, value: (s.decay * 0.48).clamp(0.055, 0.34) },
            PresetParam { id: 2, value: (s.sustain * 0.28).clamp(0.06, 0.30) },
            PresetParam { id: 3, value: (s.release * 0.65).clamp(0.04, 0.80) },
            PresetParam { id: 4, value: 0.74 },
        ],
        ui_pos: [220.0, 360.0],
    };

    match s.engine {
        LegendEngine::FmClassic => Preset {
            schema_version: SCHEMA_VERSION,
            metadata: PresetMetadata {
                name: s.name.into(),
                category: "Legends & Hits".into(),
                author: "OpenSynth Legends".into(),
                tags,
                desired_voices: 16,
                target_hint: Some("desktop".into()),
            },
            modules: vec![
                PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![PresetParam { id: 0, value: s.glide_ms }], ui_pos: [20.0, 20.0] },
                PresetModule {
                    id: 2, kind: "FmOsc".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.p0 },
                        PresetParam { id: 1, value: s.p1 },
                        PresetParam { id: 2, value: s.p2 },
                    ],
                    ui_pos: [220.0, 20.0],
                },
                PresetModule {
                    id: 3, kind: "AdsrEnv".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.attack },
                        PresetParam { id: 1, value: s.decay },
                        PresetParam { id: 2, value: s.sustain },
                        PresetParam { id: 3, value: s.release },
                        PresetParam { id: 4, value: 0.55 },
                    ],
                    ui_pos: [220.0, 220.0],
                },
                PresetModule {
                    id: 4, kind: "MoogLadderFilter".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.cutoff },
                        PresetParam { id: 1, value: s.res },
                        PresetParam { id: 2, value: s.drive },
                        PresetParam { id: 3, value: 0.55 },
                        PresetParam { id: 4, value: 0.80 },
                        PresetParam { id: 5, value: 0.34 },
                    ],
                    ui_pos: [440.0, 20.0],
                },
                PresetModule {
                    id: 5, kind: "AttenuverterMix".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.25 },
                        PresetParam { id: 2, value: 0.0 },
                        PresetParam { id: 3, value: 0.08 },
                    ],
                    ui_pos: [660.0, 20.0],
                },
                PresetModule {
                    id: 6, kind: "TapeSatComp".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.fx_a.clamp(0.1, 0.85) },
                        PresetParam { id: 1, value: 0.48 },
                        PresetParam { id: 2, value: 0.72 },
                        PresetParam { id: 3, value: 0.12 },
                        PresetParam { id: 4, value: 0.86 },
                    ],
                    ui_pos: [440.0, 220.0],
                },
                PresetModule {
                    id: 7, kind: "StereoReverb".into(),
                    params: vec![
                        PresetParam { id: 0, value: 0.82 },
                        PresetParam { id: 1, value: 0.72 },
                        PresetParam { id: 2, value: 0.50 },
                        PresetParam { id: 3, value: s.fx_b.clamp(0.06, 0.38) },
                    ],
                    ui_pos: [660.0, 220.0],
                },
                PresetModule {
                    id: 8, kind: "OutputSink".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.24 },
                        PresetParam { id: 1, value: 0.08 },
                        PresetParam { id: 2, value: 0.58 },
                        PresetParam { id: 3, value: 0.0 },
                    ],
                    ui_pos: [880.0, 120.0],
                },
                flt_env,
            ],
            cables: vec![
                PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 1, from_port: 4, to_node: 9, to_port: 0, amount: 1.0 },
                // Independent snappy Filter/FM ADSR (Node 9) for authentic DX7/M1/Slap House transient punch
                PresetCable { from_node: 9, from_port: 5, to_node: 2, to_port: 2, amount: 0.62 },
                PresetCable { from_node: 2, from_port: 4, to_node: 4, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 9, from_port: 5, to_node: 4, to_port: 1, amount: s.env_flt * 1.15 },
                PresetCable { from_node: 4, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 3, from_port: 5, to_node: 5, to_port: 2, amount: 1.0 },
                PresetCable { from_node: 5, from_port: 3, to_node: 6, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 6, from_port: 4, to_node: 7, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 6, from_port: 5, to_node: 7, to_port: 1, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 1, amount: 1.0 },
            ],
            macros: vec![
                MacroMapping { macro_index: 0, label: "Cutoff".into(), target_node: 4, target_param: 0, min: 160.0, max: 11000.0 },
                MacroMapping { macro_index: 1, label: "FM Bite".into(), target_node: 2, target_param: 1, min: 0.1, max: 5.0 },
                MacroMapping { macro_index: 2, label: "Tape Punch".into(), target_node: 6, target_param: 0, min: 0.0, max: 1.0 },
                MacroMapping { macro_index: 3, label: "Hall Space".into(), target_node: 7, target_param: 3, min: 0.0, max: 0.70 },
            ],
        },

        LegendEngine::AnalogIcon => Preset {
            schema_version: SCHEMA_VERSION,
            metadata: PresetMetadata {
                name: s.name.into(),
                category: "Legends & Hits".into(),
                author: "OpenSynth Legends".into(),
                tags,
                desired_voices: 16,
                target_hint: Some("desktop".into()),
            },
            modules: vec![
                PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![PresetParam { id: 0, value: s.glide_ms }], ui_pos: [20.0, 20.0] },
                PresetModule {
                    id: 2, kind: "AnalogOsc".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.p0 },
                        PresetParam { id: 1, value: s.p1 },
                        PresetParam { id: 2, value: s.p2 },
                        PresetParam { id: 3, value: s.p3 },
                        PresetParam { id: 4, value: 0.20 },
                        PresetParam { id: 6, value: 0.56 },
                    ],
                    ui_pos: [220.0, 20.0],
                },
                PresetModule {
                    id: 3, kind: "AdsrEnv".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.attack },
                        PresetParam { id: 1, value: s.decay },
                        PresetParam { id: 2, value: s.sustain },
                        PresetParam { id: 3, value: s.release },
                        PresetParam { id: 4, value: 0.48 },
                    ],
                    ui_pos: [220.0, 220.0],
                },
                PresetModule {
                    id: 4, kind: "MoogLadderFilter".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.cutoff },
                        PresetParam { id: 1, value: s.res },
                        PresetParam { id: 2, value: s.drive },
                        PresetParam { id: 3, value: 0.52 },
                        PresetParam { id: 4, value: 0.90 },
                        PresetParam { id: 5, value: 0.40 },
                    ],
                    ui_pos: [440.0, 20.0],
                },
                PresetModule {
                    id: 5, kind: "AttenuverterMix".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.22 },
                        PresetParam { id: 2, value: 0.0 },
                        PresetParam { id: 3, value: 0.08 },
                    ],
                    ui_pos: [660.0, 20.0],
                },
                PresetModule {
                    id: 6, kind: "BbdChorus".into(),
                    params: vec![
                        PresetParam { id: 0, value: 0.52 },
                        PresetParam { id: 1, value: 0.68 },
                        PresetParam { id: 2, value: s.fx_a.clamp(0.05, 0.55) },
                    ],
                    ui_pos: [440.0, 220.0],
                },
                PresetModule {
                    id: 7, kind: "TapeSatComp".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.fx_b.clamp(0.15, 0.78) },
                        PresetParam { id: 1, value: 0.44 },
                        PresetParam { id: 2, value: 0.70 },
                        PresetParam { id: 3, value: 0.16 },
                        PresetParam { id: 4, value: 0.85 },
                    ],
                    ui_pos: [660.0, 220.0],
                },
                PresetModule {
                    id: 8, kind: "OutputSink".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.24 },
                        PresetParam { id: 1, value: 0.10 },
                        PresetParam { id: 2, value: 0.62 },
                        PresetParam { id: 3, value: 0.0 },
                    ],
                    ui_pos: [880.0, 120.0],
                },
                flt_env,
            ],
            cables: vec![
                PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 1, from_port: 4, to_node: 9, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 2, from_port: 4, to_node: 4, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 9, from_port: 5, to_node: 4, to_port: 1, amount: s.env_flt * 1.18 },
                PresetCable { from_node: 4, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 3, from_port: 5, to_node: 5, to_port: 2, amount: 1.0 },
                PresetCable { from_node: 5, from_port: 3, to_node: 6, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 6, from_port: 5, to_node: 7, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 6, from_port: 6, to_node: 7, to_port: 1, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 1, amount: 1.0 },
            ],
            macros: vec![
                MacroMapping { macro_index: 0, label: "Filter Cutoff".into(), target_node: 4, target_param: 0, min: 120.0, max: 11000.0 },
                MacroMapping { macro_index: 1, label: "VCO Fatness".into(), target_node: 2, target_param: 6, min: 0.0, max: 1.0 },
                MacroMapping { macro_index: 2, label: "Juno Chorus".into(), target_node: 6, target_param: 2, min: 0.0, max: 0.80 },
                MacroMapping { macro_index: 3, label: "Tape Warmth".into(), target_node: 7, target_param: 0, min: 0.0, max: 1.0 },
            ],
        },

        LegendEngine::SupersawAnthem => Preset {
            schema_version: SCHEMA_VERSION,
            metadata: PresetMetadata {
                name: s.name.into(),
                category: "Legends & Hits".into(),
                author: "OpenSynth Legends".into(),
                tags,
                desired_voices: 16,
                target_hint: Some("desktop".into()),
            },
            modules: vec![
                PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![PresetParam { id: 0, value: s.glide_ms }], ui_pos: [20.0, 20.0] },
                PresetModule {
                    id: 2, kind: "SupersawOsc".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.p0.clamp(0.15, 0.90) },
                        PresetParam { id: 1, value: s.p1.clamp(0.60, 1.0) },
                    ],
                    ui_pos: [220.0, 20.0],
                },
                PresetModule {
                    id: 3, kind: "AdsrEnv".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.attack },
                        PresetParam { id: 1, value: s.decay },
                        PresetParam { id: 2, value: s.sustain },
                        PresetParam { id: 3, value: s.release },
                        PresetParam { id: 4, value: 0.45 },
                    ],
                    ui_pos: [220.0, 220.0],
                },
                PresetModule {
                    id: 4, kind: "SvfFilter".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.cutoff },
                        PresetParam { id: 1, value: s.res },
                        PresetParam { id: 2, value: s.drive },
                        PresetParam { id: 3, value: 0.0 },
                    ],
                    ui_pos: [440.0, 20.0],
                },
                PresetModule {
                    id: 5, kind: "AttenuverterMix".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.42 },
                        PresetParam { id: 2, value: 0.0 },
                        PresetParam { id: 3, value: 0.04 },
                    ],
                    ui_pos: [660.0, 20.0],
                },
                PresetModule {
                    id: 6, kind: "StereoEqTilt".into(),
                    params: vec![
                        PresetParam { id: 0, value: 2.5 },
                        PresetParam { id: 1, value: 2.5 },
                        PresetParam { id: 2, value: s.fx_a.clamp(-0.5, 0.5) },
                        PresetParam { id: 3, value: 1.45 },
                        PresetParam { id: 4, value: 0.75 },
                    ],
                    ui_pos: [440.0, 220.0],
                },
                PresetModule {
                    id: 7, kind: "ShimmerPitchDelay".into(),
                    params: vec![
                        PresetParam { id: 0, value: 0.22 },
                        PresetParam { id: 1, value: 0.46 },
                        PresetParam { id: 2, value: 12.0 },
                        PresetParam { id: 3, value: 0.35 },
                        PresetParam { id: 4, value: s.fx_b.clamp(0.10, 0.40) },
                    ],
                    ui_pos: [660.0, 220.0],
                },
                PresetModule {
                    id: 8, kind: "OutputSink".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.42 },
                        PresetParam { id: 1, value: 0.06 },
                        PresetParam { id: 2, value: 0.68 },
                        PresetParam { id: 3, value: 0.0 },
                    ],
                    ui_pos: [880.0, 120.0],
                },
                flt_env,
            ],
            cables: vec![
                PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 1, from_port: 4, to_node: 9, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 2, from_port: 3, to_node: 4, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 2, from_port: 4, to_node: 4, to_port: 5, amount: 1.0 },
                PresetCable { from_node: 9, from_port: 5, to_node: 4, to_port: 1, amount: s.env_flt * 1.15 },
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
                MacroMapping { macro_index: 0, label: "SVF Cutoff".into(), target_node: 4, target_param: 0, min: 300.0, max: 14000.0 },
                MacroMapping { macro_index: 1, label: "Saw Detune".into(), target_node: 2, target_param: 0, min: 0.08, max: 0.95 },
                MacroMapping { macro_index: 2, label: "Stereo Width".into(), target_node: 6, target_param: 3, min: 0.5, max: 2.0 },
                MacroMapping { macro_index: 3, label: "Anthem Echo".into(), target_node: 7, target_param: 4, min: 0.0, max: 0.70 },
            ],
        },

        LegendEngine::VocalFormant => Preset {
            schema_version: SCHEMA_VERSION,
            metadata: PresetMetadata {
                name: s.name.into(),
                category: "Legends & Hits".into(),
                author: "OpenSynth Legends".into(),
                tags,
                desired_voices: 12,
                target_hint: Some("desktop".into()),
            },
            modules: vec![
                PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![PresetParam { id: 0, value: s.glide_ms }], ui_pos: [20.0, 20.0] },
                PresetModule {
                    id: 2, kind: "WavetableOsc".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.p0 },
                        PresetParam { id: 1, value: s.p1 },
                        PresetParam { id: 2, value: s.p2 },
                        PresetParam { id: 3, value: s.p3 },
                        PresetParam { id: 4, value: 0.28 },
                    ],
                    ui_pos: [220.0, 20.0],
                },
                PresetModule {
                    id: 3, kind: "AdsrEnv".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.attack },
                        PresetParam { id: 1, value: s.decay },
                        PresetParam { id: 2, value: s.sustain },
                        PresetParam { id: 3, value: s.release },
                        PresetParam { id: 4, value: 0.50 },
                    ],
                    ui_pos: [220.0, 220.0],
                },
                PresetModule {
                    id: 4, kind: "FormantFilter".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.fx_a.clamp(0.0, 3.8) },
                        PresetParam { id: 1, value: s.res.clamp(0.35, 0.85) },
                        PresetParam { id: 2, value: 1.0 },
                        PresetParam { id: 3, value: 0.80 },
                    ],
                    ui_pos: [440.0, 20.0],
                },
                PresetModule {
                    id: 5, kind: "AttenuverterMix".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.28 },
                        PresetParam { id: 2, value: 0.0 },
                        PresetParam { id: 3, value: 0.08 },
                    ],
                    ui_pos: [660.0, 20.0],
                },
                PresetModule {
                    id: 6, kind: "TapeSatComp".into(),
                    params: vec![
                        PresetParam { id: 0, value: 0.45 },
                        PresetParam { id: 1, value: 0.50 },
                        PresetParam { id: 2, value: 0.72 },
                        PresetParam { id: 3, value: 0.12 },
                        PresetParam { id: 4, value: 0.88 },
                    ],
                    ui_pos: [440.0, 220.0],
                },
                PresetModule {
                    id: 7, kind: "StereoReverb".into(),
                    params: vec![
                        PresetParam { id: 0, value: 0.82 },
                        PresetParam { id: 1, value: 0.74 },
                        PresetParam { id: 2, value: 0.50 },
                        PresetParam { id: 3, value: s.fx_b.clamp(0.08, 0.35) },
                    ],
                    ui_pos: [660.0, 220.0],
                },
                PresetModule {
                    id: 8, kind: "OutputSink".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.28 },
                        PresetParam { id: 1, value: 0.08 },
                        PresetParam { id: 2, value: 0.60 },
                        PresetParam { id: 3, value: 0.0 },
                    ],
                    ui_pos: [880.0, 120.0],
                },
                flt_env,
            ],
            cables: vec![
                PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 1, from_port: 4, to_node: 9, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 9, from_port: 5, to_node: 4, to_port: 1, amount: s.env_flt * 0.65 },
                PresetCable { from_node: 2, from_port: 3, to_node: 4, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 4, from_port: 3, to_node: 5, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 3, from_port: 5, to_node: 5, to_port: 2, amount: 1.0 },
                PresetCable { from_node: 5, from_port: 3, to_node: 6, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 6, from_port: 4, to_node: 7, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 6, from_port: 5, to_node: 7, to_port: 1, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 1, amount: 1.0 },
            ],
            macros: vec![
                MacroMapping { macro_index: 0, label: "Vowel A-U".into(), target_node: 4, target_param: 0, min: 0.0, max: 4.0 },
                MacroMapping { macro_index: 1, label: "WT Morph".into(), target_node: 2, target_param: 0, min: 0.0, max: 1.0 },
                MacroMapping { macro_index: 2, label: "Tape Punch".into(), target_node: 6, target_param: 0, min: 0.0, max: 1.0 },
                MacroMapping { macro_index: 3, label: "Hall Space".into(), target_node: 7, target_param: 3, min: 0.0, max: 0.70 },
            ],
        },

        LegendEngine::GranularCinema => Preset {
            schema_version: SCHEMA_VERSION,
            metadata: PresetMetadata {
                name: s.name.into(),
                category: "Legends & Hits".into(),
                author: "OpenSynth Legends".into(),
                tags,
                desired_voices: 12,
                target_hint: Some("desktop".into()),
            },
            modules: vec![
                PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![PresetParam { id: 0, value: s.glide_ms }], ui_pos: [20.0, 20.0] },
                PresetModule {
                    id: 2, kind: "WavetableOsc".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.p0 },
                        PresetParam { id: 1, value: s.p1 },
                        PresetParam { id: 2, value: s.p2 },
                        PresetParam { id: 3, value: s.p3 },
                        PresetParam { id: 4, value: 0.30 },
                    ],
                    ui_pos: [220.0, 20.0],
                },
                PresetModule {
                    id: 3, kind: "AdsrEnv".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.attack },
                        PresetParam { id: 1, value: s.decay },
                        PresetParam { id: 2, value: s.sustain },
                        PresetParam { id: 3, value: s.release },
                        PresetParam { id: 4, value: 0.45 },
                    ],
                    ui_pos: [220.0, 220.0],
                },
                PresetModule {
                    id: 4, kind: "MoogLadderFilter".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.cutoff },
                        PresetParam { id: 1, value: s.res },
                        PresetParam { id: 2, value: s.drive },
                        PresetParam { id: 3, value: 0.50 },
                        PresetParam { id: 4, value: 0.85 },
                        PresetParam { id: 5, value: 0.36 },
                    ],
                    ui_pos: [440.0, 20.0],
                },
                PresetModule {
                    id: 5, kind: "AttenuverterMix".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.24 },
                        PresetParam { id: 2, value: 0.0 },
                        PresetParam { id: 3, value: 0.06 },
                    ],
                    ui_pos: [660.0, 20.0],
                },
                PresetModule {
                    id: 6, kind: "GranularCloud".into(),
                    params: vec![
                        PresetParam { id: 0, value: 78.0 },
                        PresetParam { id: 1, value: 0.76 },
                        PresetParam { id: 2, value: 12.0 },
                        PresetParam { id: 3, value: 0.86 },
                        PresetParam { id: 4, value: 0.0 },
                        PresetParam { id: 5, value: s.fx_a.clamp(0.18, 0.52) },
                    ],
                    ui_pos: [440.0, 220.0],
                },
                PresetModule {
                    id: 7, kind: "ShimmerPitchDelay".into(),
                    params: vec![
                        PresetParam { id: 0, value: 0.24 },
                        PresetParam { id: 1, value: 0.52 },
                        PresetParam { id: 2, value: 12.0 },
                        PresetParam { id: 3, value: 0.48 },
                        PresetParam { id: 4, value: s.fx_b.clamp(0.12, 0.38) },
                    ],
                    ui_pos: [660.0, 220.0],
                },
                PresetModule {
                    id: 8, kind: "OutputSink".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.28 },
                        PresetParam { id: 1, value: 0.08 },
                        PresetParam { id: 2, value: 0.65 },
                        PresetParam { id: 3, value: 0.0 },
                    ],
                    ui_pos: [880.0, 120.0],
                },
                flt_env,
            ],
            cables: vec![
                PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 1, from_port: 4, to_node: 9, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 2, from_port: 3, to_node: 4, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 2, from_port: 4, to_node: 4, to_port: 5, amount: 1.0 },
                PresetCable { from_node: 9, from_port: 5, to_node: 4, to_port: 1, amount: s.env_flt * 1.15 },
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
                MacroMapping { macro_index: 1, label: "Grain Mix".into(), target_node: 6, target_param: 5, min: 0.0, max: 0.85 },
                MacroMapping { macro_index: 2, label: "Freeze".into(), target_node: 6, target_param: 4, min: 0.0, max: 1.0 },
                MacroMapping { macro_index: 3, label: "Shimmer".into(), target_node: 7, target_param: 4, min: 0.0, max: 0.75 },
            ],
        },

        LegendEngine::NeuroComb => Preset {
            schema_version: SCHEMA_VERSION,
            metadata: PresetMetadata {
                name: s.name.into(),
                category: "Legends & Hits".into(),
                author: "OpenSynth Legends".into(),
                tags,
                desired_voices: 12,
                target_hint: Some("desktop".into()),
            },
            modules: vec![
                PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![PresetParam { id: 0, value: s.glide_ms }], ui_pos: [20.0, 20.0] },
                PresetModule {
                    id: 2, kind: "WavetableOsc".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.p0 },
                        PresetParam { id: 1, value: s.p1 },
                        PresetParam { id: 2, value: s.p2 },
                        PresetParam { id: 3, value: s.p3 },
                        PresetParam { id: 4, value: 0.35 },
                    ],
                    ui_pos: [220.0, 20.0],
                },
                PresetModule {
                    id: 3, kind: "AdsrEnv".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.attack },
                        PresetParam { id: 1, value: s.decay },
                        PresetParam { id: 2, value: s.sustain },
                        PresetParam { id: 3, value: s.release },
                        PresetParam { id: 4, value: 0.50 },
                    ],
                    ui_pos: [220.0, 220.0],
                },
                PresetModule {
                    id: 4, kind: "CombFilter".into(),
                    params: vec![
                        PresetParam { id: 0, value: 261.63 },
                        PresetParam { id: 1, value: s.fx_a.clamp(-0.78, 0.78) },
                        PresetParam { id: 2, value: 0.55 },
                        PresetParam { id: 3, value: 0.45 },
                        PresetParam { id: 4, value: 1.0 },
                    ],
                    ui_pos: [440.0, 20.0],
                },
                PresetModule {
                    id: 5, kind: "MoogLadderFilter".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.cutoff },
                        PresetParam { id: 1, value: s.res },
                        PresetParam { id: 2, value: s.drive },
                        PresetParam { id: 3, value: 0.45 },
                        PresetParam { id: 4, value: 0.90 },
                        PresetParam { id: 5, value: 0.38 },
                    ],
                    ui_pos: [550.0, 20.0],
                },
                PresetModule {
                    id: 6, kind: "AttenuverterMix".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.24 },
                        PresetParam { id: 2, value: 0.0 },
                        PresetParam { id: 3, value: 0.08 },
                    ],
                    ui_pos: [660.0, 20.0],
                },
                PresetModule {
                    id: 7, kind: "StereoEqTilt".into(),
                    params: vec![
                        PresetParam { id: 0, value: 3.5 },
                        PresetParam { id: 1, value: 2.0 },
                        PresetParam { id: 2, value: 0.08 },
                        PresetParam { id: 3, value: s.fx_b.clamp(1.0, 1.8) },
                        PresetParam { id: 4, value: 1.0 },
                    ],
                    ui_pos: [660.0, 220.0],
                },
                PresetModule {
                    id: 8, kind: "OutputSink".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.24 },
                        PresetParam { id: 1, value: 0.08 },
                        PresetParam { id: 2, value: 0.58 },
                        PresetParam { id: 3, value: 0.0 },
                    ],
                    ui_pos: [880.0, 120.0],
                },
                flt_env,
            ],
            cables: vec![
                PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 1, from_port: 4, to_node: 9, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 2, from_port: 3, to_node: 4, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 4, from_port: 3, to_node: 5, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 9, from_port: 5, to_node: 5, to_port: 1, amount: s.env_flt * 1.18 },
                PresetCable { from_node: 5, from_port: 4, to_node: 6, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 3, from_port: 5, to_node: 6, to_port: 2, amount: 1.0 },
                PresetCable { from_node: 6, from_port: 3, to_node: 7, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 1, amount: 1.0 },
            ],
            macros: vec![
                MacroMapping { macro_index: 0, label: "Filter Bite".into(), target_node: 5, target_param: 0, min: 140.0, max: 8500.0 },
                MacroMapping { macro_index: 1, label: "Comb Growl".into(), target_node: 4, target_param: 1, min: -0.85, max: 0.85 },
                MacroMapping { macro_index: 2, label: "Sub Boost".into(), target_node: 7, target_param: 0, min: -6.0, max: 10.0 },
                MacroMapping { macro_index: 3, label: "Stereo Width".into(), target_node: 7, target_param: 3, min: 0.5, max: 2.0 },
            ],
        },

        LegendEngine::BodeAcid => Preset {
            schema_version: SCHEMA_VERSION,
            metadata: PresetMetadata {
                name: s.name.into(),
                category: "Legends & Hits".into(),
                author: "OpenSynth Legends".into(),
                tags,
                desired_voices: 8,
                target_hint: Some("desktop".into()),
            },
            modules: vec![
                PresetModule { id: 1, kind: "ExpressiveInput".into(), params: vec![PresetParam { id: 0, value: s.glide_ms }], ui_pos: [20.0, 20.0] },
                PresetModule {
                    id: 2, kind: "AnalogOsc".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.p0 },
                        PresetParam { id: 1, value: s.p1 },
                        PresetParam { id: 2, value: s.p2 },
                        PresetParam { id: 3, value: s.p3 },
                        PresetParam { id: 4, value: 0.14 },
                        PresetParam { id: 6, value: 0.30 },
                    ],
                    ui_pos: [220.0, 20.0],
                },
                PresetModule {
                    id: 3, kind: "AdsrEnv".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.attack },
                        PresetParam { id: 1, value: s.decay },
                        PresetParam { id: 2, value: s.sustain },
                        PresetParam { id: 3, value: s.release },
                        PresetParam { id: 4, value: 0.72 },
                    ],
                    ui_pos: [220.0, 220.0],
                },
                PresetModule {
                    id: 4, kind: "MoogLadderFilter".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.cutoff },
                        PresetParam { id: 1, value: s.res },
                        PresetParam { id: 2, value: s.drive },
                        PresetParam { id: 3, value: 0.55 },
                        PresetParam { id: 4, value: 1.0 },
                        PresetParam { id: 5, value: 0.42 },
                    ],
                    ui_pos: [440.0, 20.0],
                },
                PresetModule {
                    id: 5, kind: "AttenuverterMix".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.24 },
                        PresetParam { id: 2, value: 0.0 },
                        PresetParam { id: 3, value: 0.10 },
                    ],
                    ui_pos: [660.0, 20.0],
                },
                PresetModule {
                    id: 6, kind: "FreqShifter".into(),
                    params: vec![
                        PresetParam { id: 0, value: s.fx_a },
                        PresetParam { id: 1, value: 0.75 },
                        PresetParam { id: 2, value: 0.14 },
                        PresetParam { id: 3, value: s.fx_b.clamp(0.08, 0.48) },
                    ],
                    ui_pos: [440.0, 220.0],
                },
                PresetModule {
                    id: 7, kind: "TapeSatComp".into(),
                    params: vec![
                        PresetParam { id: 0, value: 0.52 },
                        PresetParam { id: 1, value: 0.50 },
                        PresetParam { id: 2, value: 0.68 },
                        PresetParam { id: 3, value: 0.08 },
                        PresetParam { id: 4, value: 0.88 },
                    ],
                    ui_pos: [660.0, 220.0],
                },
                PresetModule {
                    id: 8, kind: "OutputSink".into(),
                    params: vec![
                        PresetParam { id: 0, value: 1.22 },
                        PresetParam { id: 1, value: 0.08 },
                        PresetParam { id: 2, value: 0.55 },
                        PresetParam { id: 3, value: 0.0 },
                    ],
                    ui_pos: [880.0, 120.0],
                },
                flt_env,
            ],
            cables: vec![
                PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 1, from_port: 4, to_node: 9, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 2, from_port: 4, to_node: 4, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 9, from_port: 5, to_node: 4, to_port: 1, amount: s.env_flt * 1.25 },
                PresetCable { from_node: 4, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 3, from_port: 5, to_node: 5, to_port: 2, amount: 1.0 },
                PresetCable { from_node: 5, from_port: 3, to_node: 6, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 6, from_port: 4, to_node: 7, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 6, from_port: 5, to_node: 7, to_port: 1, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 },
                PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 1, amount: 1.0 },
            ],
            macros: vec![
                MacroMapping { macro_index: 0, label: "Acid Cutoff".into(), target_node: 4, target_param: 0, min: 100.0, max: 6500.0 },
                MacroMapping { macro_index: 1, label: "Resonance".into(), target_node: 4, target_param: 1, min: 0.1, max: 0.92 },
                MacroMapping { macro_index: 2, label: "Bode Shift".into(), target_node: 6, target_param: 0, min: -120.0, max: 120.0 },
                MacroMapping { macro_index: 3, label: "Tape Drive".into(), target_node: 7, target_param: 0, min: 0.0, max: 1.0 },
            ],
        },
    }
}

/// 40 Iconic World Synth & Pop/Club Hit Presets ("Legends & Hits" category).
pub fn legendary_presets() -> Vec<Preset> {
    let specs: &[LegendSpec] = &[
        // =====================================================================
        // PILLAR 1: 90s Pop / Eurodance / Shura Era (10)
        // =====================================================================
        LegendSpec {
            name: "Korg M1 Organ 2 (90s House)",
            tags: &["korg-m1", "organ", "shura", "90s-house", "eldzhey"],
            engine: LegendEngine::FmClassic,
            p0: 2.0, p1: 0.55, p2: 0.08, p3: 0.0, glide_ms: 0.0,
            cutoff: 1650.0, res: 0.18, drive: 1.25, attack: 0.002, decay: 0.22, sustain: 0.42, release: 0.18,
            env_flt: 0.85, fx_a: 0.42, fx_b: 0.14,
        },
        LegendSpec {
            name: "Korg M1 House Piano",
            tags: &["korg-m1", "piano", "90s-pop", "shura", "eurodance"],
            engine: LegendEngine::FmClassic,
            p0: 3.0, p1: 0.72, p2: 0.10, p3: 0.0, glide_ms: 0.0,
            cutoff: 2400.0, res: 0.12, drive: 1.14, attack: 0.002, decay: 0.32, sustain: 0.28, release: 0.28,
            env_flt: 0.95, fx_a: 0.38, fx_b: 0.32,
        },
        LegendSpec {
            name: "Roland D-50 Fantasia Pad",
            tags: &["roland-d50", "fantasia", "90s-pop", "shura", "bell-pad"],
            engine: LegendEngine::GranularCinema,
            p0: 0.72, p1: 0.28, p2: 0.0, p3: 0.0, glide_ms: 0.0,
            cutoff: 2400.0, res: 0.20, drive: 1.10, attack: 0.045, decay: 0.65, sustain: 0.84, release: 1.15,
            env_flt: 0.60, fx_a: 0.38, fx_b: 0.32,
        },
        LegendSpec {
            name: "Yamaha DX7 E.Piano 1",
            tags: &["yamaha-dx7", "epiano", "80s-pop", "90s-pop", "ballad"],
            engine: LegendEngine::FmClassic,
            p0: 1.0, p1: 0.68, p2: 0.06, p3: 0.0, glide_ms: 0.0,
            cutoff: 2900.0, res: 0.12, drive: 1.08, attack: 0.003, decay: 0.48, sustain: 0.45, release: 0.48,
            env_flt: 0.72, fx_a: 0.28, fx_b: 0.28,
        },
        LegendSpec {
            name: "Yamaha TX81Z Lately Bass",
            tags: &["tx81z", "lately-bass", "90s-pop", "shura", "house"],
            engine: LegendEngine::FmClassic,
            p0: 1.5, p1: 1.05, p2: 0.12, p3: 0.0, glide_ms: 0.0,
            cutoff: 520.0, res: 0.24, drive: 1.40, attack: 0.002, decay: 0.18, sustain: 0.48, release: 0.14,
            env_flt: 1.28, fx_a: 0.56, fx_b: 0.08,
        },
        LegendSpec {
            name: "Alpha Juno 90s Hoover",
            tags: &["alpha-juno", "hoover", "90s-rave", "eurodance", "scooter"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.65, p1: 0.0, p2: 0.24, p3: 0.35, glide_ms: 85.0,
            cutoff: 2100.0, res: 0.32, drive: 1.42, attack: 0.015, decay: 0.38, sustain: 0.82, release: 0.32,
            env_flt: 0.78, fx_a: 0.48, fx_b: 0.52,
        },
        LegendSpec {
            name: "JP-8000 Eurodance Anthem",
            tags: &["jp-8000", "supersaw", "eurodance", "ruki-vverh", "trance"],
            engine: LegendEngine::SupersawAnthem,
            p0: 0.58, p1: 0.88, p2: 0.0, p3: 0.0, glide_ms: 20.0,
            cutoff: 3800.0, res: 0.22, drive: 1.12, attack: 0.006, decay: 0.35, sustain: 0.82, release: 0.45,
            env_flt: 0.70, fx_a: 0.18, fx_b: 0.30,
        },
        LegendSpec {
            name: "Juno-106 Pop Chorus Brass",
            tags: &["juno-106", "brass", "80s-pop", "90s-pop", "shura"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.18, p1: 0.0, p2: 0.38, p3: 0.25, glide_ms: 0.0,
            cutoff: 1350.0, res: 0.22, drive: 1.18, attack: 0.022, decay: 0.42, sustain: 0.76, release: 0.42,
            env_flt: 0.82, fx_a: 0.44, fx_b: 0.34,
        },
        LegendSpec {
            name: "Shura 90s Disco Pluck",
            tags: &["shura", "90s-pop", "disco", "pluck", "eurodance"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.42, p1: 0.0, p2: 0.28, p3: 0.22, glide_ms: 0.0,
            cutoff: 780.0, res: 0.28, drive: 1.24, attack: 0.003, decay: 0.22, sustain: 0.36, release: 0.28,
            env_flt: 1.15, fx_a: 0.40, fx_b: 0.36,
        },
        LegendSpec {
            name: "Korg Polysix Warm Strings",
            tags: &["korg-polysix", "strings", "90s-pop", "shura", "analog"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.32, p1: 0.0, p2: 0.46, p3: 0.18, glide_ms: 0.0,
            cutoff: 1500.0, res: 0.16, drive: 1.12, attack: 0.065, decay: 0.58, sustain: 0.86, release: 0.95,
            env_flt: 0.48, fx_a: 0.50, fx_b: 0.32,
        },

        // =====================================================================
        // PILLAR 2: Modern Pop / Eldzhey / Deep & Slap House / Phonk (10)
        // =====================================================================
        LegendSpec {
            name: "Eldzhey Slap House Bass",
            tags: &["eldzhey", "slap-house", "brazilian-bass", "club", "bass"],
            engine: LegendEngine::FmClassic,
            p0: 1.0, p1: 0.78, p2: 0.08, p3: 0.0, glide_ms: 12.0,
            cutoff: 290.0, res: 0.28, drive: 1.54, attack: 0.002, decay: 0.16, sustain: 0.42, release: 0.12,
            env_flt: 1.48, fx_a: 0.66, fx_b: 0.06,
        },
        LegendSpec {
            name: "Rose Wine Dreamy Pluck",
            tags: &["eldzhey", "rozovoe-vino", "feduk", "deep-house", "pluck"],
            engine: LegendEngine::GranularCinema,
            p0: 0.18, p1: 0.24, p2: 0.0, p3: 0.0, glide_ms: 0.0,
            cutoff: 920.0, res: 0.22, drive: 1.18, attack: 0.004, decay: 0.26, sustain: 0.40, release: 0.42,
            env_flt: 0.95, fx_a: 0.30, fx_b: 0.28,
        },
        LegendSpec {
            name: "Minimal Dark Club Organ",
            tags: &["eldzhey", "minimal", "deep-house", "organ", "club"],
            engine: LegendEngine::FmClassic,
            p0: 2.0, p1: 0.48, p2: 0.06, p3: 0.0, glide_ms: 0.0,
            cutoff: 780.0, res: 0.20, drive: 1.32, attack: 0.002, decay: 0.20, sustain: 0.48, release: 0.16,
            env_flt: 0.92, fx_a: 0.56, fx_b: 0.14,
        },
        LegendSpec {
            name: "Sayonara Granular Pad",
            tags: &["eldzhey", "sayonara", "pad", "granular", "modern-pop"],
            engine: LegendEngine::GranularCinema,
            p0: 0.14, p1: 0.30, p2: 0.0, p3: 0.0, glide_ms: 0.0,
            cutoff: 1350.0, res: 0.20, drive: 1.14, attack: 0.055, decay: 0.62, sustain: 0.86, release: 1.25,
            env_flt: 0.55, fx_a: 0.44, fx_b: 0.34,
        },
        LegendSpec {
            name: "Future House FM Donk",
            tags: &["future-house", "eldzhey", "donk", "fm-bass", "club"],
            engine: LegendEngine::FmClassic,
            p0: 2.5, p1: 1.28, p2: 0.12, p3: 0.0, glide_ms: 0.0,
            cutoff: 640.0, res: 0.30, drive: 1.38, attack: 0.002, decay: 0.16, sustain: 0.32, release: 0.14,
            env_flt: 1.25, fx_a: 0.58, fx_b: 0.12,
        },
        LegendSpec {
            name: "Pop Vocal Formant Lead",
            tags: &["eldzhey", "modern-pop", "vocal-chop", "formant", "lead"],
            engine: LegendEngine::VocalFormant,
            p0: 0.22, p1: 0.24, p2: 0.0, p3: 0.0, glide_ms: 35.0,
            cutoff: 2400.0, res: 0.62, drive: 1.20, attack: 0.010, decay: 0.34, sustain: 0.78, release: 0.38,
            env_flt: 0.68, fx_a: 1.2, fx_b: 0.26,
        },
        LegendSpec {
            name: "Imanbek Deep Sub Bounce",
            tags: &["imanbek", "slap-house", "deep-house", "sub", "bass"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.08, p1: -12.0, p2: 0.45, p3: 0.65, glide_ms: 25.0,
            cutoff: 320.0, res: 0.24, drive: 1.44, attack: 0.003, decay: 0.20, sustain: 0.55, release: 0.16,
            env_flt: 1.20, fx_a: 0.12, fx_b: 0.62,
        },
        LegendSpec {
            name: "Drift Phonk 808 Cowbell",
            tags: &["phonk", "cowbell", "808", "drift", "memphis"],
            engine: LegendEngine::FmClassic,
            p0: 1.48, p1: 1.35, p2: 0.18, p3: 0.0, glide_ms: 0.0,
            cutoff: 2200.0, res: 0.34, drive: 1.40, attack: 0.002, decay: 0.18, sustain: 0.28, release: 0.16,
            env_flt: 0.75, fx_a: 0.60, fx_b: 0.16,
        },
        LegendSpec {
            name: "Phonk Glide 808 Sub",
            tags: &["phonk", "808", "sub", "glide", "trap"],
            engine: LegendEngine::AnalogIcon,
            p0: 1.75, p1: -12.0, p2: 0.50, p3: 0.72, glide_ms: 75.0,
            cutoff: 260.0, res: 0.18, drive: 1.55, attack: 0.003, decay: 0.42, sustain: 0.74, release: 0.28,
            env_flt: 0.85, fx_a: 0.06, fx_b: 0.68,
        },
        LegendSpec {
            name: "Club Night Sidechain Saw",
            tags: &["eldzhey", "club", "house", "supersaw", "chords"],
            engine: LegendEngine::SupersawAnthem,
            p0: 0.46, p1: 0.84, p2: 0.0, p3: 0.0, glide_ms: 0.0,
            cutoff: 1850.0, res: 0.22, drive: 1.15, attack: 0.025, decay: 0.28, sustain: 0.70, release: 0.32,
            env_flt: 0.80, fx_a: 0.10, fx_b: 0.24,
        },

        // =====================================================================
        // PILLAR 3: 80s/90s World Synth Legends (10)
        // =====================================================================
        LegendSpec {
            name: "OB-Xa Jump Poly Brass",
            tags: &["oberheim", "ob-xa", "van-halen", "jump", "80s-brass"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.04, p1: 0.0, p2: 0.50, p3: 0.15, glide_ms: 0.0,
            cutoff: 2600.0, res: 0.20, drive: 1.24, attack: 0.008, decay: 0.36, sustain: 0.84, release: 0.38,
            env_flt: 0.65, fx_a: 0.32, fx_b: 0.40,
        },
        LegendSpec {
            name: "Blinding Lights Juno Lead",
            tags: &["the-weeknd", "synthwave", "juno", "80s-lead", "hit"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.24, p1: 0.0, p2: 0.32, p3: 0.22, glide_ms: 15.0,
            cutoff: 2200.0, res: 0.24, drive: 1.28, attack: 0.006, decay: 0.30, sustain: 0.78, release: 0.32,
            env_flt: 0.78, fx_a: 0.42, fx_b: 0.46,
        },
        LegendSpec {
            name: "Daft Punk 303 Acid Funk",
            tags: &["daft-punk", "tb-303", "acid", "funk", "lead"],
            engine: LegendEngine::BodeAcid,
            p0: 0.10, p1: 0.0, p2: 0.35, p3: 0.20, glide_ms: 45.0,
            cutoff: 520.0, res: 0.62, drive: 1.65, attack: 0.003, decay: 0.24, sustain: 0.48, release: 0.20,
            env_flt: 1.28, fx_a: 3.5, fx_b: 0.14,
        },
        LegendSpec {
            name: "Daft Punk Talkbox Bass",
            tags: &["daft-punk", "talkbox", "formant", "funk", "bass"],
            engine: LegendEngine::VocalFormant,
            p0: 0.36, p1: 0.18, p2: -12.0, p3: 0.0, glide_ms: 30.0,
            cutoff: 1800.0, res: 0.72, drive: 1.30, attack: 0.004, decay: 0.26, sustain: 0.72, release: 0.22,
            env_flt: 0.92, fx_a: 0.6, fx_b: 0.14,
        },
        LegendSpec {
            name: "Prophet-5 Stranger Arp",
            tags: &["prophet-5", "stranger-things", "synthwave", "arp", "80s"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.14, p1: 0.0, p2: 0.42, p3: 0.30, glide_ms: 0.0,
            cutoff: 680.0, res: 0.28, drive: 1.26, attack: 0.003, decay: 0.22, sustain: 0.42, release: 0.24,
            env_flt: 1.05, fx_a: 0.26, fx_b: 0.48,
        },
        LegendSpec {
            name: "Minimoog Shine On Lead",
            tags: &["minimoog", "pink-floyd", "prog", "analog-lead", "glide"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.06, p1: 0.0, p2: 0.50, p3: 0.28, glide_ms: 95.0,
            cutoff: 1650.0, res: 0.24, drive: 1.38, attack: 0.018, decay: 0.45, sustain: 0.86, release: 0.48,
            env_flt: 0.58, fx_a: 0.24, fx_b: 0.44,
        },
        LegendSpec {
            name: "CS-80 Vangelis Brass Swell",
            tags: &["cs-80", "vangelis", "blade-runner", "cinema", "brass"],
            engine: LegendEngine::GranularCinema,
            p0: 0.20, p1: 0.34, p2: 0.0, p3: 0.0, glide_ms: 35.0,
            cutoff: 1150.0, res: 0.26, drive: 1.22, attack: 0.075, decay: 0.68, sustain: 0.88, release: 1.30,
            env_flt: 0.85, fx_a: 0.32, fx_b: 0.34,
        },
        LegendSpec {
            name: "Depeche Mode Analog Seq",
            tags: &["depeche-mode", "80s-synthpop", "seq", "bass", "analog"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.82, p1: -12.0, p2: 0.26, p3: 0.38, glide_ms: 0.0,
            cutoff: 540.0, res: 0.32, drive: 1.36, attack: 0.002, decay: 0.18, sustain: 0.42, release: 0.18,
            env_flt: 1.18, fx_a: 0.22, fx_b: 0.42,
        },
        LegendSpec {
            name: "DX7 Take On Me Brass",
            tags: &["a-ha", "dx7", "juno", "80s-pop", "lead"],
            engine: LegendEngine::FmClassic,
            p0: 1.0, p1: 0.88, p2: 0.14, p3: 0.0, glide_ms: 0.0,
            cutoff: 3400.0, res: 0.18, drive: 1.20, attack: 0.004, decay: 0.30, sustain: 0.72, release: 0.30,
            env_flt: 0.80, fx_a: 0.38, fx_b: 0.26,
        },
        LegendSpec {
            name: "TB-303 Acid House Squelch",
            tags: &["tb-303", "acid-house", "squelch", "techno", "bass"],
            engine: LegendEngine::BodeAcid,
            p0: 0.02, p1: -12.0, p2: 0.50, p3: 0.15, glide_ms: 55.0,
            cutoff: 340.0, res: 0.72, drive: 1.72, attack: 0.002, decay: 0.18, sustain: 0.30, release: 0.16,
            env_flt: 1.45, fx_a: 2.0, fx_b: 0.10,
        },

        // =====================================================================
        // PILLAR 4: Modern Electronic & Cinema Icons (10)
        // =====================================================================
        LegendSpec {
            name: "Deadmau5 Strobe Pluck",
            tags: &["deadmau5", "strobe", "prog-house", "pluck", "chords"],
            engine: LegendEngine::SupersawAnthem,
            p0: 0.36, p1: 0.78, p2: 0.0, p3: 0.0, glide_ms: 0.0,
            cutoff: 720.0, res: 0.22, drive: 1.12, attack: 0.003, decay: 0.24, sustain: 0.34, release: 0.34,
            env_flt: 1.18, fx_a: 0.06, fx_b: 0.32,
        },
        LegendSpec {
            name: "Hans Zimmer Cinema Braaam",
            tags: &["hans-zimmer", "inception", "braaam", "cinema", "sub-brass"],
            engine: LegendEngine::NeuroComb,
            p0: 0.28, p1: 0.36, p2: -12.0, p3: 0.0, glide_ms: 40.0,
            cutoff: 680.0, res: 0.24, drive: 1.52, attack: 0.045, decay: 0.72, sustain: 0.88, release: 0.95,
            env_flt: 0.90, fx_a: 0.38, fx_b: 1.55,
        },
        LegendSpec {
            name: "Avicii Festival Supersaw",
            tags: &["avicii", "garrix", "edm", "festival", "supersaw"],
            engine: LegendEngine::SupersawAnthem,
            p0: 0.64, p1: 0.92, p2: 0.0, p3: 0.0, glide_ms: 15.0,
            cutoff: 4600.0, res: 0.20, drive: 1.16, attack: 0.004, decay: 0.32, sustain: 0.84, release: 0.38,
            env_flt: 0.68, fx_a: 0.22, fx_b: 0.28,
        },
        LegendSpec {
            name: "Flume Granular Future Chord",
            tags: &["flume", "future-bass", "granular", "chords", "lush"],
            engine: LegendEngine::GranularCinema,
            p0: 0.26, p1: 0.36, p2: 0.0, p3: 0.0, glide_ms: 0.0,
            cutoff: 1950.0, res: 0.24, drive: 1.18, attack: 0.032, decay: 0.45, sustain: 0.80, release: 0.72,
            env_flt: 0.82, fx_a: 0.46, fx_b: 0.32,
        },
        LegendSpec {
            name: "Tame Impala Tape Juno Keys",
            tags: &["tame-impala", "psychedelic", "tape", "juno", "keys"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.48, p1: 0.0, p2: 0.36, p3: 0.20, glide_ms: 18.0,
            cutoff: 1420.0, res: 0.22, drive: 1.20, attack: 0.012, decay: 0.44, sustain: 0.74, release: 0.52,
            env_flt: 0.64, fx_a: 0.48, fx_b: 0.56,
        },
        LegendSpec {
            name: "Skrillex Talking Formant",
            tags: &["skrillex", "dubstep", "massive", "formant", "growl"],
            engine: LegendEngine::VocalFormant,
            p0: 0.48, p1: 0.34, p2: -12.0, p3: 0.25, glide_ms: 40.0,
            cutoff: 2200.0, res: 0.78, drive: 1.48, attack: 0.006, decay: 0.30, sustain: 0.80, release: 0.24,
            env_flt: 1.10, fx_a: 2.1, fx_b: 0.16,
        },
        LegendSpec {
            name: "Noisia Neuro Comb Reese",
            tags: &["noisia", "dnb", "neurofunk", "comb", "reese"],
            engine: LegendEngine::NeuroComb,
            p0: 0.42, p1: 0.38, p2: -12.0, p3: -0.25, glide_ms: 65.0,
            cutoff: 1120.0, res: 0.34, drive: 1.56, attack: 0.008, decay: 0.34, sustain: 0.84, release: 0.26,
            env_flt: 0.95, fx_a: -0.68, fx_b: 1.60,
        },
        LegendSpec {
            name: "Kavinsky Nightcall Bass",
            tags: &["kavinsky", "nightcall", "retrowave", "synthwave", "bass"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.12, p1: -12.0, p2: 0.40, p3: 0.52, glide_ms: 0.0,
            cutoff: 460.0, res: 0.26, drive: 1.42, attack: 0.003, decay: 0.24, sustain: 0.66, release: 0.20,
            env_flt: 1.08, fx_a: 0.28, fx_b: 0.54,
        },
        LegendSpec {
            name: "Porter Shimmer Bell Pad",
            tags: &["porter-robinson", "shimmer", "granular", "pad", "melodic"],
            engine: LegendEngine::GranularCinema,
            p0: 0.80, p1: 0.26, p2: 0.0, p3: 0.0, glide_ms: 0.0,
            cutoff: 3200.0, res: 0.18, drive: 1.10, attack: 0.030, decay: 0.55, sustain: 0.82, release: 1.10,
            env_flt: 0.62, fx_a: 0.42, fx_b: 0.36,
        },
        LegendSpec {
            name: "Prodigy Bode Acid Lead",
            tags: &["prodigy", "rave", "acid", "freqshifter", "lead"],
            engine: LegendEngine::BodeAcid,
            p0: 0.28, p1: 0.0, p2: 0.24, p3: 0.28, glide_ms: 60.0,
            cutoff: 1250.0, res: 0.58, drive: 1.60, attack: 0.004, decay: 0.28, sustain: 0.72, release: 0.24,
            env_flt: 1.15, fx_a: 18.0, fx_b: 0.34,
        },

        // =====================================================================
        // PILLAR 5: User-Requested Exact Track Signatures (+10 -> 50 Legends)
        // The Prodigy, Daft Punk, Shura ("Отшумели летние дожди"), Eldzhey ("One Love", "Розовое вино")
        // =====================================================================
        LegendSpec {
            name: "Prodigy Smack My Bitch Up Acid",
            tags: &["prodigy", "smack-my-bitch-up", "acid", "rave", "scream"],
            engine: LegendEngine::BodeAcid,
            p0: 0.16, p1: 0.0, p2: 0.22, p3: 0.32, glide_ms: 72.0,
            cutoff: 680.0, res: 0.76, drive: 1.85, attack: 0.002, decay: 0.22, sustain: 0.62, release: 0.18,
            env_flt: 1.48, fx_a: 11.0, fx_b: 0.26,
        },
        LegendSpec {
            name: "Prodigy Firestarter Screech",
            tags: &["prodigy", "firestarter", "industrial", "rave", "lead"],
            engine: LegendEngine::NeuroComb,
            p0: 0.54, p1: 0.38, p2: 0.0, p3: 0.35, glide_ms: 48.0,
            cutoff: 2150.0, res: 0.48, drive: 1.72, attack: 0.004, decay: 0.30, sustain: 0.80, release: 0.22,
            env_flt: 1.15, fx_a: 0.62, fx_b: 1.50,
        },
        LegendSpec {
            name: "Prodigy Breathe Sub & Hook",
            tags: &["prodigy", "breathe", "big-beat", "bass", "rave"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.56, p1: -12.0, p2: 0.26, p3: 0.62, glide_ms: 52.0,
            cutoff: 740.0, res: 0.38, drive: 1.58, attack: 0.003, decay: 0.24, sustain: 0.68, release: 0.20,
            env_flt: 1.22, fx_a: 0.28, fx_b: 0.64,
        },
        LegendSpec {
            name: "Prodigy Out Of Space Rave Stab",
            tags: &["prodigy", "out-of-space", "90s-rave", "stab", "chords"],
            engine: LegendEngine::SupersawAnthem,
            p0: 0.52, p1: 0.86, p2: 0.0, p3: 0.0, glide_ms: 0.0,
            cutoff: 2450.0, res: 0.28, drive: 1.24, attack: 0.003, decay: 0.20, sustain: 0.44, release: 0.26,
            env_flt: 1.05, fx_a: 0.14, fx_b: 0.28,
        },
        LegendSpec {
            name: "Daft Punk Harder Better Lead",
            tags: &["daft-punk", "harder-better", "french-house", "funk", "lead"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.36, p1: 0.0, p2: 0.22, p3: 0.18, glide_ms: 20.0,
            cutoff: 1180.0, res: 0.34, drive: 1.32, attack: 0.003, decay: 0.20, sustain: 0.54, release: 0.18,
            env_flt: 1.12, fx_a: 0.34, fx_b: 0.48,
        },
        LegendSpec {
            name: "Daft Punk Voyager French Bass",
            tags: &["daft-punk", "voyager", "french-house", "disco", "bass"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.10, p1: -12.0, p2: 0.44, p3: 0.56, glide_ms: 12.0,
            cutoff: 420.0, res: 0.26, drive: 1.34, attack: 0.003, decay: 0.22, sustain: 0.62, release: 0.16,
            env_flt: 1.18, fx_a: 0.18, fx_b: 0.52,
        },
        LegendSpec {
            name: "Daft Punk Veridis Quo Organ",
            tags: &["daft-punk", "veridis-quo", "french-house", "organ", "keys"],
            engine: LegendEngine::FmClassic,
            p0: 2.0, p1: 0.42, p2: 0.05, p3: 0.0, glide_ms: 0.0,
            cutoff: 1950.0, res: 0.14, drive: 1.14, attack: 0.008, decay: 0.45, sustain: 0.78, release: 0.36,
            env_flt: 0.42, fx_a: 0.36, fx_b: 0.30,
        },
        LegendSpec {
            name: "Shura Summer Rain Chorus Lead",
            tags: &["shura", "otshumeli-letnie-dozhdi", "90s-pop", "chorus", "lead"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.48, p1: 0.0, p2: 0.34, p3: 0.18, glide_ms: 24.0,
            cutoff: 1280.0, res: 0.32, drive: 1.24, attack: 0.004, decay: 0.24, sustain: 0.58, release: 0.34,
            env_flt: 1.38, fx_a: 0.52, fx_b: 0.44,
        },
        LegendSpec {
            name: "Eldzhey One Love Deep Pluck",
            tags: &["eldzhey", "one-love", "deep-house", "pluck", "nocturnal"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.22, p1: 0.0, p2: 0.28, p3: 0.36, glide_ms: 12.0,
            cutoff: 640.0, res: 0.32, drive: 1.56, attack: 0.002, decay: 0.16, sustain: 0.26, release: 0.22,
            env_flt: 1.52, fx_a: 0.42, fx_b: 0.58,
        },
        LegendSpec {
            name: "Eldzhey Rose Wine Synth Hook",
            tags: &["eldzhey", "rozovoe-vino", "feduk", "club-pop", "hook"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.34, p1: 0.0, p2: 0.30, p3: 0.12, glide_ms: 16.0,
            cutoff: 1850.0, res: 0.26, drive: 1.24, attack: 0.003, decay: 0.22, sustain: 0.50, release: 0.38,
            env_flt: 1.32, fx_a: 0.54, fx_b: 0.46,
        },
        LegendSpec {
            name: "Planet Funk Chase The Sun Lead",
            tags: &["planet-funk", "chase-the-sun", "electro-house", "2000s", "lead"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.18, p1: 0.0, p2: 0.30, p3: 0.24, glide_ms: 28.0,
            cutoff: 2350.0, res: 0.34, drive: 1.38, attack: 0.005, decay: 0.32, sustain: 0.78, release: 0.36,
            env_flt: 0.92, fx_a: 0.48, fx_b: 0.50,
        },
        LegendSpec {
            name: "Planet Funk Inside People Bass",
            tags: &["planet-funk", "inside-all-the-people", "house", "analog", "bass"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.22, p1: -12.0, p2: 0.38, p3: 0.54, glide_ms: 18.0,
            cutoff: 510.0, res: 0.30, drive: 1.44, attack: 0.003, decay: 0.22, sustain: 0.60, release: 0.18,
            env_flt: 1.16, fx_a: 0.24, fx_b: 0.56,
        },
        LegendSpec {
            name: "Rose Wine Intro Hollow Bass",
            tags: &["eldzhey", "rozovoe-vino", "feduk", "deep-house", "sylenth1", "spire", "bass"],
            engine: LegendEngine::AnalogIcon,
            p0: 0.25, p1: -12.0, p2: 0.42, p3: 0.80, glide_ms: 18.0,
            cutoff: 175.0, res: 0.20, drive: 1.65, attack: 0.002, decay: 0.26, sustain: 0.52, release: 0.09,
            env_flt: 2.05, fx_a: 0.08, fx_b: 0.72,
        },
    ];

    specs.iter().map(build_legend).collect()
}
