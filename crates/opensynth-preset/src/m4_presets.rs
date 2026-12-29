//! 20 Flagship Milestone 4 Studio Presets (2 per category across all 10 categories)
//! showcasing all 8 new `#![no_std]` Modular FX Effectors:
//! `GranularCloud`, `ShimmerPitchDelay`, `TapeSatComp`, `LoFiCrusher`,
//! `FormantFilter`, `FreqShifter`, `StereoEqTilt`, and `TremoloAutoPan`.

use crate::{
    MacroMapping, Preset, PresetCable, PresetMetadata, PresetModule, PresetParam, SCHEMA_VERSION,
};

struct M4Spec {
    name: &'static str,
    category: &'static str,
    tags: &'static [&'static str],
    osc_morph: f32,
    osc_unison: f32,
    osc_detune: f32,
    cutoff: f32,
    res: f32,
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    fx_a_kind: &'static str,
    fx_a_params: &'static [(u8, f32)],
    fx_b_kind: &'static str,
    fx_b_params: &'static [(u8, f32)],
    mono_fx_a: bool,
    m3_label: &'static str,
    m3_param: u8,
    m3_min: f32,
    m3_max: f32,
    m4_label: &'static str,
    m4_param: u8,
    m4_min: f32,
    m4_max: f32,
}

fn build_m4(s: &M4Spec) -> Preset {
    let mut tags: Vec<String> = s.tags.iter().map(|t| (*t).to_string()).collect();
    tags.push("m4".into());
    tags.push(s.category.to_lowercase());

    let mut cables = vec![
        PresetCable { from_node: 1, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
        PresetCable { from_node: 3, from_port: 5, to_node: 4, to_port: 1, amount: 0.72 },
        PresetCable { from_node: 2, from_port: 3, to_node: 4, to_port: 0, amount: 1.0 },
        PresetCable { from_node: 4, from_port: 4, to_node: 5, to_port: 0, amount: 1.0 },
        PresetCable { from_node: 3, from_port: 5, to_node: 5, to_port: 2, amount: 1.0 },
    ];

    if s.mono_fx_a {
        // VCA (5:3) -> Mono FX A (6:0 -> 6:3) -> Stereo FX B (7:0 -> 7:4,5) -> Output (8:0,1)
        cables.push(PresetCable { from_node: 5, from_port: 3, to_node: 6, to_port: 0, amount: 1.0 });
        cables.push(PresetCable { from_node: 6, from_port: 3, to_node: 7, to_port: 0, amount: 1.0 });
        cables.push(PresetCable { from_node: 7, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 });
        cables.push(PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 1, amount: 1.0 });
    } else {
        // VCA (5:3) -> Stereo FX A (6:0 -> 6:4,5) -> Stereo FX B (7:0,1 -> 7:4,5) -> Output (8:0,1)
        cables.push(PresetCable { from_node: 5, from_port: 3, to_node: 6, to_port: 0, amount: 1.0 });
        cables.push(PresetCable { from_node: 6, from_port: 4, to_node: 7, to_port: 0, amount: 1.0 });
        cables.push(PresetCable { from_node: 6, from_port: 5, to_node: 7, to_port: 1, amount: 1.0 });
        cables.push(PresetCable { from_node: 7, from_port: 4, to_node: 8, to_port: 0, amount: 1.0 });
        cables.push(PresetCable { from_node: 7, from_port: 5, to_node: 8, to_port: 1, amount: 1.0 });
    }

    Preset {
        schema_version: SCHEMA_VERSION,
        metadata: PresetMetadata {
            name: s.name.into(),
            category: s.category.into(),
            author: "OpenSynth M4 Studio".into(),
            tags,
            desired_voices: 12,
            target_hint: Some("desktop".into()),
        },
        modules: vec![
            PresetModule {
                id: 1,
                kind: "ExpressiveInput".into(),
                params: vec![PresetParam { id: 0, value: 25.0 }],
                ui_pos: [20.0, 20.0],
            },
            PresetModule {
                id: 2,
                kind: "WavetableOsc".into(),
                params: vec![
                    PresetParam { id: 0, value: s.osc_morph },
                    PresetParam { id: 1, value: s.osc_unison },
                    PresetParam { id: 2, value: s.osc_detune },
                    PresetParam { id: 3, value: 0.0 },
                    PresetParam { id: 4, value: 0.28 },
                ],
                ui_pos: [220.0, 20.0],
            },
            PresetModule {
                id: 3,
                kind: "AdsrEnv".into(),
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
                id: 4,
                kind: "MoogLadderFilter".into(),
                params: vec![
                    PresetParam { id: 0, value: s.cutoff },
                    PresetParam { id: 1, value: s.res },
                    PresetParam { id: 2, value: 1.25 },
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
                    PresetParam { id: 0, value: 1.22 },
                    PresetParam { id: 2, value: 0.0 },
                    PresetParam { id: 3, value: 0.06 },
                ],
                ui_pos: [660.0, 20.0],
            },
            PresetModule {
                id: 6,
                kind: s.fx_a_kind.into(),
                params: s.fx_a_params.iter().map(|&(id, value)| PresetParam { id, value }).collect(),
                ui_pos: [440.0, 220.0],
            },
            PresetModule {
                id: 7,
                kind: s.fx_b_kind.into(),
                params: s.fx_b_params.iter().map(|&(id, value)| PresetParam { id, value }).collect(),
                ui_pos: [660.0, 220.0],
            },
            PresetModule {
                id: 8,
                kind: "OutputSink".into(),
                params: vec![
                    PresetParam { id: 0, value: 1.25 },
                    PresetParam { id: 1, value: 0.08 },
                    PresetParam { id: 2, value: 0.60 },
                    PresetParam { id: 3, value: 0.01 },
                ],
                ui_pos: [880.0, 120.0],
            },
        ],
        cables,
        macros: vec![
            MacroMapping { macro_index: 0, label: "Cutoff".into(), target_node: 4, target_param: 0, min: 160.0, max: 9500.0 },
            MacroMapping { macro_index: 1, label: "WT Morph".into(), target_node: 2, target_param: 0, min: 0.0, max: 1.0 },
            MacroMapping { macro_index: 2, label: s.m3_label.into(), target_node: 6, target_param: s.m3_param, min: s.m3_min, max: s.m3_max },
            MacroMapping { macro_index: 3, label: s.m4_label.into(), target_node: 7, target_param: s.m4_param, min: s.m4_min, max: s.m4_max },
        ],
    }
}

