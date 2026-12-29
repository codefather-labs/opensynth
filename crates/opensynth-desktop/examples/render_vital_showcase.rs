//! Render 3 Clean SOLO SYNTH Showcases (ZERO toy drums!) proving OpenSynth's upgraded
//! Vital/Serum-grade True-Stereo architecture:
//! 1. Huge Serum/Sylenth1 Festival Supersaw Chords (7v Stereo Supersaw + Sub -> True Stereo SVF -> Stereo VCA -> 8-Line FDN Hall)
//! 2. Chest-Punching Serum/Imanbek Slap House Bass (FM + Sub + 22ms Pitch-Drop Env -> MoogLadder + TapeSat -> Tight Room)
//! 3. Lush Diva/Juno-106 Warm Analog Brass/Pad (Dual Osc -> True Stereo MoogLadder -> Juno BbdChorus -> 8-Line FDN Hall)

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use opensynth_core::dsp::ModuleKind;
use opensynth_core::graph::Cable;
use opensynth_core::port::{NodeId, ParamId, PortId};
use opensynth_core::voice::{DesktopSynthEngine, PatchBlueprint};
use opensynth_core::EngineProfile;

const SR: f32 = 48_000.0;
const BLOCK: usize = 128;

#[derive(Clone, Copy)]
struct NoteEvent {
    start_s: f32,
    dur_s: f32,
    midi: f32,
    vel: f32,
}

