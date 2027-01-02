//! Render 10 studio-quality musical audio demos showcasing OpenSynth Unleashed Stage A
//! (Per-Voice 8x / 384 kHz HIIR Oversampling + Multi-Physics 24-Mode ModalResonator).

use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use opensynth_core::voice::DesktopSynthEngine;
use opensynth_core::{EngineProfile, NodeId, ParamId};
use opensynth_preset::unleashed::unleashed_stage_a_presets;
use opensynth_preset::Preset;

const SR: f32 = 48_000.0;

fn write_wav_stereo_16(path: &Path, left: &[f32], right: &[f32]) {
    let n = left.len().min(right.len());
    // Gentle peak normalization to -1.0 dBFS (~0.89) so every demo is loud, clear, and zero-clip
    let mut peak = 1e-6f32;
    for i in 0..n {
        peak = peak.max(left[i].abs()).max(right[i].abs());
    }
    let gain = if peak > 0.01 { (0.88 / peak).min(3.5) } else { 1.0 };

    let data_bytes = (n * 4) as u32;
    let mut buf = Vec::with_capacity(44 + data_bytes as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes()); // PCM
    buf.extend_from_slice(&2u16.to_le_bytes()); // Stereo
    buf.extend_from_slice(&(SR as u32).to_le_bytes());
    buf.extend_from_slice(&((SR as u32) * 4).to_le_bytes());
    buf.extend_from_slice(&4u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());
    for i in 0..n {
        let sl = (left[i] * gain).clamp(-1.0, 1.0);
        let sr = (right[i] * gain).clamp(-1.0, 1.0);
        buf.extend_from_slice(&((sl * 32767.0) as i16).to_le_bytes());
        buf.extend_from_slice(&((sr * 32767.0) as i16).to_le_bytes());
    }
    let mut f = File::create(path).expect("create wav");
    f.write_all(&buf).expect("write wav");
}

struct NoteEvent {
    start_s: f32,
    dur_s: f32,
    midi: f32,
    vel: f32,
}

fn render_sequence(
    preset: &Preset,
    oversampling: u8,
    reverb: (f32, f32, f32),
    events: &[NoteEvent],
    total_s: f32,
    expressive_sweep: bool,
) -> (Vec<f32>, Vec<f32>) {
    let profile = EngineProfile::desktop_unleashed(SR).with_oversampling(oversampling);
    let mut engine = DesktopSynthEngine::new_boxed(profile);
    let bp = preset.to_blueprint().expect("valid preset blueprint");
    engine.load_patch(&bp).expect("load patch");
    engine.set_master_reverb(reverb.0, reverb.1, reverb.2);

    let total_samples = (total_s * SR) as usize;
    let mut out_l = vec![0.0f32; total_samples];
    let mut out_r = vec![0.0f32; total_samples];
    let mut active: Vec<(u32, usize)> = Vec::new();
    let mut started = vec![false; events.len()];
    let mut next_id = 1u32;

    let mut pos = 0usize;
    let mut blk_l = [0.0f32; 64];
    let mut blk_r = [0.0f32; 64];
    while pos < total_samples {
        let blk = 64.min(total_samples - pos);
        let t = pos as f32 / SR;
        for (idx, ev) in events.iter().enumerate() {
            if !started[idx] && t >= ev.start_s {
                started[idx] = true;
                let id = next_id;
                next_id += 1;
                engine.note_on(id, ev.midi, ev.vel);
                active.push((id, ((ev.start_s + ev.dur_s) * SR) as usize));
            }
        }
        active.retain(|&(id, end_samp)| {
            if pos >= end_samp {
                engine.note_off(id);
                false
            } else {
                if expressive_sweep {
                    let y = 0.5 + 0.42 * (t * 2.2).sin();
                    let z = 0.65 + 0.30 * (t * 1.4).cos();
                    let bend = 0.15 * (t * 5.2).sin();
                    engine.update_expression(id, bend, y, z);
                }
                true
            }
        });

        engine.render_stereo(&mut blk_l[..blk], &mut blk_r[..blk]);
        out_l[pos..pos + blk].copy_from_slice(&blk_l[..blk]);
        out_r[pos..pos + blk].copy_from_slice(&blk_r[..blk]);
        pos += blk;
    }
    (out_l, out_r)
}

