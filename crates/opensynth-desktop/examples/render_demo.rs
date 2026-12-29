//! Renders musical audio demos directly through OpenSynth's Desktop DSP engine (`HeadlessProcessor`)
//! for live auditioning & Telegram sharing.
//!
//! Usage:
//!   cargo run --release -p opensynth-desktop --example render_demo -- <output_dir>

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

use opensynth_core::{EngineProfile, NodeId, ParamId};
use opensynth_desktop::bridge::AudioCommand;
use opensynth_desktop::HeadlessProcessor;
use opensynth_preset::factory::factory_presets;

const SR: f32 = 48_000.0;
const BLOCK: usize = 256;
const MASTER_GAIN: f32 = 0.68;

#[derive(Clone, Copy)]
struct NoteEvent {
    start_s: f32,
    dur_s: f32,
    midi: f32,
    vel: f32,
}

#[derive(Clone, Copy)]
struct ParamEvent {
    time_s: f32,
    node_id: u16,
    param_id: u8,
    value: f32,
}

fn render_track(
    preset_idx: usize,
    total_s: f32,
    notes: &[NoteEvent],
    params: &[ParamEvent],
    gain: f32,
) -> (Vec<f32>, Vec<f32>) {
    let presets = factory_presets();
    let preset = &presets[preset_idx];
    let (mut proc, mut prod) = HeadlessProcessor::new(EngineProfile::desktop_unleashed(SR));
    let bp = preset.to_blueprint().expect("preset to blueprint");
    let _ = prod.push(AudioCommand::LoadBlueprint(Box::new(bp)));

    let total_samples = (total_s * SR) as usize;
    let mut out_l = vec![0.0f32; total_samples];
    let mut out_r = vec![0.0f32; total_samples];

    // Pre-build note-on / note-off schedule in sample indices
    let mut scheduled: Vec<(usize, bool, u32, f32, f32)> = Vec::with_capacity(notes.len() * 2);
    for (idx, n) in notes.iter().enumerate() {
        let on_s = (n.start_s * SR) as usize;
        let off_s = ((n.start_s + n.dur_s) * SR) as usize;
        let id = (idx as u32) + 1;
        scheduled.push((on_s, true, id, n.midi, n.vel));
        scheduled.push((off_s, false, id, n.midi, 0.0));
    }
    scheduled.sort_by_key(|e| e.0);

    let mut p_sched: Vec<(usize, u16, u8, f32)> = params
        .iter()
        .map(|p| ((p.time_s * SR) as usize, p.node_id, p.param_id, p.value))
        .collect();
    p_sched.sort_by_key(|e| e.0);

    let mut n_cursor = 0usize;
    let mut p_cursor = 0usize;
    let mut pos = 0usize;

    while pos < total_samples {
        let end = (pos + BLOCK).min(total_samples);
        while n_cursor < scheduled.len() && scheduled[n_cursor].0 <= pos {
            let (_, is_on, id, midi, vel) = scheduled[n_cursor];
            if is_on {
                let _ = prod.push(AudioCommand::NoteOn {
                    note_id: id,
                    midi_note: midi,
                    velocity: vel,
                });
            } else {
                let _ = prod.push(AudioCommand::NoteOff { note_id: id });
            }
            n_cursor += 1;
        }
        while p_cursor < p_sched.len() && p_sched[p_cursor].0 <= pos {
            let (_, node_id, param_id, value) = p_sched[p_cursor];
            let _ = prod.push(AudioCommand::SetParam {
                node: NodeId(node_id),
                param: ParamId(param_id),
                value,
            });
            p_cursor += 1;
        }

        proc.process_stereo(&mut out_l[pos..end], &mut out_r[pos..end], MASTER_GAIN);
        for i in pos..end {
            out_l[i] *= gain;
            out_r[i] *= gain;
        }
        pos = end;
    }

    (out_l, out_r)
}