fn write_wav(path: &Path, left: &[f32], right: &[f32]) -> std::io::Result<()> {
    let n = left.len().min(right.len());
    let data_bytes = (n * 4) as u32;
    let mut w = BufWriter::new(File::create(path)?);
    w.write_all(b"RIFF")?;
    w.write_all(&(36 + data_bytes).to_le_bytes())?;
    w.write_all(b"WAVEfmt ")?;
    w.write_all(&16u32.to_le_bytes())?;
    w.write_all(&1u16.to_le_bytes())?;
    w.write_all(&2u16.to_le_bytes())?;
    w.write_all(&(SR as u32).to_le_bytes())?;
    w.write_all(&((SR as u32) * 4).to_le_bytes())?;
    w.write_all(&4u16.to_le_bytes())?;
    w.write_all(&16u16.to_le_bytes())?;
    w.write_all(b"data")?;
    w.write_all(&data_bytes.to_le_bytes())?;
    for i in 0..n {
        w.write_all(&((left[i].clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes())?;
        w.write_all(&((right[i].clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes())?;
    }
    w.flush()
}

fn render_solo(
    bp: &PatchBlueprint,
    reverb: (f32, f32, f32),
    total_s: f32,
    notes: &[NoteEvent],
    gain: f32,
) -> (Vec<f32>, Vec<f32>) {
    let mut engine = DesktopSynthEngine::new_boxed(EngineProfile::desktop_unleashed(SR));
    engine.load_patch(bp).expect("load patch");
    engine.set_master_reverb(reverb.0, reverb.1, reverb.2);

    let total_samples = (total_s * SR) as usize;
    let mut out_l = vec![0.0f32; total_samples];
    let mut out_r = vec![0.0f32; total_samples];

    let mut events: Vec<(usize, bool, u32, f32, f32)> = Vec::new();
    for (idx, n) in notes.iter().enumerate() {
        let s_on = (n.start_s * SR) as usize;
        let s_off = ((n.start_s + n.dur_s) * SR) as usize;
        let nid = (idx as u32) + 1;
        events.push((s_on, true, nid, n.midi, n.vel));
        events.push((s_off, false, nid, n.midi, 0.0));
    }
    events.sort_by_key(|e| (e.0, e.1));

    let mut ev_i = 0usize;
    let mut pos = 0usize;
    let mut blk_l = [0.0f32; BLOCK];
    let mut blk_r = [0.0f32; BLOCK];

    while pos < total_samples {
        let chunk = BLOCK.min(total_samples - pos);
        while ev_i < events.len() && events[ev_i].0 <= pos {
            let (_, is_on, nid, midi, vel) = events[ev_i];
            if is_on {
                engine.note_on(nid, midi, vel);
            } else {
                engine.note_off(nid);
            }
            ev_i += 1;
        }
        engine.render_stereo(&mut blk_l[..chunk], &mut blk_r[..chunk]);
        for i in 0..chunk {
            out_l[pos + i] = blk_l[i] * gain;
            out_r[pos + i] = blk_r[i] * gain;
        }
        pos += chunk;
    }

    // Normalize cleanly to -1.0 dBFS peak (0.89) with smooth end fade
    let peak = out_l
        .iter()
        .chain(out_r.iter())
        .fold(0.0f32, |m, &x| m.max(x.abs()))
        .max(1e-5);
    let scale = (0.89 / peak).min(2.2);
    let fade = (0.35 * SR) as usize;
    for i in 0..total_samples {
        let mut sl = out_l[i] * scale;
        let mut sr = out_r[i] * scale;
        if total_samples > fade && i >= total_samples - fade {
            let t = (total_samples - i) as f32 / fade as f32;
            sl *= t;
            sr *= t;
        }
        out_l[i] = sl.clamp(-0.98, 0.98);
        out_r[i] = sr.clamp(-0.98, 0.98);
    }
    (out_l, out_r)
}

fn patch_vital_supersaw() -> PatchBlueprint {
    let mut bp = PatchBlueprint::new();
    bp.add_module(NodeId(1), ModuleKind::ExpressiveInput).unwrap();
    bp.add_module(NodeId(2), ModuleKind::SupersawOsc).unwrap();
    bp.add_module(NodeId(3), ModuleKind::AnalogOsc).unwrap(); // warm -1 oct sub/body layer
    bp.add_module(NodeId(4), ModuleKind::AdsrEnv).unwrap(); // Amp ADSR
    bp.add_module(NodeId(5), ModuleKind::AdsrEnv).unwrap(); // Snappy Filter ADSR
    bp.add_module(NodeId(6), ModuleKind::SvfFilter).unwrap(); // TRUE STEREO SVF
    bp.add_module(NodeId(7), ModuleKind::AttenuverterMix).unwrap(); // TRUE STEREO VCA
    bp.add_module(NodeId(8), ModuleKind::HarmonicExciter).unwrap(); // 2xOS Harmonics + Air
    bp.add_module(NodeId(9), ModuleKind::StereoEqTilt).unwrap();
    bp.add_module(NodeId(10), ModuleKind::OutputSink).unwrap();

    // 7-voice JP/Vital Supersaw
    bp.set_param(NodeId(2), ParamId(0), 0.60).unwrap();
    bp.set_param(NodeId(2), ParamId(1), 0.90).unwrap();
    // Sub/body oscillator (-12 st warm saw+sub) -> routed THROUGH True Stereo SVF!
    bp.set_param(NodeId(3), ParamId(0), 0.15).unwrap();
    bp.set_param(NodeId(3), ParamId(1), -12.0).unwrap();
    bp.set_param(NodeId(3), ParamId(3), 0.45).unwrap();
    bp.set_param(NodeId(3), ParamId(6), 0.42).unwrap();
    // Amp ADSR
    bp.set_param(NodeId(4), ParamId(0), 0.008).unwrap();
    bp.set_param(NodeId(4), ParamId(1), 0.35).unwrap();
    bp.set_param(NodeId(4), ParamId(2), 0.80).unwrap();
    bp.set_param(NodeId(4), ParamId(3), 0.52).unwrap();
    bp.set_param(NodeId(4), ParamId(4), 0.60).unwrap();
    // Filter ADSR (punchy bright pluck-to-sustain)
    bp.set_param(NodeId(5), ParamId(0), 0.005).unwrap();
    bp.set_param(NodeId(5), ParamId(1), 0.30).unwrap();
    bp.set_param(NodeId(5), ParamId(2), 0.44).unwrap();
    bp.set_param(NodeId(5), ParamId(3), 0.45).unwrap();
    bp.set_param(NodeId(5), ParamId(4), 0.78).unwrap();
    // True Stereo SVF LP
    bp.set_param(NodeId(6), ParamId(0), 1450.0).unwrap();
    bp.set_param(NodeId(6), ParamId(1), 0.16).unwrap();
    bp.set_param(NodeId(6), ParamId(2), 1.0).unwrap();
    bp.set_param(NodeId(6), ParamId(3), 0.0).unwrap();
    // True Stereo VCA
    bp.set_param(NodeId(7), ParamId(0), 1.05).unwrap();
    bp.set_param(NodeId(7), ParamId(2), 0.0).unwrap();
    bp.set_param(NodeId(7), ParamId(3), 0.0).unwrap();
    // HarmonicExciter (clean studio air + subtle tube gloss)
    bp.set_param(NodeId(8), ParamId(0), 0.28).unwrap();
    bp.set_param(NodeId(8), ParamId(1), 0.16).unwrap();
    bp.set_param(NodeId(8), ParamId(2), 0.45).unwrap();
    bp.set_param(NodeId(8), ParamId(3), 0.25).unwrap();
    bp.set_param(NodeId(8), ParamId(4), 0.48).unwrap();
    // Studio EQ + Air + Mono-Sub
    bp.set_param(NodeId(9), ParamId(0), 2.8).unwrap();
    bp.set_param(NodeId(9), ParamId(1), 3.2).unwrap();
    bp.set_param(NodeId(9), ParamId(2), 0.06).unwrap();
    bp.set_param(NodeId(9), ParamId(3), 1.45).unwrap();
    bp.set_param(NodeId(9), ParamId(4), 1.0).unwrap();
    // OutputSink (zero analog_hiss!)
    bp.set_param(NodeId(10), ParamId(0), 0.95).unwrap();
    bp.set_param(NodeId(10), ParamId(1), 0.05).unwrap();
    bp.set_param(NodeId(10), ParamId(3), 0.0).unwrap();

    // Cables (BOTH oscillators routed through True Stereo SVF -> VCA -> HarmonicExciter -> EQ -> Out!)
    bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(4), to_node: NodeId(4), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(4), to_node: NodeId(5), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(3), to_node: NodeId(6), to_port: PortId(0), amount: 0.85 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(4), to_node: NodeId(6), to_port: PortId(5), amount: 0.85 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(3), from_port: PortId(4), to_node: NodeId(6), to_port: PortId(0), amount: 0.34 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(3), from_port: PortId(4), to_node: NodeId(6), to_port: PortId(5), amount: 0.34 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(5), from_port: PortId(5), to_node: NodeId(6), to_port: PortId(1), amount: 1.45 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(6), from_port: PortId(4), to_node: NodeId(7), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(6), from_port: PortId(6), to_node: NodeId(7), to_port: PortId(4), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(4), from_port: PortId(5), to_node: NodeId(7), to_port: PortId(2), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(7), from_port: PortId(3), to_node: NodeId(8), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(7), from_port: PortId(5), to_node: NodeId(8), to_port: PortId(1), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(8), from_port: PortId(5), to_node: NodeId(9), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(8), from_port: PortId(6), to_node: NodeId(9), to_port: PortId(1), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(9), from_port: PortId(4), to_node: NodeId(10), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(9), from_port: PortId(5), to_node: NodeId(10), to_port: PortId(1), amount: 1.0 }).unwrap();
    bp
}

fn patch_serum_slap_bass() -> PatchBlueprint {
    let mut bp = PatchBlueprint::new();
    bp.add_module(NodeId(1), ModuleKind::ExpressiveInput).unwrap();
    bp.add_module(NodeId(2), ModuleKind::FmOsc).unwrap(); // Woody FM slap punch
    bp.add_module(NodeId(3), ModuleKind::AnalogOsc).unwrap(); // Fat sub+saw layer
    bp.add_module(NodeId(4), ModuleKind::AdsrEnv).unwrap(); // Amp ADSR
    bp.add_module(NodeId(5), ModuleKind::AdsrEnv).unwrap(); // Snappy 145ms Filter/FM ADSR
    bp.add_module(NodeId(6), ModuleKind::AdsrEnv).unwrap(); // 22ms Pitch-Drop Kick Punch ADSR!
    bp.add_module(NodeId(7), ModuleKind::MoogLadderFilter).unwrap();
    bp.add_module(NodeId(8), ModuleKind::AttenuverterMix).unwrap();
    bp.add_module(NodeId(9), ModuleKind::TapeSatComp).unwrap();
    bp.add_module(NodeId(10), ModuleKind::OutputSink).unwrap();

    bp.set_param(NodeId(1), ParamId(0), 18.0).unwrap(); // tight 18ms glide
    // FM slap layer
    bp.set_param(NodeId(2), ParamId(0), 1.0).unwrap(); // 1:1 woody punch
    bp.set_param(NodeId(2), ParamId(1), 0.75).unwrap();
    bp.set_param(NodeId(2), ParamId(2), 0.14).unwrap();
    // Sub/Saw layer
    bp.set_param(NodeId(3), ParamId(0), 0.08).unwrap();
    bp.set_param(NodeId(3), ParamId(3), 0.62).unwrap();
    bp.set_param(NodeId(3), ParamId(6), 0.42).unwrap();
    // Amp ADSR
    bp.set_param(NodeId(4), ParamId(0), 0.001).unwrap();
    bp.set_param(NodeId(4), ParamId(1), 0.22).unwrap();
    bp.set_param(NodeId(4), ParamId(2), 0.48).unwrap();
    bp.set_param(NodeId(4), ParamId(3), 0.10).unwrap();
    bp.set_param(NodeId(4), ParamId(4), 0.65).unwrap();
    // Filter/FM ADSR (145ms snappy slap!)
    bp.set_param(NodeId(5), ParamId(0), 0.001).unwrap();
    bp.set_param(NodeId(5), ParamId(1), 0.145).unwrap();
    bp.set_param(NodeId(5), ParamId(2), 0.06).unwrap();
    bp.set_param(NodeId(5), ParamId(3), 0.08).unwrap();
    bp.set_param(NodeId(5), ParamId(4), 0.85).unwrap();
    // 22ms Pitch-Drop Punch ADSR (gives the iconic chest-hitting Slap House transient!)
    bp.set_param(NodeId(6), ParamId(0), 0.001).unwrap();
    bp.set_param(NodeId(6), ParamId(1), 0.024).unwrap();
    bp.set_param(NodeId(6), ParamId(2), 0.0).unwrap();
    bp.set_param(NodeId(6), ParamId(3), 0.01).unwrap();
    bp.set_param(NodeId(6), ParamId(4), 0.90).unwrap();
    // Moog Ladder 24dB
    bp.set_param(NodeId(7), ParamId(0), 195.0).unwrap();
    bp.set_param(NodeId(7), ParamId(1), 0.28).unwrap();
    bp.set_param(NodeId(7), ParamId(2), 1.95).unwrap();
    bp.set_param(NodeId(7), ParamId(3), 0.45).unwrap();
    bp.set_param(NodeId(7), ParamId(4), 1.0).unwrap();
    bp.set_param(NodeId(7), ParamId(5), 0.48).unwrap();
    // VCA
    bp.set_param(NodeId(8), ParamId(0), 1.35).unwrap();
    bp.set_param(NodeId(8), ParamId(1), 0.55).unwrap();
    bp.set_param(NodeId(8), ParamId(2), 0.0).unwrap();
    bp.set_param(NodeId(8), ParamId(3), 0.12).unwrap();
    // Tape Saturation + Bus Compression
    bp.set_param(NodeId(9), ParamId(0), 0.62).unwrap();
    bp.set_param(NodeId(9), ParamId(1), 0.60).unwrap();
    bp.set_param(NodeId(9), ParamId(2), 0.78).unwrap();
    bp.set_param(NodeId(9), ParamId(3), 0.04).unwrap();
    bp.set_param(NodeId(9), ParamId(4), 0.90).unwrap();
    bp.set_param(NodeId(10), ParamId(0), 1.35).unwrap();

    // Cables
    bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(4), to_node: NodeId(4), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(4), to_node: NodeId(5), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(4), to_node: NodeId(6), to_port: PortId(0), amount: 1.0 }).unwrap();
    // Pitch-drop punch into BOTH oscillators (+1.5 oct -> 0 in 24ms!)
    bp.add_cable(Cable { from_node: NodeId(6), from_port: PortId(5), to_node: NodeId(2), to_port: PortId(0), amount: 1.5 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(6), from_port: PortId(5), to_node: NodeId(3), to_port: PortId(0), amount: 1.2 }).unwrap();
    // Filter/FM punch
    bp.add_cable(Cable { from_node: NodeId(5), from_port: PortId(5), to_node: NodeId(2), to_port: PortId(2), amount: 0.95 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(4), to_node: NodeId(7), to_port: PortId(0), amount: 0.70 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(3), from_port: PortId(4), to_node: NodeId(7), to_port: PortId(0), amount: 0.75 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(5), from_port: PortId(5), to_node: NodeId(7), to_port: PortId(1), amount: 1.90 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(7), from_port: PortId(4), to_node: NodeId(8), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(4), from_port: PortId(5), to_node: NodeId(8), to_port: PortId(2), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(8), from_port: PortId(3), to_node: NodeId(9), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(9), from_port: PortId(4), to_node: NodeId(10), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(9), from_port: PortId(5), to_node: NodeId(10), to_port: PortId(1), amount: 1.0 }).unwrap();
    bp
}