/// 20 Flagship Milestone 4 presets (2 per each of the 10 categories).
pub fn m4_effector_presets() -> Vec<Preset> {
    let specs: &[M4Spec] = &[
        // 1. Bass & Sub (2)
        M4Spec {
            name: "Tape Punch Mono Sub",
            category: "Bass & Sub",
            tags: &["bass", "tape", "eq"],
            osc_morph: 0.14, osc_unison: 0.18, osc_detune: -12.0,
            cutoff: 420.0, res: 0.24, attack: 0.004, decay: 0.28, sustain: 0.78, release: 0.22,
            fx_a_kind: "TapeSatComp", fx_a_params: &[(0, 0.52), (1, 0.55), (2, 0.62), (3, 0.10), (4, 0.90)],
            fx_b_kind: "StereoEqTilt", fx_b_params: &[(0, 4.5), (1, -1.0), (2, -0.25), (3, 1.05), (4, 1.0)],
            mono_fx_a: false, m3_label: "Tape Drive", m3_param: 0, m3_min: 0.0, m3_max: 1.0,
            m4_label: "Sub Boost", m4_param: 0, m4_min: -6.0, m4_max: 10.0,
        },
        M4Spec {
            name: "Lo-Fi Vinyl Sub Bass",
            category: "Bass & Sub",
            tags: &["bass", "lofi", "tape"],
            osc_morph: 0.22, osc_unison: 0.20, osc_detune: -12.0,
            cutoff: 520.0, res: 0.28, attack: 0.006, decay: 0.30, sustain: 0.72, release: 0.24,
            fx_a_kind: "LoFiCrusher", fx_a_params: &[(0, 11.0), (1, 2.0), (2, 0.52), (3, 0.35)],
            fx_b_kind: "TapeSatComp", fx_b_params: &[(0, 0.45), (1, 0.45), (2, 0.58), (3, 0.22), (4, 0.85)],
            mono_fx_a: false, m3_label: "LoFi Mix", m3_param: 3, m3_min: 0.0, m3_max: 0.85,
            m4_label: "Tape Comp", m4_param: 1, m4_min: 0.0, m4_max: 0.95,
        },
        // 2. Growl & Neuro (2)
        M4Spec {
            name: "Vocal Formant Talk-Bass",
            category: "Growl & Neuro",
            tags: &["growl", "formant", "vocal"],
            osc_morph: 0.52, osc_unison: 0.32, osc_detune: -12.0,
            cutoff: 2400.0, res: 0.30, attack: 0.008, decay: 0.32, sustain: 0.82, release: 0.26,
            fx_a_kind: "FormantFilter", fx_a_params: &[(0, 0.8), (1, 0.74), (2, 0.95), (3, 0.85)],
            fx_b_kind: "TapeSatComp", fx_b_params: &[(0, 0.62), (1, 0.58), (2, 0.72), (3, 0.08), (4, 0.90)],
            mono_fx_a: true, m3_label: "Vowel A-U", m3_param: 0, m3_min: 0.0, m3_max: 4.0,
            m4_label: "Tape Grit", m4_param: 0, m4_min: 0.0, m4_max: 1.0,
        },
        M4Spec {
            name: "Bode Shifted Neuro Reese",
            category: "Growl & Neuro",
            tags: &["neuro", "freqshifter", "reese"],
            osc_morph: 0.44, osc_unison: 0.36, osc_detune: -12.0,
            cutoff: 1650.0, res: 0.34, attack: 0.010, decay: 0.36, sustain: 0.84, release: 0.28,
            fx_a_kind: "FreqShifter", fx_a_params: &[(0, 9.5), (1, 0.85), (2, 0.18), (3, 0.42)],
            fx_b_kind: "StereoEqTilt", fx_b_params: &[(0, 3.5), (1, 2.0), (2, 0.10), (3, 1.45), (4, 0.95)],
            mono_fx_a: false, m3_label: "Bode Hz", m3_param: 0, m3_min: -80.0, m3_max: 80.0,
            m4_label: "Stereo Wide", m4_param: 3, m4_min: 0.5, m4_max: 2.0,
        },
        // 3. Leads & Solos (2)
        M4Spec {
            name: "Granular Sky Lead",
            category: "Leads & Solos",
            tags: &["lead", "granular", "shimmer"],
            osc_morph: 0.20, osc_unison: 0.28, osc_detune: 0.0,
            cutoff: 3200.0, res: 0.24, attack: 0.012, decay: 0.35, sustain: 0.82, release: 0.48,
            fx_a_kind: "GranularCloud", fx_a_params: &[(0, 62.0), (1, 0.72), (2, 12.0), (3, 0.82), (4, 0.0), (5, 0.36)],
            fx_b_kind: "TapeSatComp", fx_b_params: &[(0, 0.34), (1, 0.35), (2, 0.75), (3, 0.12), (4, 0.82)],
            mono_fx_a: false, m3_label: "Grain Mix", m3_param: 5, m3_min: 0.0, m3_max: 0.85,
            m4_label: "Tape Warmth", m4_param: 0, m4_min: 0.0, m4_max: 0.9,
        },
        M4Spec {
            name: "Angelic Shimmer Solo",
            category: "Leads & Solos",
            tags: &["lead", "shimmer", "delay"],
            osc_morph: 0.16, osc_unison: 0.26, osc_detune: 0.0,
            cutoff: 3800.0, res: 0.22, attack: 0.010, decay: 0.32, sustain: 0.80, release: 0.52,
            fx_a_kind: "ShimmerPitchDelay", fx_a_params: &[(0, 0.22), (1, 0.52), (2, 12.0), (3, 0.58), (4, 0.38)],
            fx_b_kind: "StereoEqTilt", fx_b_params: &[(0, 1.5), (1, 2.5), (2, 0.12), (3, 1.35), (4, 0.5)],
            mono_fx_a: false, m3_label: "Shimmer", m3_param: 3, m3_min: 0.0, m3_max: 1.0,
            m4_label: "EQ Tilt", m4_param: 2, m4_min: -0.8, m4_max: 0.8,
        },
        // 4. Pads & Atmos (2)
        M4Spec {
            name: "Frozen Granular Cathedral",
            category: "Pads & Atmos",
            tags: &["pad", "granular", "ambient", "freeze"],
            osc_morph: 0.12, osc_unison: 0.32, osc_detune: 0.0,
            cutoff: 1450.0, res: 0.22, attack: 0.06, decay: 0.65, sustain: 0.88, release: 1.35,
            fx_a_kind: "GranularCloud", fx_a_params: &[(0, 95.0), (1, 0.80), (2, 12.0), (3, 0.90), (4, 0.0), (5, 0.48)],
            fx_b_kind: "ShimmerPitchDelay", fx_b_params: &[(0, 0.26), (1, 0.58), (2, 12.0), (3, 0.52), (4, 0.34)],
            mono_fx_a: false, m3_label: "Freeze", m3_param: 4, m3_min: 0.0, m3_max: 1.0,
            m4_label: "Shimmer Mix", m4_param: 4, m4_min: 0.0, m4_max: 0.75,
        },
        M4Spec {
            name: "Vocal Choir AutoPan Pad",
            category: "Pads & Atmos",
            tags: &["pad", "formant", "autopan", "choir"],
            osc_morph: 0.18, osc_unison: 0.30, osc_detune: 0.0,
            cutoff: 2200.0, res: 0.20, attack: 0.07, decay: 0.70, sustain: 0.86, release: 1.25,
            fx_a_kind: "FormantFilter", fx_a_params: &[(0, 2.6), (1, 0.62), (2, 1.05), (3, 0.68)],
            fx_b_kind: "TremoloAutoPan", fx_b_params: &[(0, 1.1), (1, 0.52), (2, 0.50), (3, 0.10)],
            mono_fx_a: true, m3_label: "Choir Vowel", m3_param: 0, m3_min: 0.0, m3_max: 4.0,
            m4_label: "Pan Rate", m4_param: 0, m4_min: 0.2, m4_max: 8.0,
        },
        // 5. Keys & Brass (2)
        M4Spec {
            name: "Warm Tape Rhodes EP",
            category: "Keys & Brass",
            tags: &["keys", "tape", "autopan", "rhodes"],
            osc_morph: 0.06, osc_unison: 0.14, osc_detune: 0.0,
            cutoff: 1850.0, res: 0.18, attack: 0.005, decay: 0.48, sustain: 0.62, release: 0.45,
            fx_a_kind: "TapeSatComp", fx_a_params: &[(0, 0.38), (1, 0.42), (2, 0.68), (3, 0.22), (4, 0.88)],
            fx_b_kind: "TremoloAutoPan", fx_b_params: &[(0, 3.4), (1, 0.48), (2, 0.50), (3, 0.08)],
            mono_fx_a: false, m3_label: "Tape Flutter", m3_param: 3, m3_min: 0.0, m3_max: 0.8,
            m4_label: "Pan Depth", m4_param: 1, m4_min: 0.0, m4_max: 0.9,
        },
        M4Spec {
            name: "Dusty Lo-Fi Cassette Keys",
            category: "Keys & Brass",
            tags: &["keys", "lofi", "cassette"],
            osc_morph: 0.24, osc_unison: 0.20, osc_detune: 0.0,
            cutoff: 1600.0, res: 0.22, attack: 0.008, decay: 0.42, sustain: 0.66, release: 0.42,
            fx_a_kind: "LoFiCrusher", fx_a_params: &[(0, 10.5), (1, 2.5), (2, 0.58), (3, 0.36)],
            fx_b_kind: "TapeSatComp", fx_b_params: &[(0, 0.48), (1, 0.36), (2, 0.54), (3, 0.38), (4, 0.85)],
            mono_fx_a: false, m3_label: "Bit Depth", m3_param: 0, m3_min: 4.0, m3_max: 16.0,
            m4_label: "Tape Flutter", m4_param: 3, m4_min: 0.0, m4_max: 0.9,
        },
        // 6. Plucks & Arps (2)
        M4Spec {
            name: "Shimmer Cloud Pluck",
            category: "Plucks & Arps",
            tags: &["pluck", "shimmer", "granular"],
            osc_morph: 0.16, osc_unison: 0.22, osc_detune: 0.0,
            cutoff: 1400.0, res: 0.24, attack: 0.003, decay: 0.22, sustain: 0.36, release: 0.35,
            fx_a_kind: "ShimmerPitchDelay", fx_a_params: &[(0, 0.18), (1, 0.54), (2, 12.0), (3, 0.62), (4, 0.40)],
            fx_b_kind: "StereoEqTilt", fx_b_params: &[(0, 1.0), (1, 2.0), (2, 0.15), (3, 1.35), (4, 0.6)],
            mono_fx_a: false, m3_label: "Shimmer", m3_param: 3, m3_min: 0.0, m3_max: 1.0,
            m4_label: "Air Tilt", m4_param: 2, m4_min: -0.8, m4_max: 0.8,
        },
        M4Spec {
            name: "AutoPan Rhythmic Pluck",
            category: "Plucks & Arps",
            tags: &["pluck", "autopan", "arp"],
            osc_morph: 0.28, osc_unison: 0.20, osc_detune: 0.0,
            cutoff: 1650.0, res: 0.28, attack: 0.003, decay: 0.24, sustain: 0.40, release: 0.30,
            fx_a_kind: "TremoloAutoPan", fx_a_params: &[(0, 4.5), (1, 0.72), (2, 0.50), (3, 0.25)],
            fx_b_kind: "TapeSatComp", fx_b_params: &[(0, 0.36), (1, 0.40), (2, 0.70), (3, 0.10), (4, 0.80)],
            mono_fx_a: false, m3_label: "Pan Rate", m3_param: 0, m3_min: 0.5, m3_max: 14.0,
            m4_label: "Tape Punch", m4_param: 1, m4_min: 0.0, m4_max: 0.9,
        },
        // 7. Bells & Glass (2)
        M4Spec {
            name: "Granular Crystal Chimes",
            category: "Bells & Glass",
            tags: &["bell", "granular", "glass"],
            osc_morph: 0.78, osc_unison: 0.20, osc_detune: 0.0,
            cutoff: 4200.0, res: 0.20, attack: 0.004, decay: 0.52, sustain: 0.45, release: 0.95,
            fx_a_kind: "GranularCloud", fx_a_params: &[(0, 52.0), (1, 0.78), (2, 12.0), (3, 0.88), (4, 0.0), (5, 0.44)],
            fx_b_kind: "StereoEqTilt", fx_b_params: &[(0, -1.0), (1, 3.0), (2, 0.22), (3, 1.40), (4, 0.4)],
            mono_fx_a: false, m3_label: "Grain Pitch", m3_param: 2, m3_min: -12.0, m3_max: 24.0,
            m4_label: "Air Sparkle", m4_param: 1, m4_min: -6.0, m4_max: 10.0,
        },
        M4Spec {
            name: "Bode Metallic Glass Bell",
            category: "Bells & Glass",
            tags: &["bell", "freqshifter", "shimmer"],
            osc_morph: 0.84, osc_unison: 0.18, osc_detune: 0.0,
            cutoff: 4800.0, res: 0.22, attack: 0.003, decay: 0.48, sustain: 0.42, release: 0.90,
            fx_a_kind: "FreqShifter", fx_a_params: &[(0, 14.0), (1, 0.90), (2, 0.15), (3, 0.34)],
            fx_b_kind: "ShimmerPitchDelay", fx_b_params: &[(0, 0.20), (1, 0.48), (2, 12.0), (3, 0.55), (4, 0.36)],
            mono_fx_a: false, m3_label: "Bode Shift", m3_param: 0, m3_min: -120.0, m3_max: 120.0,
            m4_label: "Shimmer Mix", m4_param: 4, m4_min: 0.0, m4_max: 0.8,
        },
        // 8. Chords & Stabs (2)
        M4Spec {
            name: "Tape Glued Dub Chord",
            category: "Chords & Stabs",
            tags: &["chord", "tape", "shimmer", "dub"],
            osc_morph: 0.18, osc_unison: 0.28, osc_detune: 0.0,
            cutoff: 1150.0, res: 0.28, attack: 0.005, decay: 0.26, sustain: 0.48, release: 0.38,
            fx_a_kind: "TapeSatComp", fx_a_params: &[(0, 0.55), (1, 0.58), (2, 0.62), (3, 0.16), (4, 0.90)],
            fx_b_kind: "ShimmerPitchDelay", fx_b_params: &[(0, 0.24), (1, 0.52), (2, 7.0), (3, 0.35), (4, 0.36)],
            mono_fx_a: false, m3_label: "Tape Drive", m3_param: 0, m3_min: 0.0, m3_max: 1.0,
            m4_label: "Dub Delay", m4_param: 4, m4_min: 0.0, m4_max: 0.75,
        },
        M4Spec {
            name: "Wide EQ House Stab",
            category: "Chords & Stabs",
            tags: &["chord", "stab", "eq", "autopan"],
            osc_morph: 0.26, osc_unison: 0.30, osc_detune: 0.0,
            cutoff: 1550.0, res: 0.26, attack: 0.004, decay: 0.24, sustain: 0.46, release: 0.32,
            fx_a_kind: "StereoEqTilt", fx_a_params: &[(0, 2.5), (1, 2.5), (2, 0.15), (3, 1.65), (4, 0.9)],
            fx_b_kind: "TremoloAutoPan", fx_b_params: &[(0, 3.2), (1, 0.40), (2, 0.50), (3, 0.18)],
            mono_fx_a: false, m3_label: "Stereo Width", m3_param: 3, m3_min: 0.5, m3_max: 2.0,
            m4_label: "Pan Depth", m4_param: 1, m4_min: 0.0, m4_max: 0.9,
        },
        // 9. FX & Sci-Fi (2)
        M4Spec {
            name: "Bode Alien Space Shift",
            category: "FX & Sci-Fi",
            tags: &["fx", "scifi", "freqshifter", "granular"],
            osc_morph: 0.58, osc_unison: 0.32, osc_detune: 0.0,
            cutoff: 2100.0, res: 0.42, attack: 0.020, decay: 0.55, sustain: 0.76, release: 0.85,
            fx_a_kind: "FreqShifter", fx_a_params: &[(0, 88.0), (1, 1.0), (2, 0.42), (3, 0.68)],
            fx_b_kind: "GranularCloud", fx_b_params: &[(0, 38.0), (1, 0.85), (2, -12.0), (3, 0.95), (4, 0.0), (5, 0.48)],
            mono_fx_a: false, m3_label: "Bode Hz", m3_param: 0, m3_min: -350.0, m3_max: 350.0,
            m4_label: "Grain Pitch", m4_param: 2, m4_min: -24.0, m4_max: 24.0,
        },
        M4Spec {
            name: "Crushed Glitch Telemetry",
            category: "FX & Sci-Fi",
            tags: &["fx", "lofi", "glitch", "autopan"],
            osc_morph: 0.66, osc_unison: 0.28, osc_detune: 0.0,
            cutoff: 2600.0, res: 0.44, attack: 0.012, decay: 0.45, sustain: 0.74, release: 0.65,
            fx_a_kind: "LoFiCrusher", fx_a_params: &[(0, 6.0), (1, 7.0), (2, 0.62), (3, 0.62)],
            fx_b_kind: "TremoloAutoPan", fx_b_params: &[(0, 9.5), (1, 0.78), (2, 0.50), (3, 0.65)],
            mono_fx_a: false, m3_label: "Downsample", m3_param: 1, m3_min: 1.0, m3_max: 20.0,
            m4_label: "Chopper Rate", m4_param: 0, m4_min: 1.0, m4_max: 18.0,
        },
        // 10. MPE & Expressive (2)
        M4Spec {
            name: "MPE Granular Halo Strings",
            category: "MPE & Expressive",
            tags: &["mpe", "granular", "strings", "expressive"],
            osc_morph: 0.15, osc_unison: 0.28, osc_detune: 0.0,
            cutoff: 1900.0, res: 0.22, attack: 0.045, decay: 0.55, sustain: 0.84, release: 0.95,
            fx_a_kind: "GranularCloud", fx_a_params: &[(0, 82.0), (1, 0.76), (2, 12.0), (3, 0.85), (4, 0.0), (5, 0.42)],
            fx_b_kind: "TapeSatComp", fx_b_params: &[(0, 0.30), (1, 0.32), (2, 0.72), (3, 0.14), (4, 0.80)],
            mono_fx_a: false, m3_label: "Grain Mix", m3_param: 5, m3_min: 0.0, m3_max: 0.85,
            m4_label: "Tape Warmth", m4_param: 0, m4_min: 0.0, m4_max: 0.85,
        },
        M4Spec {
            name: "MPE Formant Breath Solo",
            category: "MPE & Expressive",
            tags: &["mpe", "formant", "shimmer", "expressive"],
            osc_morph: 0.24, osc_unison: 0.22, osc_detune: 0.0,
            cutoff: 2400.0, res: 0.24, attack: 0.030, decay: 0.45, sustain: 0.82, release: 0.75,
            fx_a_kind: "FormantFilter", fx_a_params: &[(0, 1.4), (1, 0.65), (2, 1.0), (3, 0.72)],
            fx_b_kind: "ShimmerPitchDelay", fx_b_params: &[(0, 0.22), (1, 0.48), (2, 12.0), (3, 0.45), (4, 0.34)],
            mono_fx_a: true, m3_label: "Vowel Morph", m3_param: 0, m3_min: 0.0, m3_max: 4.0,
            m4_label: "Shimmer Mix", m4_param: 4, m4_min: 0.0, m4_max: 0.75,
        },
    ];

    specs.iter().map(build_m4).collect()
}