fn mix_and_master(layers: &[(&[f32], &[f32])]) -> (Vec<f32>, Vec<f32>) {
    let len = layers.iter().map(|(l, _)| l.len()).max().unwrap_or(0);
    let mut mix_l = vec![0.0f32; len];
    let mut mix_r = vec![0.0f32; len];
    for (l, r) in layers {
        for i in 0..l.len() {
            mix_l[i] += l[i];
            mix_r[i] += r[i];
        }
    }
    // Transparent linear-below-threshold mastering limiter + fade-out last 0.25s
    let fade_samples = (0.25 * SR) as usize;
    let soft_limit = |x: f32| -> f32 {
        let a = x.abs();
        if a <= 0.78 {
            x
        } else {
            x.signum() * (0.78 + 0.17 * ((a - 0.78) / 0.17).tanh())
        }
    };
    for i in 0..len {
        let mut s_l = soft_limit(mix_l[i] * 0.90);
        let mut s_r = soft_limit(mix_r[i] * 0.90);
        if len > fade_samples && i >= len - fade_samples {
            let t = (len - i) as f32 / fade_samples as f32;
            s_l *= t;
            s_r *= t;
        }
        mix_l[i] = s_l;
        mix_r[i] = s_r;
    }
    (mix_l, mix_r)
}

fn write_wav(path: &PathBuf, left: &[f32], right: &[f32]) -> std::io::Result<()> {
    let n = left.len().min(right.len());
    let data_bytes = (n * 4) as u32;
    let file = File::create(path)?;
    let mut w = BufWriter::new(file);
    w.write_all(b"RIFF")?;
    w.write_all(&(36 + data_bytes).to_le_bytes())?;
    w.write_all(b"WAVE")?;
    w.write_all(b"fmt ")?;
    w.write_all(&16u32.to_le_bytes())?;
    w.write_all(&1u16.to_le_bytes())?; // PCM
    w.write_all(&2u16.to_le_bytes())?; // Stereo
    w.write_all(&(SR as u32).to_le_bytes())?;
    w.write_all(&((SR as u32) * 4).to_le_bytes())?;
    w.write_all(&4u16.to_le_bytes())?;
    w.write_all(&16u16.to_le_bytes())?;
    w.write_all(b"data")?;
    w.write_all(&data_bytes.to_le_bytes())?;
    for i in 0..n {
        let sl = (left[i].clamp(-1.0, 1.0) * 32767.0) as i16;
        let sr = (right[i].clamp(-1.0, 1.0) * 32767.0) as i16;
        w.write_all(&sl.to_le_bytes())?;
        w.write_all(&sr.to_le_bytes())?;
    }
    w.flush()?;
    Ok(())
}

fn stats(l: &[f32], r: &[f32]) -> (f32, f32) {
    let mut sum_sq = 0.0f64;
    let mut peak = 0.0f32;
    for (&a, &b) in l.iter().zip(r.iter()) {
        sum_sq += (a * a + b * b) as f64 * 0.5;
        peak = peak.max(a.abs()).max(b.abs());
    }
    let rms = (sum_sq / l.len().max(1) as f64).sqrt() as f32;
    (rms, peak)
}