fn main() {
    let out_dir = Path::new("demos/unleashed_stage_a");
    fs::create_dir_all(out_dir).expect("mkdir demos/unleashed_stage_a");
    let presets = unleashed_stage_a_presets();
    let by_name = |name: &str| -> Preset {
        presets
            .iter()
            .find(|p| p.metadata.name == name)
            .unwrap_or_else(|| panic!("missing preset {name}"))
            .clone()
    };

    // 1. Unleashed 384kHz Tube Bass (deep hypnotic house/synthwave bassline)
    {
        let p = by_name("Unleashed 384kHz Tube Bass");
        let seq = [
            NoteEvent { start_s: 0.05, dur_s: 0.35, midi: 36.0, vel: 0.95 },
            NoteEvent { start_s: 0.45, dur_s: 0.22, midi: 36.0, vel: 0.85 },
            NoteEvent { start_s: 0.72, dur_s: 0.35, midi: 43.0, vel: 0.92 },
            NoteEvent { start_s: 1.15, dur_s: 0.40, midi: 41.0, vel: 0.90 },
            NoteEvent { start_s: 1.65, dur_s: 0.35, midi: 39.0, vel: 0.95 },
            NoteEvent { start_s: 2.08, dur_s: 0.28, midi: 43.0, vel: 0.88 },
            NoteEvent { start_s: 2.45, dur_s: 0.75, midi: 36.0, vel: 0.98 },
        ];
        let (l, r) = render_sequence(&p, 8, (0.12, 0.72, 0.40), &seq, 3.8, true);
        write_wav_stereo_16(&out_dir.join("01_unleashed_384khz_tube_bass.wav"), &l, &r);
    }

    // 2. Unleashed 8x Analog Brass (fat polyphonic 8x per-voice transistor brass chords)
    {
        let p = by_name("Unleashed 8x Analog Brass");
        let seq = [
            // Cm9 chord
            NoteEvent { start_s: 0.05, dur_s: 1.35, midi: 48.0, vel: 0.88 },
            NoteEvent { start_s: 0.06, dur_s: 1.35, midi: 55.0, vel: 0.85 },
            NoteEvent { start_s: 0.07, dur_s: 1.35, midi: 58.0, vel: 0.84 },
            NoteEvent { start_s: 0.08, dur_s: 1.35, midi: 62.0, vel: 0.86 },
            // Abmaj7 chord
            NoteEvent { start_s: 1.55, dur_s: 1.45, midi: 44.0, vel: 0.90 },
            NoteEvent { start_s: 1.56, dur_s: 1.45, midi: 51.0, vel: 0.86 },
            NoteEvent { start_s: 1.57, dur_s: 1.45, midi: 55.0, vel: 0.85 },
            NoteEvent { start_s: 1.58, dur_s: 1.45, midi: 60.0, vel: 0.88 },
            // Bb6 chord
            NoteEvent { start_s: 3.15, dur_s: 1.45, midi: 46.0, vel: 0.92 },
            NoteEvent { start_s: 3.16, dur_s: 1.45, midi: 53.0, vel: 0.88 },
            NoteEvent { start_s: 3.17, dur_s: 1.45, midi: 58.0, vel: 0.86 },
            NoteEvent { start_s: 3.18, dur_s: 1.45, midi: 62.0, vel: 0.90 },
        ];
        let (l, r) = render_sequence(&p, 8, (0.28, 0.86, 0.34), &seq, 5.4, true);
        write_wav_stereo_16(&out_dir.join("02_unleashed_8x_analog_brass.wav"), &l, &r);
    }

    // 3. Unleashed 8x West-Coast Fold (silky zero-aliasing Buchla wavefolder melody)
    {
        let p = by_name("Unleashed 8x West-Coast Fold");
        let seq = [
            NoteEvent { start_s: 0.05, dur_s: 0.42, midi: 60.0, vel: 0.90 },
            NoteEvent { start_s: 0.50, dur_s: 0.36, midi: 63.0, vel: 0.88 },
            NoteEvent { start_s: 0.90, dur_s: 0.45, midi: 67.0, vel: 0.92 },
            NoteEvent { start_s: 1.40, dur_s: 0.55, midi: 72.0, vel: 0.95 },
            NoteEvent { start_s: 2.00, dur_s: 0.38, midi: 70.0, vel: 0.88 },
            NoteEvent { start_s: 2.42, dur_s: 0.95, midi: 67.0, vel: 0.94 },
        ];
        let (l, r) = render_sequence(&p, 8, (0.26, 0.82, 0.32), &seq, 4.1, true);
        write_wav_stereo_16(&out_dir.join("03_unleashed_8x_west_coast_fold.wav"), &l, &r);
    }

    // 4. Modal Bowed Cello String (24-mode physical stiff string + bow friction)
    {
        let p = by_name("Modal Bowed Cello String");
        let seq = [
            NoteEvent { start_s: 0.05, dur_s: 1.10, midi: 45.0, vel: 0.92 },
            NoteEvent { start_s: 1.20, dur_s: 0.85, midi: 48.0, vel: 0.88 },
            NoteEvent { start_s: 2.10, dur_s: 0.90, midi: 52.0, vel: 0.95 },
            NoteEvent { start_s: 3.05, dur_s: 1.40, midi: 50.0, vel: 0.90 },
        ];
        let (l, r) = render_sequence(&p, 8, (0.34, 0.88, 0.35), &seq, 5.2, true);
        write_wav_stereo_16(&out_dir.join("04_modal_bowed_cello_string.wav"), &l, &r);
    }

    // 5. Modal Bamboo Wind Column (24-mode acoustic standing-wave bore)
    {
        let p = by_name("Modal Bamboo Wind Column");
        let seq = [
            NoteEvent { start_s: 0.05, dur_s: 0.85, midi: 62.0, vel: 0.88 },
            NoteEvent { start_s: 0.95, dur_s: 0.55, midi: 65.0, vel: 0.85 },
            NoteEvent { start_s: 1.55, dur_s: 0.70, midi: 67.0, vel: 0.90 },
            NoteEvent { start_s: 2.30, dur_s: 1.25, midi: 69.0, vel: 0.94 },
            NoteEvent { start_s: 3.60, dur_s: 0.90, midi: 62.0, vel: 0.84 },
        ];
        let (l, r) = render_sequence(&p, 8, (0.38, 0.88, 0.32), &seq, 5.3, true);
        write_wav_stereo_16(&out_dir.join("05_modal_bamboo_wind_column.wav"), &l, &r);
    }

    // 6. Modal Tribal Tabla Membrane (24-mode inharmonic Bessel circular drumhead groove)
    {
        let p = by_name("Modal Tribal Tabla Membrane");
        let seq = [
            NoteEvent { start_s: 0.05, dur_s: 0.25, midi: 45.0, vel: 0.98 },
            NoteEvent { start_s: 0.35, dur_s: 0.20, midi: 52.0, vel: 0.82 },
            NoteEvent { start_s: 0.55, dur_s: 0.20, midi: 55.0, vel: 0.86 },
            NoteEvent { start_s: 0.85, dur_s: 0.25, midi: 45.0, vel: 0.95 },
            NoteEvent { start_s: 1.15, dur_s: 0.18, midi: 57.0, vel: 0.90 },
            NoteEvent { start_s: 1.35, dur_s: 0.18, midi: 52.0, vel: 0.78 },
            NoteEvent { start_s: 1.55, dur_s: 0.22, midi: 48.0, vel: 0.92 },
            NoteEvent { start_s: 1.90, dur_s: 0.25, midi: 45.0, vel: 1.00 },
            NoteEvent { start_s: 2.25, dur_s: 0.20, midi: 55.0, vel: 0.88 },
            NoteEvent { start_s: 2.50, dur_s: 0.30, midi: 50.0, vel: 0.94 },
            NoteEvent { start_s: 2.90, dur_s: 0.40, midi: 45.0, vel: 0.98 },
        ];
        let (l, r) = render_sequence(&p, 8, (0.24, 0.78, 0.36), &seq, 3.9, false);
        write_wav_stereo_16(&out_dir.join("06_modal_tribal_tabla_membrane.wav"), &l, &r);
    }

    // 7. Modal Cathedral Bronze Bell (24-mode struck bronze bell eigenfrequencies)
    {
        let p = by_name("Modal Cathedral Bronze Bell");
        let seq = [
            NoteEvent { start_s: 0.05, dur_s: 1.2, midi: 57.0, vel: 0.95 },
            NoteEvent { start_s: 0.85, dur_s: 1.2, midi: 64.0, vel: 0.90 },
            NoteEvent { start_s: 1.65, dur_s: 1.2, midi: 69.0, vel: 0.92 },
            NoteEvent { start_s: 2.45, dur_s: 1.8, midi: 72.0, vel: 0.96 },
        ];
        let (l, r) = render_sequence(&p, 8, (0.42, 0.91, 0.28), &seq, 5.5, false);
        write_wav_stereo_16(&out_dir.join("07_modal_cathedral_bronze_bell.wav"), &l, &r);
    }

    // 8. Modal Crystal Glass Marimba (SolidBody Euler-Bernoulli free-free bar material=0.05)
    {
        let mut p = by_name("Modal Cathedral Bronze Bell");
        p.metadata.name = "Modal Crystal Glass Marimba".into();
        if let Some(m) = p.modules.iter_mut().find(|m| m.kind == "ModalResonator") {
            for pr in &mut m.params {
                match pr.id {
                    1 => pr.value = 0.04, // Pure Euler-Bernoulli glass/marimba bar!
                    2 => pr.value = 0.42, // Snappier woody/glassy decay
                    3 => pr.value = 0.88, // Sparkling highs
                    _ => {}
                }
            }
        }
        let notes = [60.0, 64.0, 67.0, 72.0, 76.0, 72.0, 67.0, 64.0, 62.0, 65.0, 69.0, 74.0];
        let seq: Vec<NoteEvent> = notes
            .iter()
            .enumerate()
            .map(|(i, &m)| NoteEvent {
                start_s: 0.05 + (i as f32) * 0.24,
                dur_s: 0.22,
                midi: m,
                vel: 0.88 + (i % 3) as f32 * 0.04,
            })
            .collect();
        let (l, r) = render_sequence(&p, 8, (0.34, 0.85, 0.30), &seq, 4.2, false);
        write_wav_stereo_16(&out_dir.join("08_modal_crystal_glass_marimba.wav"), &l, &r);
    }

    // 9. Unleashed Hybrid Modal+8x Lead (WavetableOsc -> ModalResonator -> 8x TubeSaturator8x)
    {
        let p = by_name("Unleashed Hybrid Modal+8x Lead");
        let seq = [
            NoteEvent { start_s: 0.05, dur_s: 0.45, midi: 60.0, vel: 0.92 },
            NoteEvent { start_s: 0.55, dur_s: 0.35, midi: 62.0, vel: 0.90 },
            NoteEvent { start_s: 0.95, dur_s: 0.55, midi: 67.0, vel: 0.96 },
            NoteEvent { start_s: 1.55, dur_s: 0.40, midi: 65.0, vel: 0.88 },
            NoteEvent { start_s: 2.00, dur_s: 0.40, midi: 63.0, vel: 0.90 },
            NoteEvent { start_s: 2.45, dur_s: 1.15, midi: 60.0, vel: 0.98 },
        ];
        let (l, r) = render_sequence(&p, 8, (0.30, 0.86, 0.34), &seq, 4.4, true);
        write_wav_stereo_16(&out_dir.join("09_unleashed_hybrid_modal_tube_lead.wav"), &l, &r);
    }

    // 10. Unleashed 8x Deep Sci-Fi Sub-Tube + Bowed String Chord Finale (live parameter morph)
    {
        let p = by_name("Unleashed 8x West-Coast Fold");
        let profile = EngineProfile::desktop_unleashed_8x(SR);
        let mut engine = DesktopSynthEngine::new_boxed(profile);
        let bp = p.to_blueprint().unwrap();
        engine.load_patch(&bp).unwrap();
        engine.set_master_reverb(0.32, 0.88, 0.30);

        let total_samples = (4.5 * SR) as usize;
        let mut out_l = vec![0.0f32; total_samples];
        let mut out_r = vec![0.0f32; total_samples];
        // Epic minor-9th chord with live continuous 384 kHz wavefold drive sweep!
        for (i, &m) in [48.0, 55.0, 58.0, 62.0, 67.0].iter().enumerate() {
            engine.note_on(i as u32 + 1, m, 0.88);
        }
        let mut pos = 0usize;
        let mut blk_l = [0.0f32; 64];
        let mut blk_r = [0.0f32; 64];
        while pos < total_samples {
            let blk = 64.min(total_samples - pos);
            let t = pos as f32 / SR;
            // Smoothly sweep TubeSaturator8x drive (1.5 -> 13.0 -> 3.0) and bias at 384 kHz!
            let drv = 2.0 + 10.5 * (0.5 - 0.5 * (t * 1.4).cos());
            let bias = 0.2 + 0.7 * (0.5 + 0.5 * (t * 0.9).sin());
            engine.set_param(NodeId(3), ParamId(0), drv);
            engine.set_param(NodeId(3), ParamId(1), bias);
            if t > 3.2 {
                for i in 1..=5 {
                    engine.note_off(i);
                }
            }
            engine.render_stereo(&mut blk_l[..blk], &mut blk_r[..blk]);
            out_l[pos..pos + blk].copy_from_slice(&blk_l[..blk]);
            out_r[pos..pos + blk].copy_from_slice(&blk_r[..blk]);
            pos += blk;
        }
        write_wav_stereo_16(&out_dir.join("10_unleashed_384khz_morphing_chord.wav"), &out_l, &out_r);
    }

    println!("Rendered 10 OpenSynth Unleashed Stage A stereo 48kHz demos into demos/unleashed_stage_a/");
}