fn patch_juno_diva_pad() -> PatchBlueprint {
    let mut bp = PatchBlueprint::new();
    bp.add_module(NodeId(1), ModuleKind::ExpressiveInput).unwrap();
    bp.add_module(NodeId(2), ModuleKind::WavetableOsc).unwrap(); // 7v lush stereo analog saw
    bp.add_module(NodeId(3), ModuleKind::AnalogOsc).unwrap(); // PWM Square + Analog drift
    bp.add_module(NodeId(4), ModuleKind::AdsrEnv).unwrap(); // Amp ADSR
    bp.add_module(NodeId(5), ModuleKind::AdsrEnv).unwrap(); // Blooming Filter ADSR
    bp.add_module(NodeId(6), ModuleKind::MoogLadderFilter).unwrap(); // TRUE STEREO Moog Ladder
    bp.add_module(NodeId(7), ModuleKind::AttenuverterMix).unwrap(); // TRUE STEREO VCA
    bp.add_module(NodeId(8), ModuleKind::BbdChorus).unwrap(); // Juno-106 Stereo Chorus
    bp.add_module(NodeId(9), ModuleKind::OutputSink).unwrap();

    // Osc 1: 7v stereo warm saw
    bp.set_param(NodeId(2), ParamId(0), 0.16).unwrap(); // frame ~1 (PolyBLEP Saw)
    bp.set_param(NodeId(2), ParamId(1), 0.44).unwrap(); // lush unison detune
    bp.set_param(NodeId(2), ParamId(4), 0.22).unwrap(); // subtle sub
    // Osc 2: PWM Square + warm analog drift
    bp.set_param(NodeId(3), ParamId(0), 0.85).unwrap(); // mostly PWM square
    bp.set_param(NodeId(3), ParamId(1), 0.08).unwrap(); // +8 cents warmth
    bp.set_param(NodeId(3), ParamId(4), 0.35).unwrap(); // analog drift
    bp.set_param(NodeId(3), ParamId(5), 1.0).unwrap();  // slow auto-PWM!
    bp.set_param(NodeId(3), ParamId(6), 0.65).unwrap(); // 3-VCO fatness
    // Amp ADSR (warm analog swell)
    bp.set_param(NodeId(4), ParamId(0), 0.075).unwrap();
    bp.set_param(NodeId(4), ParamId(1), 0.65).unwrap();
    bp.set_param(NodeId(4), ParamId(2), 0.86).unwrap();
    bp.set_param(NodeId(4), ParamId(3), 1.15).unwrap();
    bp.set_param(NodeId(4), ParamId(4), 0.45).unwrap();
    // Filter ADSR (velvety brass bloom)
    bp.set_param(NodeId(5), ParamId(0), 0.09).unwrap();
    bp.set_param(NodeId(5), ParamId(1), 0.90).unwrap();
    bp.set_param(NodeId(5), ParamId(2), 0.42).unwrap();
    bp.set_param(NodeId(5), ParamId(3), 0.95).unwrap();
    bp.set_param(NodeId(5), ParamId(4), 0.55).unwrap();
    // True Stereo Moog Ladder (silky 18dB morph + transistor warmth)
    bp.set_param(NodeId(6), ParamId(0), 680.0).unwrap();
    bp.set_param(NodeId(6), ParamId(1), 0.22).unwrap();
    bp.set_param(NodeId(6), ParamId(2), 1.25).unwrap();
    bp.set_param(NodeId(6), ParamId(3), 0.55).unwrap();
    bp.set_param(NodeId(6), ParamId(4), 0.65).unwrap();
    bp.set_param(NodeId(6), ParamId(5), 0.48).unwrap();
    // True Stereo VCA (clean — both oscillators now filtered through MoogLadder!)
    bp.set_param(NodeId(7), ParamId(0), 0.96).unwrap();
    bp.set_param(NodeId(7), ParamId(3), 0.0).unwrap();
    // Juno-106 BBD Stereo Chorus
    bp.set_param(NodeId(8), ParamId(0), 0.46).unwrap();
    bp.set_param(NodeId(8), ParamId(1), 0.72).unwrap();
    bp.set_param(NodeId(8), ParamId(2), 0.52).unwrap();
    bp.set_param(NodeId(9), ParamId(0), 0.92).unwrap();
    bp.set_param(NodeId(9), ParamId(1), 0.06).unwrap();
    bp.set_param(NodeId(9), ParamId(3), 0.0).unwrap();

    // Cables (BOTH Osc 1 & Osc 2 routed through True Stereo MoogLadder -> VCA -> Juno Chorus -> Out!)
    bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(4), to_node: NodeId(4), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(4), to_node: NodeId(5), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(3), to_node: NodeId(6), to_port: PortId(0), amount: 0.75 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(4), to_node: NodeId(6), to_port: PortId(5), amount: 0.75 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(3), from_port: PortId(4), to_node: NodeId(6), to_port: PortId(0), amount: 0.42 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(3), from_port: PortId(4), to_node: NodeId(6), to_port: PortId(5), amount: 0.42 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(5), from_port: PortId(5), to_node: NodeId(6), to_port: PortId(1), amount: 1.28 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(6), from_port: PortId(4), to_node: NodeId(7), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(6), from_port: PortId(6), to_node: NodeId(7), to_port: PortId(4), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(4), from_port: PortId(5), to_node: NodeId(7), to_port: PortId(2), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(7), from_port: PortId(3), to_node: NodeId(8), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(7), from_port: PortId(5), to_node: NodeId(8), to_port: PortId(1), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(8), from_port: PortId(5), to_node: NodeId(9), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(8), from_port: PortId(6), to_node: NodeId(9), to_port: PortId(1), amount: 1.0 }).unwrap();
    bp
}