fn main() {
    let out_dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("demos"));
    std::fs::create_dir_all(&out_dir).expect("create output dir");

    let presets = factory_presets();

    // =========================================================================
    // 1. All-8 Factory Presets Showcase
    // =========================================================================
    let mut all_l = Vec::new();
    let mut all_r = Vec::new();
    let gap = vec![0.0f32; (0.35 * SR) as usize];

    for (i, p) in presets.iter().take(8).enumerate() {
        let notes: Vec<NoteEvent> = match i {
            // Bass presets: Massive Neuro Reese (0), Minimoog 9K Fat Sub (1), Modern Talking Growl (4)
            0 | 1 | 4 => vec![
                NoteEvent { start_s: 0.05, dur_s: 0.95, midi: 38.0, vel: 0.95 }, // D2
                NoteEvent { start_s: 1.05, dur_s: 0.45, midi: 41.0, vel: 0.90 }, // F2
                NoteEvent { start_s: 1.55, dur_s: 0.45, midi: 43.0, vel: 0.92 }, // G2
                NoteEvent { start_s: 2.05, dur_s: 1.15, midi: 34.0, vel: 0.96 }, // Bb1
            ],
            // Chords: Supersaw (2), Juno Brass (3), Blade Runner Pad (5)
            2 | 3 | 5 => vec![
                // Dm9
                NoteEvent { start_s: 0.05, dur_s: 1.55, midi: 50.0, vel: 0.85 },
                NoteEvent { start_s: 0.05, dur_s: 1.55, midi: 57.0, vel: 0.80 },
                NoteEvent { start_s: 0.05, dur_s: 1.55, midi: 60.0, vel: 0.80 },
                NoteEvent { start_s: 0.05, dur_s: 1.55, midi: 64.0, vel: 0.82 },
                // Bbmaj7
                NoteEvent { start_s: 1.70, dur_s: 1.65, midi: 46.0, vel: 0.85 },
                NoteEvent { start_s: 1.70, dur_s: 1.65, midi: 53.0, vel: 0.80 },
                NoteEvent { start_s: 1.70, dur_s: 1.65, midi: 57.0, vel: 0.80 },
                NoteEvent { start_s: 1.70, dur_s: 1.65, midi: 62.0, vel: 0.84 },
            ],
            // Pluck / Acid / Glass arpeggio: Acid 303 (6), MicroFreak Glass (7)
            _ => {
                let seq = [50.0, 57.0, 62.0, 65.0, 69.0, 65.0, 62.0, 57.0, 46.0, 53.0, 58.0, 62.0, 65.0, 62.0, 58.0, 53.0];
                seq.iter()
                    .enumerate()
                    .map(|(k, &m)| NoteEvent {
                        start_s: 0.05 + k as f32 * 0.18,
                        dur_s: 0.14,
                        midi: m,
                        vel: if k % 4 == 0 { 0.96 } else { 0.78 },
                    })
                    .collect()
            }
        };
        let (l, r) = render_track(i, 3.8, &notes, &[], 0.95);
        let (rms, peak) = stats(&l, &r);
        println!(
            "Preset #{}: {:<28} | rms={:.4} | peak={:.4}",
            i + 1,
            p.metadata.name,
            rms,
            peak
        );
        all_l.extend_from_slice(&l);
        all_r.extend_from_slice(&r);
        all_l.extend_from_slice(&gap);
        all_r.extend_from_slice(&gap);
    }
    let p1 = out_dir.join("01_preset_showcase_all_8.wav");
    write_wav(&p1, &all_l, &all_r).expect("write showcase wav");

    // =========================================================================
    // 2. Cyberpunk Neuro-Reese Mini-Composition (136 BPM, 16 bars / ~14.5s)
    // =========================================================================
    let step = 60.0 / 136.0 / 4.0; // 16th note
    let total_cyber = step * 128.0 + 1.4;

    // Layer A: Massive Neuro Reese Bassline + live wavetable morph & filter sweep
    let mut reese_notes = Vec::new();
    let mut reese_params = Vec::new();
    let bass_bars = [
        (0, 14, 38.0),  // D2
        (16, 14, 38.0), // D2
        (32, 14, 41.0), // F2
        (48, 14, 43.0), // G2
        (64, 14, 34.0), // Bb1
        (80, 14, 34.0), // Bb1
        (96, 14, 33.0), // A1
        (112, 14, 36.0), // C2
    ];
    for &(st, len, midi) in &bass_bars {
        reese_notes.push(NoteEvent {
            start_s: st as f32 * step,
            dur_s: len as f32 * step,
            midi,
            vel: 0.95,
        });
    }
    for k in 0..64 {
        let t = k as f32 * step * 2.0;
        let phase = (k as f32 / 64.0) * std::f32::consts::TAU * 2.0;
        let morph = 0.52 + 0.34 * (0.5 + 0.5 * phase.sin());
        let cutoff = 520.0 + 1800.0 * (0.5 + 0.5 * (phase * 0.5).sin());
        reese_params.push(ParamEvent { time_s: t, node_id: 2, param_id: 0, value: morph });
        reese_params.push(ParamEvent { time_s: t, node_id: 5, param_id: 0, value: cutoff });
    }
    let (r_l, r_r) = render_track(0, total_cyber, &reese_notes, &reese_params, 0.72);

    // Layer B: Acid 303 Resonant Pluck strictly diatonic D-minor arp (1 octave above bass, matching chord tones)
    let mut acid_notes = Vec::new();
    let bar_arps: [&[f32]; 4] = [
        &[62.0, 65.0, 69.0, 74.0, 69.0, 65.0, 62.0, 69.0], // Dm (D4 F4 A4 D5)
        &[65.0, 69.0, 72.0, 77.0, 72.0, 69.0, 65.0, 72.0], // F  (F4 A4 C5 F5)
        &[58.0, 62.0, 65.0, 70.0, 65.0, 62.0, 58.0, 65.0], // Bb (Bb3 D4 F4 Bb4)
        &[64.0, 69.0, 73.0, 76.0, 73.0, 69.0, 64.0, 69.0], // A  (E4 A4 C#5 E5)
    ];
    for s in 32..128 {
        if s % 2 == 0 {
            let chord_idx = (s / 32).min(3);
            let pat = bar_arps[chord_idx];
            acid_notes.push(NoteEvent {
                start_s: s as f32 * step,
                dur_s: step * 1.1,
                midi: pat[(s / 2) % pat.len()],
                vel: if s % 4 == 0 { 0.88 } else { 0.72 },
            });
        }
    }
    let (a_l, a_r) = render_track(6, total_cyber, &acid_notes, &[], 0.42);

    // Layer C: Blade Runner CS-80 Pad atmospheric chords
    let pad_chords: &[(usize, usize, &[f32])] = &[
        (0, 32, &[50.0, 57.0, 60.0, 65.0]),
        (32, 32, &[53.0, 57.0, 60.0, 64.0]),
        (64, 32, &[46.0, 53.0, 57.0, 62.0]),
        (96, 32, &[45.0, 52.0, 55.0, 61.0]),
    ];
    let mut pad_notes = Vec::new();
    for &(st, len, chord) in pad_chords {
        for &m in chord {
            pad_notes.push(NoteEvent {
                start_s: st as f32 * step,
                dur_s: (len as f32 - 1.5) * step,
                midi: m,
                vel: 0.75,
            });
        }
    }
    let (p_l, p_r) = render_track(5, total_cyber, &pad_notes, &[], 0.42);

    let (cyber_l, cyber_r) = mix_and_master(&[(&r_l, &r_r), (&a_l, &a_r), (&p_l, &p_r)]);
    let (c_rms, c_peak) = stats(&cyber_l, &cyber_r);
    println!("Track 2: Cyberpunk Neuro-Reese Jam | rms={:.4} | peak={:.4}", c_rms, c_peak);
    write_wav(&out_dir.join("02_cyberpunk_neuro_jam.wav"), &cyber_l, &cyber_r).expect("write cyber wav");

    // =========================================================================
    // 3. 80s Retrowave Midnight Drive (110 BPM, ~18s)
    // =========================================================================
    let beat = 60.0 / 110.0;
    let eighth = beat * 0.5;
    let total_retro = eighth * 64.0 + 1.8;

    // Layer A: Minimoog 9K Fat Sub pulsing 8th-note synthwave bassline (Am - F - C - G)
    let bass_roots = [45.0f32, 41.0, 48.0, 43.0]; // A2, F2, C3, G2
    let mut sub_notes = Vec::new();
    for i in 0..64 {
        let chord_idx = (i / 16) % 4;
        let oct = if i % 2 == 1 { 0.0 } else { -12.0 };
        sub_notes.push(NoteEvent {
            start_s: i as f32 * eighth,
            dur_s: eighth * 0.72,
            midi: bass_roots[chord_idx] + oct,
            vel: if i % 4 == 0 { 0.92 } else { 0.76 },
        });
    }
    let (sb_l, sb_r) = render_track(1, total_retro, &sub_notes, &[], 0.46);

    // Layer B: Blade Runner CS-80 Pad warm nostalgic progression
    let retro_chords: &[(usize, &[f32])] = &[
        (0, &[57.0, 60.0, 64.0, 67.0]),  // Am7
        (16, &[53.0, 57.0, 60.0, 64.0]), // Fmaj7
        (32, &[60.0, 64.0, 67.0, 71.0]), // Cmaj7
        (48, &[55.0, 59.0, 62.0, 67.0]), // G
    ];
    let mut rp_notes = Vec::new();
    for &(st, chord) in retro_chords {
        for &m in chord {
            rp_notes.push(NoteEvent {
                start_s: st as f32 * eighth,
                dur_s: 15.0 * eighth,
                midi: m,
                vel: 0.74,
            });
        }
    }
    let (rp_l, rp_r) = render_track(5, total_retro, &rp_notes, &[], 0.44);

    // Layer C: Retrowave Juno Brass soaring lead melody
    let melody: &[(usize, f32, f32)] = &[
        (0, 3.0, 76.0),  // E5
        (4, 2.0, 72.0),  // C5
        (6, 2.0, 74.0),  // D5
        (8, 6.0, 76.0),  // E5
        (16, 3.0, 79.0), // G5
        (20, 2.0, 76.0), // E5
        (22, 2.0, 72.0), // C5
        (24, 6.0, 74.0), // D5
        (32, 3.0, 76.0), // E5
        (36, 2.0, 79.0), // G5
        (38, 2.0, 81.0), // A5
        (40, 6.0, 79.0), // G5
        (48, 3.0, 74.0), // D5
        (52, 2.0, 76.0), // E5
        (54, 2.0, 72.0), // C5
        (56, 7.0, 71.0), // B4
    ];
    let lead_notes: Vec<NoteEvent> = melody
        .iter()
        .map(|&(st, dur, midi)| NoteEvent {
            start_s: st as f32 * eighth,
            dur_s: dur * eighth,
            midi,
            vel: 0.88,
        })
        .collect();
    let (ld_l, ld_r) = render_track(3, total_retro, &lead_notes, &[], 0.54);

    let (retro_l, retro_r) = mix_and_master(&[(&sb_l, &sb_r), (&rp_l, &rp_r), (&ld_l, &ld_r)]);
    let (rt_rms, rt_peak) = stats(&retro_l, &retro_r);
    println!("Track 3: 80s Retrowave Midnight Drive | rms={:.4} | peak={:.4}", rt_rms, rt_peak);
    write_wav(&out_dir.join("03_retrowave_midnight_drive.wav"), &retro_l, &retro_r).expect("write retro wav");

    // =========================================================================
    // 4. Milestone 3 Analog Showcase (118 BPM, A minor: Glide 808 + AnalogPhaser + CombFilter + FM RingMod)
    // =========================================================================
    let find_idx = |name: &str| -> usize {
        presets
            .iter()
            .position(|p| p.metadata.name == name)
            .unwrap_or(0)
    };
    let idx_glide_808 = find_idx("Deep 808 Sub Glide");
    let idx_phaser_pad = find_idx("Phased Analog Sweep");
    let idx_comb_harp = find_idx("Karplus Acoustic Harp");
    let idx_ring_bell = find_idx("Tubular FM Bell");

    let step4 = 60.0 / 118.0 / 2.0; // 8th note
    let total_m3 = step4 * 64.0 + 1.8;

    // Layer A: Deep 808 Sub Glide (gliding A1 -> C2 -> F1 -> G1 -> E1)
    let glide_bass = [
        (0, 14, 45.0),
        (14, 2, 48.0), // glide up to C2
        (16, 14, 41.0),
        (30, 2, 43.0), // glide up to G1
        (32, 14, 48.0),
        (46, 2, 45.0),
        (48, 14, 43.0),
        (62, 2, 40.0),
    ];
    let bass_m3: Vec<NoteEvent> = glide_bass
        .iter()
        .map(|&(st, dur, midi)| NoteEvent {
            start_s: st as f32 * step4,
            dur_s: dur as f32 * step4,
            midi,
            vel: 0.90,
        })
        .collect();
    let (m3_b_l, m3_b_r) = render_track(idx_glide_808, total_m3, &bass_m3, &[], 0.50);

    // Layer B: Phased Analog Sweep (6-stage stereo AnalogPhaser lush Am9 -> Fmaj7 -> Cmaj9 -> G6)
    let m3_chords: &[(usize, &[f32])] = &[
        (0, &[57.0, 60.0, 64.0, 67.0]),
        (16, &[53.0, 57.0, 60.0, 64.0]),
        (32, &[60.0, 64.0, 67.0, 71.0]),
        (48, &[55.0, 59.0, 62.0, 67.0]),
    ];
    let mut m3_pad_notes = Vec::new();
    for &(st, chord) in m3_chords {
        for &m in chord {
            m3_pad_notes.push(NoteEvent {
                start_s: st as f32 * step4,
                dur_s: 15.0 * step4,
                midi: m,
                vel: 0.74,
            });
        }
    }
    let (m3_p_l, m3_p_r) = render_track(idx_phaser_pad, total_m3, &m3_pad_notes, &[], 0.44);

    // Layer C: Karplus Acoustic Harp (CombFilter plucked diatonic arpeggio)
    let harp_bars: [&[f32]; 4] = [
        &[69.0, 72.0, 76.0, 79.0, 76.0, 72.0, 69.0, 76.0], // Am7
        &[65.0, 69.0, 72.0, 76.0, 72.0, 69.0, 65.0, 72.0], // Fmaj7
        &[67.0, 72.0, 76.0, 79.0, 76.0, 72.0, 67.0, 76.0], // Cmaj7
        &[67.0, 71.0, 74.0, 79.0, 74.0, 71.0, 67.0, 74.0], // G
    ];
    let mut m3_harp_notes = Vec::new();
    for s in 0..64 {
        let bar = (s / 16).min(3);
        let pat = harp_bars[bar];
        m3_harp_notes.push(NoteEvent {
            start_s: s as f32 * step4,
            dur_s: step4 * 1.25,
            midi: pat[s % pat.len()],
            vel: if s % 4 == 0 { 0.86 } else { 0.70 },
        });
    }
    let (m3_h_l, m3_h_r) = render_track(idx_comb_harp, total_m3, &m3_harp_notes, &[], 0.36);

    // Layer D: Tubular FM Bell (FM + RingMod crystalline top chimes)
    let bell_hits = [(0, 81.0), (16, 77.0), (32, 79.0), (48, 74.0), (56, 76.0)];
    let m3_bell_notes: Vec<NoteEvent> = bell_hits
        .iter()
        .map(|&(st, midi)| NoteEvent {
            start_s: st as f32 * step4,
            dur_s: 6.0 * step4,
            midi,
            vel: 0.72,
        })
        .collect();
    let (m3_bell_l, m3_bell_r) = render_track(idx_ring_bell, total_m3, &m3_bell_notes, &[], 0.30);

    let (m3_l, m3_r) = mix_and_master(&[
        (&m3_b_l, &m3_b_r),
        (&m3_p_l, &m3_p_r),
        (&m3_h_l, &m3_h_r),
        (&m3_bell_l, &m3_bell_r),
    ]);
    let (m3_rms, m3_peak) = stats(&m3_l, &m3_r);
    println!("Track 4: Milestone 3 Analog Showcase | rms={:.4} | peak={:.4}", m3_rms, m3_peak);
    write_wav(&out_dir.join("04_m3_analog_300_showcase.wav"), &m3_l, &m3_r).expect("write m3 wav");

    // =========================================================================
    // 5. Milestone 4 Granular + Shimmer + Tape + AutoPan Showcase (108 BPM, C minor)
    // =========================================================================
    let idx_tape_sub = find_idx("Tape Punch Mono Sub");
    let idx_gran_pad = find_idx("Frozen Granular Cathedral");
    let idx_tape_ep = find_idx("Warm Tape Rhodes EP");
    let idx_gran_lead = find_idx("Granular Sky Lead");

    let step5 = 60.0 / 108.0 / 2.0; // 8th note (~0.278s)
    let total_m4 = step5 * 64.0 + 2.2;

    // Layer A: Tape Punch Mono Sub (warm analog C1 -> Ab0 -> Eb1 -> G0)
    let m4_bass_seq = [
        (0, 15, 36.0),  // C2
        (16, 15, 32.0), // Ab1
        (32, 15, 39.0), // Eb2
        (48, 15, 31.0), // G1
    ];
    let m4_bass: Vec<NoteEvent> = m4_bass_seq
        .iter()
        .map(|&(st, dur, midi)| NoteEvent {
            start_s: st as f32 * step5,
            dur_s: dur as f32 * step5,
            midi,
            vel: 0.90,
        })
        .collect();
    let (m4_b_l, m4_b_r) = render_track(idx_tape_sub, total_m4, &m4_bass, &[], 0.48);

    // Layer B: Frozen Granular Cathedral (lush Cm9 -> Abmaj7 -> Ebmaj9 -> Gsus4)
    let m4_chords: &[(usize, &[f32])] = &[
        (0, &[48.0, 55.0, 58.0, 62.0, 63.0]),
        (16, &[44.0, 51.0, 55.0, 60.0]),
        (32, &[51.0, 55.0, 58.0, 62.0]),
        (48, &[43.0, 50.0, 55.0, 60.0]),
    ];
    let mut m4_pad = Vec::new();
    for &(st, ch) in m4_chords {
        for &m in ch {
            m4_pad.push(NoteEvent {
                start_s: st as f32 * step5,
                dur_s: 15.0 * step5,
                midi: m,
                vel: 0.72,
            });
        }
    }
    let (m4_p_l, m4_p_r) = render_track(idx_gran_pad, total_m4, &m4_pad, &[], 0.44);

    // Layer C: Warm Tape Rhodes EP (gentle stereo AutoPan rhythmic chord pulses)
    let ep_hits: &[(usize, &[f32])] = &[
        (4, &[60.0, 63.0, 67.0]),
        (10, &[60.0, 63.0, 67.0]),
        (20, &[56.0, 60.0, 63.0]),
        (26, &[56.0, 60.0, 63.0]),
        (36, &[58.0, 63.0, 67.0]),
        (42, &[58.0, 63.0, 67.0]),
        (52, &[55.0, 59.0, 62.0]),
        (58, &[55.0, 60.0, 62.0]),
    ];
    let mut m4_ep = Vec::new();
    for &(st, ch) in ep_hits {
        for &m in ch {
            m4_ep.push(NoteEvent {
                start_s: st as f32 * step5,
                dur_s: 4.5 * step5,
                midi: m,
                vel: 0.74,
            });
        }
    }
    let (m4_e_l, m4_e_r) = render_track(idx_tape_ep, total_m4, &m4_ep, &[], 0.34);

    // Layer D: Granular Sky Lead (warm cinematic C-minor singing melody)
    let lead_seq = [
        (16, 4, 67.0), // G4
        (20, 4, 70.0), // Bb4
        (24, 6, 72.0), // C5
        (30, 2, 70.0), // Bb4
        (32, 6, 67.0), // G4
        (38, 4, 63.0), // Eb4
        (42, 6, 65.0), // F4
        (48, 8, 67.0), // G4
        (56, 8, 72.0), // C5
    ];
    let m4_lead: Vec<NoteEvent> = lead_seq
        .iter()
        .map(|&(st, dur, midi)| NoteEvent {
            start_s: st as f32 * step5,
            dur_s: dur as f32 * step5,
            midi,
            vel: 0.84,
        })
        .collect();
    let (m4_ld_l, m4_ld_r) = render_track(idx_gran_lead, total_m4, &m4_lead, &[], 0.38);

    let (m4_l, m4_r) = mix_and_master(&[
        (&m4_b_l, &m4_b_r),
        (&m4_p_l, &m4_p_r),
        (&m4_e_l, &m4_e_r),
        (&m4_ld_l, &m4_ld_r),
    ]);
    let (m4_rms, m4_peak) = stats(&m4_l, &m4_r);
    println!("Track 5: Milestone 4 Granular & FX Showcase | rms={:.4} | peak={:.4}", m4_rms, m4_peak);
    write_wav(&out_dir.join("05_m4_granular_fx_showcase.wav"), &m4_l, &m4_r).expect("write m4 wav");

    // =========================================================================
    // 6. Milestone 5 Legends Pop/Club Showcase (124 BPM, F minor: Eldzhey + Shura + Korg M1 + Planet Funk)
    // =========================================================================
    let idx_slap_bass = find_idx("Eldzhey Slap House Bass");
    let idx_m1_organ = find_idx("Korg M1 Organ 2 (90s House)");
    let idx_one_love = find_idx("Eldzhey One Love Deep Pluck");
    let idx_shura_lead = find_idx("Shura Summer Rain Chorus Lead");
    let idx_pf_lead = find_idx("Planet Funk Chase The Sun Lead");

    let step6 = 60.0 / 124.0 / 2.0; // 8th note (~0.242s)
    let total_m5 = step6 * 64.0 + 1.8;

    // Layer A: Eldzhey Slap House Bass (punchy off-beat club bass: Fm -> Db -> Ab -> Eb)
    let mut m5_bass = Vec::new();
    let bass_roots = [41.0, 37.0, 44.0, 39.0]; // F2, Db2, Ab2, Eb2
    for bar in 0..4 {
        let root = bass_roots[bar];
        for &off in &[0usize, 3, 6, 8, 11, 14] {
            let st = bar * 16 + off;
            m5_bass.push(NoteEvent {
                start_s: st as f32 * step6,
                dur_s: step6 * 1.4,
                midi: root,
                vel: if off % 8 == 0 { 0.94 } else { 0.84 },
            });
        }
    }
    let (m5_b_l, m5_b_r) = render_track(idx_slap_bass, total_m5, &m5_bass, &[], 0.46);

    // Layer B: Korg M1 Organ 2 (90s House bouncy syncopated bass/organ stabs)
    let mut m5_org = Vec::new();
    for bar in 0..4 {
        let root = bass_roots[bar] + 12.0;
        for &off in &[2usize, 6, 10, 14] {
            let st = bar * 16 + off;
            m5_org.push(NoteEvent {
                start_s: st as f32 * step6,
                dur_s: step6 * 0.9,
                midi: root,
                vel: 0.78,
            });
        }
    }
    let (m5_o_l, m5_o_r) = render_track(idx_m1_organ, total_m5, &m5_org, &[], 0.28);

    // Layer C: Eldzhey One Love Deep Pluck (lush nocturnal Fm7 -> Dbmaj7 -> Ab -> Eb chords)
    let m5_chords: &[(usize, &[f32])] = &[
        (0, &[53.0, 56.0, 60.0, 63.0]),
        (16, &[49.0, 53.0, 56.0, 60.0]),
        (32, &[56.0, 60.0, 63.0, 68.0]),
        (48, &[51.0, 55.0, 58.0, 63.0]),
    ];
    let mut m5_plk = Vec::new();
    for &(st, ch) in m5_chords {
        for &off in &[0usize, 6, 12] {
            for &m in ch {
                m5_plk.push(NoteEvent {
                    start_s: (st + off) as f32 * step6,
                    dur_s: step6 * 3.8,
                    midi: m,
                    vel: 0.72,
                });
            }
        }
    }
    let (m5_p_l, m5_p_r) = render_track(idx_one_love, total_m5, &m5_plk, &[], 0.36);

    // Layer D: Shura Summer Rain Chorus Lead (bars 1-2) + Planet Funk Chase The Sun Lead (bars 3-4)
    let shura_mel = [
        (0, 4, 68.0), (4, 4, 72.0), (8, 6, 75.0), (14, 2, 72.0),
        (16, 4, 70.0), (20, 4, 68.0), (24, 8, 65.0),
    ];
    let m5_shura: Vec<NoteEvent> = shura_mel
        .iter()
        .map(|&(st, dur, midi)| NoteEvent {
            start_s: st as f32 * step6,
            dur_s: dur as f32 * step6,
            midi,
            vel: 0.84,
        })
        .collect();
    let (m5_s_l, m5_s_r) = render_track(idx_shura_lead, total_m5, &m5_shura, &[], 0.36);

    let pf_mel = [
        (32, 3, 72.0), (35, 3, 75.0), (38, 4, 77.0), (42, 6, 75.0),
        (48, 3, 70.0), (51, 3, 72.0), (54, 4, 75.0), (58, 6, 72.0),
    ];
    let m5_pf: Vec<NoteEvent> = pf_mel
        .iter()
        .map(|&(st, dur, midi)| NoteEvent {
            start_s: st as f32 * step6,
            dur_s: dur as f32 * step6,
            midi,
            vel: 0.84,
        })
        .collect();
    let (m5_pf_l, m5_pf_r) = render_track(idx_pf_lead, total_m5, &m5_pf, &[], 0.36);

    let (m5_l, m5_r) = mix_and_master(&[
        (&m5_b_l, &m5_b_r),
        (&m5_o_l, &m5_o_r),
        (&m5_p_l, &m5_p_r),
        (&m5_s_l, &m5_s_r),
        (&m5_pf_l, &m5_pf_r),
    ]);
    let (m5_rms, m5_peak) = stats(&m5_l, &m5_r);
    println!("Track 6: Milestone 5 Legends Pop/Club Showcase | rms={:.4} | peak={:.4}", m5_rms, m5_peak);
    write_wav(&out_dir.join("06_m5_legends_pop_club_showcase.wav"), &m5_l, &m5_r).expect("write m5 wav");
}