fn patch_harmonics_demo(exciter_mix: f32) -> PatchBlueprint {
    let mut bp = PatchBlueprint::new();
    bp.add_module(NodeId(1), ModuleKind::ExpressiveInput).unwrap();
    bp.add_module(NodeId(2), ModuleKind::AnalogOsc).unwrap();
    bp.add_module(NodeId(3), ModuleKind::AdsrEnv).unwrap();
    bp.add_module(NodeId(4), ModuleKind::AdsrEnv).unwrap();
    bp.add_module(NodeId(5), ModuleKind::MoogLadderFilter).unwrap();
    bp.add_module(NodeId(6), ModuleKind::AttenuverterMix).unwrap();
    bp.add_module(NodeId(7), ModuleKind::HarmonicExciter).unwrap();
    bp.add_module(NodeId(8), ModuleKind::BbdChorus).unwrap();
    bp.add_module(NodeId(9), ModuleKind::OutputSink).unwrap();

    bp.set_param(NodeId(2), ParamId(0), 0.30).unwrap();
    bp.set_param(NodeId(2), ParamId(3), 0.35).unwrap();
    bp.set_param(NodeId(2), ParamId(6), 0.52).unwrap();
    bp.set_param(NodeId(3), ParamId(0), 0.008).unwrap();
    bp.set_param(NodeId(3), ParamId(1), 0.42).unwrap();
    bp.set_param(NodeId(3), ParamId(2), 0.68).unwrap();
    bp.set_param(NodeId(3), ParamId(3), 0.45).unwrap();
    bp.set_param(NodeId(4), ParamId(0), 0.004).unwrap();
    bp.set_param(NodeId(4), ParamId(1), 0.28).unwrap();
    bp.set_param(NodeId(4), ParamId(2), 0.25).unwrap();
    bp.set_param(NodeId(4), ParamId(3), 0.30).unwrap();
    bp.set_param(NodeId(5), ParamId(0), 620.0).unwrap();
    bp.set_param(NodeId(5), ParamId(1), 0.22).unwrap();
    bp.set_param(NodeId(5), ParamId(2), 1.15).unwrap();
    bp.set_param(NodeId(6), ParamId(0), 1.0).unwrap();
    bp.set_param(NodeId(6), ParamId(3), 0.0).unwrap();
    // HarmonicExciter: rich Even (tube) + Odd (tape) + Air sparkle + Sub Warmth
    bp.set_param(NodeId(7), ParamId(0), 0.72).unwrap();
    bp.set_param(NodeId(7), ParamId(1), 0.54).unwrap();
    bp.set_param(NodeId(7), ParamId(2), 0.78).unwrap();
    bp.set_param(NodeId(7), ParamId(3), 0.55).unwrap();
    bp.set_param(NodeId(7), ParamId(4), exciter_mix).unwrap();
    bp.set_param(NodeId(8), ParamId(0), 0.48).unwrap();
    bp.set_param(NodeId(8), ParamId(1), 0.62).unwrap();
    bp.set_param(NodeId(8), ParamId(2), 0.36).unwrap();
    bp.set_param(NodeId(9), ParamId(0), 0.95).unwrap();
    bp.set_param(NodeId(9), ParamId(1), 0.0).unwrap();
    bp.set_param(NodeId(9), ParamId(3), 0.0).unwrap();

    bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(4), to_node: NodeId(3), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(4), to_node: NodeId(4), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(4), to_node: NodeId(5), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(4), from_port: PortId(5), to_node: NodeId(5), to_port: PortId(1), amount: 1.15 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(5), from_port: PortId(4), to_node: NodeId(6), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(3), from_port: PortId(5), to_node: NodeId(6), to_port: PortId(2), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(6), from_port: PortId(3), to_node: NodeId(7), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(7), from_port: PortId(5), to_node: NodeId(8), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(7), from_port: PortId(6), to_node: NodeId(8), to_port: PortId(1), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(8), from_port: PortId(5), to_node: NodeId(9), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(8), from_port: PortId(6), to_node: NodeId(9), to_port: PortId(1), amount: 1.0 }).unwrap();
    bp
}

fn main() {
    let out_dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("vital_arch_test"));
    std::fs::create_dir_all(&out_dir).expect("create out_dir");

    // 1. Huge Vital/Serum Festival Supersaw Chords (Fm9 -> Dbmaj7 -> Abmaj7 -> Ebadd9, 126 BPM)
    {
        let bp = patch_vital_supersaw();
        let beat = 60.0 / 126.0;
        let chords: &[(f32, f32, &[f32])] = &[
            (0.0, 1.4, &[41.0, 53.0, 56.0, 60.0, 63.0, 67.0]),
            (1.5, 1.4, &[41.0, 53.0, 56.0, 60.0, 63.0, 67.0]),
            (3.0, 0.9, &[41.0, 53.0, 56.0, 60.0, 63.0, 67.0]),
            (4.0, 1.4, &[37.0, 49.0, 53.0, 56.0, 60.0, 65.0]),
            (5.5, 1.4, &[37.0, 49.0, 53.0, 56.0, 60.0, 65.0]),
            (7.0, 0.9, &[37.0, 49.0, 53.0, 56.0, 60.0, 65.0]),
            (8.0, 1.4, &[44.0, 56.0, 60.0, 63.0, 67.0, 68.0]),
            (9.5, 1.4, &[44.0, 56.0, 60.0, 63.0, 67.0, 68.0]),
            (11.0, 0.9, &[44.0, 56.0, 60.0, 63.0, 67.0, 68.0]),
            (12.0, 2.5, &[39.0, 51.0, 55.0, 58.0, 62.0, 65.0]),
        ];
        let mut notes = Vec::new();
        for &(st, dur, ns) in chords {
            for &m in ns {
                notes.push(NoteEvent { start_s: st * beat, dur_s: dur * beat, midi: m, vel: 0.88 });
            }
        }
        let (l, r) = render_solo(&bp, (0.38, 0.88, 0.28), 16.0 * beat + 2.2, &notes, 0.85);
        write_wav(&out_dir.join("01_vital_supersaw_chords.wav"), &l, &r).unwrap();
        println!("OK 01_vital_supersaw_chords");
    }

    // 2. Chest-Punching Serum/Imanbek Slap House Solo Bass (124 BPM, F# minor)
    {
        let bp = patch_serum_slap_bass();
        let st = 60.0 / 124.0 / 4.0; // 16th grid
        let seq: &[(usize, usize, f32)] = &[
            (0, 3, 42.0), (3, 3, 42.0), (6, 2, 42.0), (8, 3, 42.0), (11, 3, 45.0), (14, 2, 42.0),
            (16, 3, 38.0), (19, 3, 38.0), (22, 2, 38.0), (24, 3, 38.0), (27, 3, 40.0), (30, 2, 38.0),
            (32, 3, 35.0), (35, 3, 35.0), (38, 2, 35.0), (40, 3, 35.0), (43, 3, 38.0), (46, 2, 35.0),
            (48, 3, 37.0), (51, 3, 37.0), (54, 2, 40.0), (56, 3, 42.0), (59, 3, 40.0), (62, 2, 37.0),
        ];
        let notes: Vec<NoteEvent> = seq
            .iter()
            .map(|&(s, d, m)| NoteEvent { start_s: s as f32 * st, dur_s: (d as f32 * 0.82) * st, midi: m, vel: 0.96 })
            .collect();
        let (l, r) = render_solo(&bp, (0.14, 0.52, 0.55), 64.0 * st + 1.0, &notes, 0.92);
        write_wav(&out_dir.join("02_serum_slap_house_bass.wav"), &l, &r).unwrap();
        println!("OK 02_serum_slap_house_bass");
    }

    // 3. Lush Diva/Juno-106 Warm Analog Pad/Brass (C minor cinematic swell)
    {
        let bp = patch_juno_diva_pad();
        let chords: &[(f32, f32, &[f32])] = &[
            (0.0, 2.3, &[48.0, 55.0, 60.0, 62.0, 63.0, 67.0]),
            (2.4, 2.3, &[44.0, 51.0, 56.0, 60.0, 63.0, 67.0]),
            (4.8, 2.3, &[41.0, 48.0, 53.0, 56.0, 60.0, 63.0]),
            (7.2, 2.6, &[43.0, 50.0, 55.0, 59.0, 62.0, 67.0]),
        ];
        let mut notes = Vec::new();
        for &(st, dur, ns) in chords {
            for &m in ns {
                notes.push(NoteEvent { start_s: st, dur_s: dur, midi: m, vel: 0.84 });
            }
        }
        let (l, r) = render_solo(&bp, (0.42, 0.88, 0.34), 12.2, &notes, 0.88);
        write_wav(&out_dir.join("03_juno_diva_analog_pad_lead.wav"), &l, &r).unwrap();
        println!("OK 03_juno_diva_analog_pad_lead");
    }

    // 4. HarmonicExciter A/B Demo: First 5s DRY -> Next 5s WITH HarmonicExciter (Even/Odd/Air/Sub)
    {
        let phrase: &[(f32, f32, &[f32])] = &[
            (0.0, 1.1, &[48.0, 55.0, 60.0, 63.0, 67.0]),
            (1.2, 1.1, &[44.0, 51.0, 56.0, 60.0, 63.0]),
            (2.4, 1.1, &[41.0, 48.0, 53.0, 56.0, 60.0]),
            (3.6, 1.2, &[43.0, 50.0, 55.0, 59.0, 62.0]),
        ];
        let mut notes = Vec::new();
        for &(st, dur, ns) in phrase {
            for &m in ns {
                notes.push(NoteEvent { start_s: st, dur_s: dur, midi: m, vel: 0.86 });
            }
        }
        let (dry_l, dry_r) = render_solo(&patch_harmonics_demo(0.0), (0.30, 0.82, 0.35), 5.4, &notes, 0.88);
        let (wet_l, wet_r) = render_solo(&patch_harmonics_demo(0.82), (0.30, 0.82, 0.35), 5.8, &notes, 0.88);
        let mut all_l = dry_l;
        let mut all_r = dry_r;
        all_l.extend_from_slice(&wet_l);
        all_r.extend_from_slice(&wet_r);
        write_wav(&out_dir.join("04_harmonic_exciter_ab_demo.wav"), &all_l, &all_r).unwrap();
        println!("OK 04_harmonic_exciter_ab_demo");
    }

    // 5. Iconic "Розовое вино" (Элджей & Feduk) EXACT Intro Pluck-Bass (0:10-0:25 of real recording):
    //    Measured directly from ref_audio/02_rose_wine_10_26s.wav FFT trace:
    //    - Pure round fundamental (1x: F#2/G#2/A#2/C#3 = 92-138 Hz)
    //    - Prominent 3rd harmonic (+19.02 st = 3x: 277-416 Hz) with separate snappy 95ms pluck VCA
    //    - Subtle 42ms downward pitch-scoop (~0.7 st, matching measured 287->275 Hz attack)
    //    - Exact 124 BPM 2-bar riff: F#2 x3 (0,3,6) -> G#2 x3 (9,12,15) -> A#2 x3 (18,21,24) -> C#3 (28)
    //    Built 100% through our upgraded AI Router (`CommandProcessor` + `GraphCommand::Batch` + `SetParamByName`)!
    {
        use opensynth_api::{CommandProcessor, GraphCommand};
        let mut api = CommandProcessor::new(EngineProfile::desktop_unleashed(SR));
        let batch_json = r#"{
          "cmd": "Batch",
          "commands": [
            {"cmd":"ClearGraph"},
            {"cmd":"SetMetadata","name":"Rose Wine Intro Hollow Bass","category":"Legends & Hits","author":"OpenSynth AI Router"},
            {"cmd":"AddModule","id":1,"kind":"ExpressiveInput"},
            {"cmd":"AddModule","id":2,"kind":"FmOsc"},
            {"cmd":"AddModule","id":3,"kind":"AnalogOsc"},
            {"cmd":"AddModule","id":4,"kind":"AdsrEnv"},
            {"cmd":"AddModule","id":5,"kind":"AdsrEnv"},
            {"cmd":"AddModule","id":6,"kind":"AdsrEnv"},
            {"cmd":"AddModule","id":7,"kind":"MoogLadderFilter"},
            {"cmd":"AddModule","id":8,"kind":"AttenuverterMix"},
            {"cmd":"AddModule","id":9,"kind":"AttenuverterMix"},
            {"cmd":"AddModule","id":10,"kind":"HarmonicExciter"},
            {"cmd":"AddModule","id":11,"kind":"OutputSink"},
            {"cmd":"SetParamByName","node_id":1,"param_name":"glide_ms","value":8.0},
            {"cmd":"SetParamByName","node_id":2,"param_name":"ratio","value":3.0},
            {"cmd":"SetParamByName","node_id":2,"param_name":"index","value":0.16},
            {"cmd":"SetParamByName","node_id":2,"param_name":"feedback","value":0.06},
            {"cmd":"SetParamByName","node_id":3,"param_name":"waveform","value":2.0},
            {"cmd":"SetParamByName","node_id":3,"param_name":"detune","value":19.02},
            {"cmd":"SetParamByName","node_id":3,"param_name":"sub_mix","value":0.0},
            {"cmd":"SetParamByName","node_id":3,"param_name":"fatness","value":0.06},
            {"cmd":"SetParamByName","node_id":3,"param_name":"drift","value":0.04},
            {"cmd":"SetParamByName","node_id":4,"param_name":"attack_s","value":0.002},
            {"cmd":"SetParamByName","node_id":4,"param_name":"decay_s","value":0.26},
            {"cmd":"SetParamByName","node_id":4,"param_name":"sustain","value":0.16},
            {"cmd":"SetParamByName","node_id":4,"param_name":"release_s","value":0.09},
            {"cmd":"SetParamByName","node_id":4,"param_name":"curve","value":0.72},
            {"cmd":"SetParamByName","node_id":5,"param_name":"attack_s","value":0.001},
            {"cmd":"SetParamByName","node_id":5,"param_name":"decay_s","value":0.095},
            {"cmd":"SetParamByName","node_id":5,"param_name":"sustain","value":0.0},
            {"cmd":"SetParamByName","node_id":5,"param_name":"release_s","value":0.025},
            {"cmd":"SetParamByName","node_id":5,"param_name":"curve","value":0.88},
            {"cmd":"SetParamByName","node_id":6,"param_name":"attack_s","value":0.0005},
            {"cmd":"SetParamByName","node_id":6,"param_name":"decay_s","value":0.042},
            {"cmd":"SetParamByName","node_id":6,"param_name":"sustain","value":0.0},
            {"cmd":"SetParamByName","node_id":6,"param_name":"release_s","value":0.01},
            {"cmd":"SetParamByName","node_id":6,"param_name":"curve","value":0.90},
            {"cmd":"SetParamByName","node_id":7,"param_name":"cutoff_hz","value":960.0},
            {"cmd":"SetParamByName","node_id":7,"param_name":"resonance","value":0.18},
            {"cmd":"SetParamByName","node_id":7,"param_name":"drive","value":1.28},
            {"cmd":"SetParamByName","node_id":7,"param_name":"keytrack","value":0.65},
            {"cmd":"SetParamByName","node_id":7,"param_name":"warmth","value":0.32},
            {"cmd":"SetParamByName","node_id":8,"param_name":"gain_a","value":1.15},
            {"cmd":"SetParamByName","node_id":8,"param_name":"vca_sat","value":0.06},
            {"cmd":"SetParamByName","node_id":9,"param_name":"gain_a","value":1.95},
            {"cmd":"SetParamByName","node_id":9,"param_name":"vca_sat","value":0.04},
            {"cmd":"SetParamByName","node_id":10,"param_name":"even","value":0.22},
            {"cmd":"SetParamByName","node_id":10,"param_name":"odd","value":0.12},
            {"cmd":"SetParamByName","node_id":10,"param_name":"air","value":0.04},
            {"cmd":"SetParamByName","node_id":10,"param_name":"sub_warmth","value":0.55},
            {"cmd":"SetParamByName","node_id":10,"param_name":"mix","value":0.35},
            {"cmd":"SetParamByName","node_id":11,"param_name":"gain","value":1.08},
            {"cmd":"SetParamByName","node_id":11,"param_name":"tape_warmth","value":0.08},
            {"cmd":"SetParamByName","node_id":11,"param_name":"analog_hiss","value":0.0},
            {"cmd":"ConnectCable","from_node":1,"from_port":4,"to_node":4,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":1,"from_port":4,"to_node":5,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":1,"from_port":4,"to_node":6,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":6,"from_port":5,"to_node":2,"to_port":0,"amount":0.06},
            {"cmd":"ConnectCable","from_node":6,"from_port":5,"to_node":3,"to_port":0,"amount":0.06},
            {"cmd":"ConnectCable","from_node":3,"from_port":4,"to_node":9,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":5,"from_port":5,"to_node":9,"to_port":2,"amount":1.0},
            {"cmd":"ConnectCable","from_node":2,"from_port":4,"to_node":7,"to_port":0,"amount":0.85},
            {"cmd":"ConnectCable","from_node":9,"from_port":3,"to_node":7,"to_port":0,"amount":1.10},
            {"cmd":"ConnectCable","from_node":5,"from_port":5,"to_node":7,"to_port":1,"amount":0.85},
            {"cmd":"ConnectCable","from_node":7,"from_port":4,"to_node":8,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":4,"from_port":5,"to_node":8,"to_port":2,"amount":1.0},
            {"cmd":"ConnectCable","from_node":8,"from_port":3,"to_node":10,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":8,"from_port":3,"to_node":10,"to_port":1,"amount":1.0},
            {"cmd":"ConnectCable","from_node":10,"from_port":5,"to_node":11,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":10,"from_port":6,"to_node":11,"to_port":1,"amount":1.0},
            {"cmd":"SetMasterReverb","mix":0.24,"decay":0.68,"damping":0.52}
          ]
        }"#;
        let cmd: GraphCommand = serde_json::from_str(batch_json).expect("valid AI router batch");
        let resp = api.execute(cmd);
        let resp_str = serde_json::to_string(&resp).unwrap();
        assert!(!resp_str.contains("\"status\":\"Error\""), "AI Router batch failed: {resp_str}");

        let bp = api.preset().to_blueprint().expect("AI preset blueprint");
        let rev = api.master_reverb();
        let st = 60.0 / 124.0 / 4.0; // Exact 124 BPM 16th-note grid (32 steps = 3.871s loop)
        // Exact intro riff measured from ref_audio/02_rose_wine_10_26s.wav (F#2 x3, G#2 x3, A#2 x3, C#3 x1)
        let loop_2bars: &[(usize, f32, f32)] = &[
            (0, 2.5, 42.0),  // F#2
            (3, 2.5, 42.0),  // F#2
            (6, 2.5, 42.0),  // F#2
            (9, 2.5, 44.0),  // G#2
            (12, 2.5, 44.0), // G#2
            (15, 2.5, 44.0), // G#2
            (18, 2.5, 46.0), // A#2
            (21, 2.5, 46.0), // A#2
            (24, 3.0, 46.0), // A#2
            (28, 3.5, 49.0), // C#3
        ];
        let mut notes = Vec::new();
        for rep in 0..4usize {
            let base = rep * 32;
            for &(s, d, m) in loop_2bars {
                notes.push(NoteEvent {
                    start_s: (base + s) as f32 * st,
                    dur_s: d * st,
                    midi: m,
                    vel: 0.94,
                });
            }
        }
        let (l, r) = render_solo(&bp, rev, 128.0 * st + 1.2, &notes, 0.95);
        write_wav(&out_dir.join("05_rose_wine_intro_bass_ai_router.wav"), &l, &r).unwrap();
        println!("OK 05_rose_wine_intro_bass_ai_router");
    }

    // 6. Iconic "Винтаж — Ева" (2009 Russian Euro-Pop) Virus TI / JP-8000 Supersaw Chorus Lead & Anthem Chords —
    //    Exact 125 BPM, C# minor (C#4 -> D#4 -> E4 -> G#4 hook + C#m - A - E - B soaring chords),
    //    built 100% through our upgraded AI Router (`CommandProcessor` + `GraphCommand::Batch` + `SetParamByName`)!
    {
        use opensynth_api::{CommandProcessor, GraphCommand};
        let mut api = CommandProcessor::new(EngineProfile::desktop_unleashed(SR));
        let batch_json = r#"{
          "cmd": "Batch",
          "commands": [
            {"cmd":"ClearGraph"},
            {"cmd":"SetMetadata","name":"Vintage Eva Euro-Pop Supersaw","category":"Legends & Hits","author":"OpenSynth AI Router"},
            {"cmd":"AddModule","id":1,"kind":"ExpressiveInput"},
            {"cmd":"AddModule","id":2,"kind":"SupersawOsc"},
            {"cmd":"AddModule","id":3,"kind":"AnalogOsc"},
            {"cmd":"AddModule","id":4,"kind":"AdsrEnv"},
            {"cmd":"AddModule","id":5,"kind":"AdsrEnv"},
            {"cmd":"AddModule","id":6,"kind":"SvfFilter"},
            {"cmd":"AddModule","id":7,"kind":"AttenuverterMix"},
            {"cmd":"AddModule","id":8,"kind":"HarmonicExciter"},
            {"cmd":"AddModule","id":9,"kind":"BbdChorus"},
            {"cmd":"AddModule","id":10,"kind":"StereoDelay"},
            {"cmd":"AddModule","id":11,"kind":"OutputSink"},
            {"cmd":"SetParamByName","node_id":1,"param_name":"glide_ms","value":22.0},
            {"cmd":"SetParamByName","node_id":2,"param_name":"detune","value":0.56},
            {"cmd":"SetParamByName","node_id":2,"param_name":"mix","value":0.88},
            {"cmd":"SetParamByName","node_id":3,"param_name":"waveform","value":0.12},
            {"cmd":"SetParamByName","node_id":3,"param_name":"detune","value":0.0},
            {"cmd":"SetParamByName","node_id":3,"param_name":"sub_mix","value":0.28},
            {"cmd":"SetParamByName","node_id":3,"param_name":"fatness","value":0.32},
            {"cmd":"SetParamByName","node_id":4,"param_name":"attack_s","value":0.006},
            {"cmd":"SetParamByName","node_id":4,"param_name":"decay_s","value":0.38},
            {"cmd":"SetParamByName","node_id":4,"param_name":"sustain","value":0.74},
            {"cmd":"SetParamByName","node_id":4,"param_name":"release_s","value":0.42},
            {"cmd":"SetParamByName","node_id":4,"param_name":"curve","value":0.62},
            {"cmd":"SetParamByName","node_id":5,"param_name":"attack_s","value":0.004},
            {"cmd":"SetParamByName","node_id":5,"param_name":"decay_s","value":0.26},
            {"cmd":"SetParamByName","node_id":5,"param_name":"sustain","value":0.42},
            {"cmd":"SetParamByName","node_id":5,"param_name":"release_s","value":0.35},
            {"cmd":"SetParamByName","node_id":5,"param_name":"curve","value":0.76},
            {"cmd":"SetParamByName","node_id":6,"param_name":"cutoff_hz","value":1850.0},
            {"cmd":"SetParamByName","node_id":6,"param_name":"resonance","value":0.20},
            {"cmd":"SetParamByName","node_id":6,"param_name":"drive","value":1.15},
            {"cmd":"SetParamByName","node_id":7,"param_name":"gain_a","value":1.05},
            {"cmd":"SetParamByName","node_id":7,"param_name":"vca_sat","value":0.04},
            {"cmd":"SetParamByName","node_id":8,"param_name":"even","value":0.28},
            {"cmd":"SetParamByName","node_id":8,"param_name":"odd","value":0.14},
            {"cmd":"SetParamByName","node_id":8,"param_name":"air","value":0.42},
            {"cmd":"SetParamByName","node_id":8,"param_name":"sub_warmth","value":0.20},
            {"cmd":"SetParamByName","node_id":8,"param_name":"mix","value":0.46},
            {"cmd":"SetParamByName","node_id":9,"param_name":"rate_hz","value":0.55},
            {"cmd":"SetParamByName","node_id":9,"param_name":"depth","value":0.32},
            {"cmd":"SetParamByName","node_id":9,"param_name":"mix","value":0.26},
            {"cmd":"SetParamByName","node_id":10,"param_name":"time_s","value":0.24},
            {"cmd":"SetParamByName","node_id":10,"param_name":"feedback","value":0.28},
            {"cmd":"SetParamByName","node_id":10,"param_name":"mix","value":0.22},
            {"cmd":"SetParamByName","node_id":11,"param_name":"gain","value":0.95},
            {"cmd":"SetParamByName","node_id":11,"param_name":"tape_warmth","value":0.06},
            {"cmd":"SetParamByName","node_id":11,"param_name":"analog_hiss","value":0.0},
            {"cmd":"ConnectCable","from_node":1,"from_port":4,"to_node":4,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":1,"from_port":4,"to_node":5,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":2,"from_port":3,"to_node":6,"to_port":0,"amount":0.82},
            {"cmd":"ConnectCable","from_node":2,"from_port":4,"to_node":6,"to_port":5,"amount":0.82},
            {"cmd":"ConnectCable","from_node":3,"from_port":4,"to_node":6,"to_port":0,"amount":0.36},
            {"cmd":"ConnectCable","from_node":3,"from_port":4,"to_node":6,"to_port":5,"amount":0.36},
            {"cmd":"ConnectCable","from_node":5,"from_port":5,"to_node":6,"to_port":1,"amount":1.35},
            {"cmd":"ConnectCable","from_node":6,"from_port":4,"to_node":7,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":6,"from_port":6,"to_node":7,"to_port":4,"amount":1.0},
            {"cmd":"ConnectCable","from_node":4,"from_port":5,"to_node":7,"to_port":2,"amount":1.0},
            {"cmd":"ConnectCable","from_node":7,"from_port":3,"to_node":8,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":7,"from_port":5,"to_node":8,"to_port":1,"amount":1.0},
            {"cmd":"ConnectCable","from_node":8,"from_port":5,"to_node":9,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":8,"from_port":6,"to_node":9,"to_port":1,"amount":1.0},
            {"cmd":"ConnectCable","from_node":9,"from_port":5,"to_node":10,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":9,"from_port":6,"to_node":10,"to_port":1,"amount":1.0},
            {"cmd":"ConnectCable","from_node":10,"from_port":4,"to_node":11,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":10,"from_port":5,"to_node":11,"to_port":1,"amount":1.0},
            {"cmd":"SetMasterReverb","mix":0.34,"decay":0.82,"damping":0.38}
          ]
        }"#;
        let cmd: GraphCommand = serde_json::from_str(batch_json).expect("valid Eva supersaw batch");
        let resp = api.execute(cmd);
        let resp_str = serde_json::to_string(&resp).unwrap();
        assert!(!resp_str.contains("\"status\":\"Error\""), "Eva Supersaw batch failed: {resp_str}");

        let bp = api.preset().to_blueprint().expect("Eva supersaw blueprint");
        let rev = api.master_reverb();
        let b = 60.0 / 125.0; // 125 BPM beat = 0.48s
        // Exact Vintage "Eva" chorus (C#m - A - E - B) + iconic rising hook (C#4 -> D#4 -> E4 -> G#4)
        let mut notes = Vec::new();
        for rep in 0..2usize {
            let t0 = rep as f32 * 16.0 * b;
            // Warm wide Euro-Pop chord pads underneath
            let chords: &[(f32, f32, &[f32])] = &[
                (0.0, 3.8, &[49.0, 56.0, 61.0, 64.0]),  // C#m
                (4.0, 3.8, &[45.0, 52.0, 57.0, 61.0]),  // A
                (8.0, 3.8, &[52.0, 56.0, 59.0, 64.0]),  // E
                (12.0, 3.8, &[47.0, 54.0, 59.0, 63.0]), // B
            ];
            for &(st, dur, ns) in chords {
                for &m in ns {
                    notes.push(NoteEvent { start_s: t0 + st * b, dur_s: dur * b, midi: m, vel: 0.68 });
                }
            }
            // Iconic "Lonely, lonely... Ты Венера, я Земля, Ева я любила тебя" soaring top melody
            let lead: &[(f32, f32, f32)] = &[
                // Bar 1 (C#m): C#5 -> D#5 -> E5 -> G#5
                (0.0, 0.9, 73.0), (1.0, 0.9, 75.0), (2.0, 0.9, 76.0), (3.0, 0.85, 80.0),
                // Bar 2 (A): G#5 -> F#5 -> E5 -> D#5 -> E5
                (4.0, 0.9, 80.0), (5.0, 0.9, 78.0), (6.0, 0.9, 76.0), (7.0, 0.45, 75.0), (7.5, 0.45, 76.0),
                // Bar 3 (E): G#5 -> G#5 -> F#5 -> E5
                (8.0, 1.4, 80.0), (9.5, 0.9, 80.0), (10.5, 0.9, 78.0), (11.5, 0.45, 76.0),
                // Bar 4 (B): F#5 -> D#5 -> C#5 -> B4
                (12.0, 1.4, 78.0), (13.5, 0.9, 75.0), (14.5, 0.9, 73.0), (15.5, 0.45, 71.0),
            ];
            for &(st, dur, m) in lead {
                notes.push(NoteEvent { start_s: t0 + st * b, dur_s: dur * b, midi: m, vel: 0.94 });
            }
        }
        let (l, r) = render_solo(&bp, rev, 32.0 * b + 1.8, &notes, 0.88);
        write_wav(&out_dir.join("06_vintazh_eva_supersaw_lead_ai_router.wav"), &l, &r).unwrap();
        println!("OK 06_vintazh_eva_supersaw_lead_ai_router");
    }

    // 7. Iconic "Винтаж — Ева" Driving 2009 Euro-Pop Pumping Offbeat Octave Saw Bass (125 BPM, C#m) —
    //    built 100% through our upgraded AI Router (`CommandProcessor` + `GraphCommand::Batch` + `SetParamByName`)!
    {
        use opensynth_api::{CommandProcessor, GraphCommand};
        let mut api = CommandProcessor::new(EngineProfile::desktop_unleashed(SR));
        let batch_json = r#"{
          "cmd": "Batch",
          "commands": [
            {"cmd":"ClearGraph"},
            {"cmd":"SetMetadata","name":"Vintage Eva Euro-Pop Bass","category":"Legends & Hits","author":"OpenSynth AI Router"},
            {"cmd":"AddModule","id":1,"kind":"ExpressiveInput"},
            {"cmd":"AddModule","id":2,"kind":"AnalogOsc"},
            {"cmd":"AddModule","id":3,"kind":"SupersawOsc"},
            {"cmd":"AddModule","id":4,"kind":"AdsrEnv"},
            {"cmd":"AddModule","id":5,"kind":"AdsrEnv"},
            {"cmd":"AddModule","id":6,"kind":"MoogLadderFilter"},
            {"cmd":"AddModule","id":7,"kind":"AttenuverterMix"},
            {"cmd":"AddModule","id":8,"kind":"TapeSatComp"},
            {"cmd":"AddModule","id":9,"kind":"HarmonicExciter"},
            {"cmd":"AddModule","id":10,"kind":"OutputSink"},
            {"cmd":"SetParamByName","node_id":1,"param_name":"glide_ms","value":10.0},
            {"cmd":"SetParamByName","node_id":2,"param_name":"waveform","value":0.35},
            {"cmd":"SetParamByName","node_id":2,"param_name":"sub_mix","value":0.68},
            {"cmd":"SetParamByName","node_id":2,"param_name":"fatness","value":0.34},
            {"cmd":"SetParamByName","node_id":3,"param_name":"detune","value":0.22},
            {"cmd":"SetParamByName","node_id":3,"param_name":"mix","value":0.48},
            {"cmd":"SetParamByName","node_id":4,"param_name":"attack_s","value":0.002},
            {"cmd":"SetParamByName","node_id":4,"param_name":"decay_s","value":0.18},
            {"cmd":"SetParamByName","node_id":4,"param_name":"sustain","value":0.46},
            {"cmd":"SetParamByName","node_id":4,"param_name":"release_s","value":0.06},
            {"cmd":"SetParamByName","node_id":4,"param_name":"curve","value":0.74},
            {"cmd":"SetParamByName","node_id":5,"param_name":"attack_s","value":0.001},
            {"cmd":"SetParamByName","node_id":5,"param_name":"decay_s","value":0.14},
            {"cmd":"SetParamByName","node_id":5,"param_name":"sustain","value":0.10},
            {"cmd":"SetParamByName","node_id":5,"param_name":"release_s","value":0.05},
            {"cmd":"SetParamByName","node_id":5,"param_name":"curve","value":0.85},
            {"cmd":"SetParamByName","node_id":6,"param_name":"cutoff_hz","value":260.0},
            {"cmd":"SetParamByName","node_id":6,"param_name":"resonance","value":0.24},
            {"cmd":"SetParamByName","node_id":6,"param_name":"drive","value":1.62},
            {"cmd":"SetParamByName","node_id":6,"param_name":"keytrack","value":0.52},
            {"cmd":"SetParamByName","node_id":6,"param_name":"warmth","value":0.44},
            {"cmd":"SetParamByName","node_id":7,"param_name":"gain_a","value":1.15},
            {"cmd":"SetParamByName","node_id":7,"param_name":"vca_sat","value":0.10},
            {"cmd":"SetParamByName","node_id":8,"param_name":"drive","value":0.44},
            {"cmd":"SetParamByName","node_id":8,"param_name":"comp","value":0.55},
            {"cmd":"SetParamByName","node_id":8,"param_name":"tone","value":0.62},
            {"cmd":"SetParamByName","node_id":8,"param_name":"mix","value":0.72},
            {"cmd":"SetParamByName","node_id":9,"param_name":"even","value":0.30},
            {"cmd":"SetParamByName","node_id":9,"param_name":"odd","value":0.18},
            {"cmd":"SetParamByName","node_id":9,"param_name":"air","value":0.06},
            {"cmd":"SetParamByName","node_id":9,"param_name":"sub_warmth","value":0.68},
            {"cmd":"SetParamByName","node_id":9,"param_name":"mix","value":0.42},
            {"cmd":"SetParamByName","node_id":10,"param_name":"gain","value":1.04},
            {"cmd":"SetParamByName","node_id":10,"param_name":"tape_warmth","value":0.08},
            {"cmd":"SetParamByName","node_id":10,"param_name":"analog_hiss","value":0.0},
            {"cmd":"ConnectCable","from_node":1,"from_port":4,"to_node":4,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":1,"from_port":4,"to_node":5,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":2,"from_port":4,"to_node":6,"to_port":0,"amount":0.78},
            {"cmd":"ConnectCable","from_node":2,"from_port":4,"to_node":6,"to_port":5,"amount":0.78},
            {"cmd":"ConnectCable","from_node":3,"from_port":3,"to_node":6,"to_port":0,"amount":0.52},
            {"cmd":"ConnectCable","from_node":3,"from_port":4,"to_node":6,"to_port":5,"amount":0.52},
            {"cmd":"ConnectCable","from_node":5,"from_port":5,"to_node":6,"to_port":1,"amount":2.25},
            {"cmd":"ConnectCable","from_node":6,"from_port":4,"to_node":7,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":6,"from_port":6,"to_node":7,"to_port":4,"amount":1.0},
            {"cmd":"ConnectCable","from_node":4,"from_port":5,"to_node":7,"to_port":2,"amount":1.0},
            {"cmd":"ConnectCable","from_node":7,"from_port":3,"to_node":8,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":7,"from_port":5,"to_node":8,"to_port":1,"amount":1.0},
            {"cmd":"ConnectCable","from_node":8,"from_port":4,"to_node":9,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":8,"from_port":5,"to_node":9,"to_port":1,"amount":1.0},
            {"cmd":"ConnectCable","from_node":9,"from_port":5,"to_node":10,"to_port":0,"amount":1.0},
            {"cmd":"ConnectCable","from_node":9,"from_port":6,"to_node":10,"to_port":1,"amount":1.0},
            {"cmd":"SetMasterReverb","mix":0.06,"decay":0.40,"damping":0.70}
          ]
        }"#;
        let cmd: GraphCommand = serde_json::from_str(batch_json).expect("valid Eva bass batch");
        let resp = api.execute(cmd);
        let resp_str = serde_json::to_string(&resp).unwrap();
        assert!(!resp_str.contains("\"status\":\"Error\""), "Eva Bass batch failed: {resp_str}");

        let bp = api.preset().to_blueprint().expect("Eva bass blueprint");
        let rev = api.master_reverb();
        let st = 60.0 / 125.0 / 4.0; // 125 BPM 16th-note grid
        // Driving offbeat pumping octave Euro-Pop bass: C#m (37/49) - A (33/45) - E (40/52) - B (35/47)
        let roots: &[f32] = &[37.0, 33.0, 40.0, 35.0, 40.0, 33.0, 35.0, 37.0];
        let mut notes = Vec::new();
        for (bar, &root) in roots.iter().enumerate() {
            let base = bar * 16;
            // Classic Euro-Pop offbeat pumping octave pattern: (root on 2, oct on 3, root on 6, oct on 7, ...)
            let pat: &[(usize, f32, f32)] = &[
                (2, 1.6, root), (4, 1.5, root + 12.0), (6, 1.6, root),
                (10, 1.6, root), (12, 1.5, root + 12.0), (14, 1.6, root),
            ];
            for &(s, d, m) in pat {
                notes.push(NoteEvent {
                    start_s: (base + s) as f32 * st,
                    dur_s: d * st,
                    midi: m,
                    vel: 0.94,
                });
            }
        }
        let (l, r) = render_solo(&bp, rev, 128.0 * st + 0.8, &notes, 0.94);
        write_wav(&out_dir.join("07_vintazh_eva_euro_bass_ai_router.wav"), &l, &r).unwrap();
        println!("OK 07_vintazh_eva_euro_bass_ai_router");
    }
}
