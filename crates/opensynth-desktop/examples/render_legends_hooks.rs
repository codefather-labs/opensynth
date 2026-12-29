//! Render 10 Top Iconic Chorus & Hook Studio Demos (Shura, Eldzhey, The Prodigy,
//! Daft Punk, Planet Funk, 80s Synthwave, Festival EDM, Granular Cinema) directly
//! from OpenSynth's upgraded analog DSP engine + dual-ADSR 372-preset library.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use opensynth_core::voice::DesktopSynthEngine;
use opensynth_core::EngineProfile;
use opensynth_preset::factory::factory_presets;

const SR: f32 = 48_000.0;
const BLOCK: usize = 128;
const MASTER_GAIN: f32 = 0.74;

#[derive(Clone, Copy)]
struct NoteEvent {
    start_s: f32,
    dur_s: f32,
    midi: f32,
    vel: f32,
}

fn render_layer(
    preset_idx: usize,
    total_s: f32,
    notes: &[NoteEvent],
    gain: f32,
) -> (Vec<f32>, Vec<f32>) {
    let presets = factory_presets();
    let bp = presets[preset_idx].to_blueprint().expect("valid blueprint");
    let mut engine = DesktopSynthEngine::new_boxed(EngineProfile::desktop_unleashed(SR));
    engine.load_patch(&bp).expect("load patch");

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
            out_l[pos + i] = blk_l[i] * MASTER_GAIN * gain;
            out_r[pos + i] = blk_r[i] * MASTER_GAIN * gain;
        }
        pos += chunk;
    }
    (out_l, out_r)
}

/// Synthesize a tight analog 4-on-the-floor club kick + crisp offbeat hi-hat pulse
/// so synth timbres sit in an authentic dance/pop chorus groove.
fn render_club_groove(total_s: f32, bpm: f32, beats: usize, level: f32) -> (Vec<f32>, Vec<f32>) {
    let total_samples = (total_s * SR) as usize;
    let mut l = vec![0.0f32; total_samples];
    let mut r = vec![0.0f32; total_samples];
    let beat_s = 60.0 / bpm;
    let mut rng: u32 = 0x1357_9BDF;

    for b in 0..beats {
        let k_start = ((b as f32) * beat_s * SR) as usize;
        let k_len = (0.19 * SR) as usize;
        let mut phase = 0.0f32;
        for i in 0..k_len {
            let idx = k_start + i;
            if idx >= total_samples {
                break;
            }
            let t = i as f32 / SR;
            let hz = 46.0 + 115.0 * (-t * 36.0).exp();
            phase += hz / SR;
            let env = (-t * 14.0).exp();
            let click = (-t * 280.0).exp() * 0.25;
            let s = ((phase * std::f32::consts::TAU).sin() * env + click).tanh() * level;
            l[idx] += s;
            r[idx] += s;
        }

        // Crisp offbeat hi-hat
        let h_start = (((b as f32) + 0.5) * beat_s * SR) as usize;
        let h_len = (0.065 * SR) as usize;
        let mut prev = 0.0f32;
        for i in 0..h_len {
            let idx = h_start + i;
            if idx >= total_samples {
                break;
            }
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            let w = ((rng as f32) / (u32::MAX as f32)) * 2.0 - 1.0;
            let hp = w - prev * 0.85;
            prev = w;
            let t = i as f32 / SR;
            let env = (-t * 58.0).exp();
            let s = hp * env * level * 0.20;
            l[idx] += s * 0.92;
            r[idx] += s * 1.08;
        }
    }
    (l, r)
}

/// Apply tasteful 4-on-the-floor sidechain pump to bass/pad layers so the groove breathes.
fn apply_sidechain(buf: &mut [f32], bpm: f32, depth: f32) {
    let beat_samples = (60.0 / bpm) * SR;
    for (i, s) in buf.iter_mut().enumerate() {
        let phase = (i as f32 % beat_samples) / beat_samples;
        let duck = 1.0 - depth * (-phase * 7.5).exp();
        *s *= duck;
    }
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
    let fade = (0.28 * SR) as usize;
    let soft_limit = |x: f32| -> f32 {
        let a = x.abs();
        if a <= 0.80 {
            x
        } else {
            x.signum() * (0.80 + 0.16 * ((a - 0.80) / 0.16).tanh())
        }
    };
    for i in 0..len {
        let mut sl = soft_limit(mix_l[i] * 1.18);
        let mut sr = soft_limit(mix_r[i] * 1.18);
        if len > fade && i >= len - fade {
            let t = (len - i) as f32 / fade as f32;
            sl *= t;
            sr *= t;
        }
        mix_l[i] = sl;
        mix_r[i] = sr;
    }
    (mix_l, mix_r)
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

fn chord_layer(chords: &[(usize, &[f32])], step: f32, dur_steps: f32, vel: f32) -> Vec<NoteEvent> {
    let mut out = Vec::new();
    for &(st, notes) in chords {
        for &m in notes {
            out.push(NoteEvent {
                start_s: st as f32 * step,
                dur_s: dur_steps * step,
                midi: m,
                vel,
            });
        }
    }
    out
}

fn seq_notes(items: &[(usize, usize, f32)], step: f32, vel: f32) -> Vec<NoteEvent> {
    items
        .iter()
        .map(|&(st, dur, midi)| NoteEvent {
            start_s: st as f32 * step,
            dur_s: (dur as f32 * 0.88) * step,
            midi,
            vel,
        })
        .collect()
}

fn main() {
    let out_dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("top10_hooks"));
    let only_track: Option<usize> = std::env::args().nth(2).and_then(|s| s.parse().ok());
    std::fs::create_dir_all(&out_dir).expect("create out_dir");

    let presets = factory_presets();
    let find = |name: &str| -> usize {
        presets
            .iter()
            .position(|p| p.metadata.name == name)
            .unwrap_or_else(|| panic!("preset not found: {name}"))
    };

    // 1. Shura - "Отшумели летние дожди" (EXACT chorus melody & chords: 118 BPM, C minor: Fm7 - G7 - Cm)
    if only_track.is_none() || only_track == Some(1) {
        let bpm = 118.0;
        let st = 60.0 / bpm / 4.0; // 16th note grid (16 steps = 1 bar, 128 steps = 8 bars)
        let len = st * 128.0 + 1.5;
        // Funky 90s house bassline: Fm | G | Cm | Cm | Fm | G | Cm | Cm
        let bass = seq_notes(
            &[
                // Bar 1: Fm
                (0, 3, 41.0), (3, 2, 41.0), (6, 2, 44.0), (8, 3, 41.0), (12, 2, 48.0), (14, 2, 44.0),
                // Bar 2: G
                (16, 3, 43.0), (19, 2, 43.0), (22, 2, 47.0), (24, 3, 43.0), (28, 2, 50.0), (30, 2, 47.0),
                // Bar 3-4: Cm
                (32, 3, 36.0), (35, 2, 36.0), (38, 2, 43.0), (40, 3, 36.0), (44, 2, 48.0), (46, 2, 43.0),
                (48, 3, 36.0), (51, 2, 36.0), (54, 2, 39.0), (56, 3, 43.0), (60, 2, 39.0), (62, 2, 38.0),
                // Bar 5: Fm
                (64, 3, 41.0), (67, 2, 41.0), (70, 2, 44.0), (72, 3, 41.0), (76, 2, 48.0), (78, 2, 44.0),
                // Bar 6: G
                (80, 3, 43.0), (83, 2, 43.0), (86, 2, 47.0), (88, 3, 43.0), (92, 2, 50.0), (94, 2, 47.0),
                // Bar 7-8: Cm
                (96, 3, 36.0), (99, 2, 36.0), (102, 2, 43.0), (104, 3, 36.0), (108, 2, 48.0), (110, 2, 43.0),
                (112, 3, 36.0), (115, 2, 36.0), (118, 2, 39.0), (120, 4, 43.0), (124, 4, 36.0),
            ],
            st,
            0.94,
        );
        // Warm wide 90s house chords: Fm7 | G7 | Cm7 | Cm7
        let piano = chord_layer(
            &[
                (0, &[53.0, 56.0, 60.0, 63.0]), (6, &[53.0, 56.0, 60.0, 63.0]), (12, &[53.0, 56.0, 60.0, 63.0]),
                (16, &[55.0, 59.0, 62.0, 65.0]), (22, &[55.0, 59.0, 62.0, 65.0]), (28, &[55.0, 59.0, 62.0, 65.0]),
                (32, &[55.0, 60.0, 63.0, 67.0]), (38, &[55.0, 60.0, 63.0, 67.0]), (48, &[55.0, 60.0, 63.0, 67.0]),
                (64, &[53.0, 56.0, 60.0, 63.0]), (70, &[53.0, 56.0, 60.0, 63.0]), (76, &[53.0, 56.0, 60.0, 63.0]),
                (80, &[55.0, 59.0, 62.0, 65.0]), (86, &[55.0, 59.0, 62.0, 65.0]), (92, &[55.0, 59.0, 62.0, 65.0]),
                (96, &[55.0, 60.0, 63.0, 67.0]), (102, &[55.0, 60.0, 63.0, 67.0]), (112, &[55.0, 60.0, 63.0, 67.0]),
            ],
            st,
            4.5,
            0.72,
        );
        // EXACT chorus melody: "От-шу-ме-ли лет-ние дож-ди / Но ска-за-ла о-сень: зи-му жди! / Но не ста-ла о-сень зи-му ждать / Ос-та-юсь я с ва-ми зи-мо-вать!"
        let lead = seq_notes(
            &[
                // "От-шу-ме-ли лет-ни-е дож-ди" (Fm -> G)
                (0, 2, 65.0), (2, 2, 67.0), (4, 2, 68.0), (6, 2, 68.0), (8, 4, 72.0), (12, 2, 71.0), (14, 2, 68.0),
                (16, 8, 67.0),
                // "Но ска-за-ла о-сень: зи-му жди!" (G -> Cm)
                (26, 2, 67.0), (28, 2, 67.0), (30, 2, 68.0), (32, 3, 67.0), (35, 3, 65.0), (38, 2, 63.0), (40, 4, 62.0), (44, 12, 60.0),
                // "Но не ста-ла о-сень зи-му ждать" (Fm -> G)
                (64, 2, 65.0), (66, 2, 67.0), (68, 2, 68.0), (70, 2, 68.0), (72, 4, 72.0), (76, 2, 71.0), (78, 2, 68.0),
                (80, 8, 67.0),
                // "Ос-та-юсь я с ва-ми зи-мо-вать!" (G -> Cm)
                (90, 2, 67.0), (92, 2, 67.0), (94, 2, 68.0), (96, 3, 67.0), (99, 3, 65.0), (102, 2, 63.0), (104, 4, 62.0), (108, 16, 60.0),
            ],
            st,
            0.92,
        );
        let (mut b_l, mut b_r) = render_layer(find("Yamaha TX81Z Lately Bass"), len, &bass, 0.54);
        let (mut p_l, mut p_r) = render_layer(find("Korg M1 House Piano"), len, &piano, 0.34);
        let (l_l, l_r) = render_layer(find("Shura Summer Rain Chorus Lead"), len, &lead, 0.54);
        let (d_l, d_r) = render_club_groove(len, bpm, 32, 0.28);
        apply_sidechain(&mut b_l, bpm, 0.32);
        apply_sidechain(&mut b_r, bpm, 0.32);
        apply_sidechain(&mut p_l, bpm, 0.22);
        apply_sidechain(&mut p_r, bpm, 0.22);
        let (ml, mr) = mix_and_master(&[(&d_l, &d_r), (&b_l, &b_r), (&p_l, &p_r), (&l_l, &l_r)]);
        write_wav(&out_dir.join("01_shura_summer_rain_chorus.wav"), &ml, &mr).unwrap();
        println!("OK 01_shura_summer_rain_chorus");
    }

    // 2. Eldzhey & Feduk - "Розовое вино" (EXACT chorus melody & chords: 115 BPM, Eb minor / Gb major)
    if only_track.is_none() || only_track == Some(2) {
        let bpm = 115.0;
        let st = 60.0 / bpm / 4.0; // 16th note grid, 128 steps = 8 bars
        let len = st * 128.0 + 1.5;
        // Exact deep rolling club bassline: Ebm - B - Gb - Db (x2)
        let bass = seq_notes(
            &[
                (0, 3, 39.0), (3, 3, 39.0), (6, 2, 39.0), (8, 3, 39.0), (11, 3, 39.0), (14, 2, 42.0),
                (16, 3, 35.0), (19, 3, 35.0), (22, 2, 35.0), (24, 3, 35.0), (27, 3, 35.0), (30, 2, 37.0),
                (32, 3, 42.0), (35, 3, 42.0), (38, 2, 42.0), (40, 3, 42.0), (43, 3, 42.0), (46, 2, 39.0),
                (48, 3, 37.0), (51, 3, 37.0), (54, 2, 37.0), (56, 3, 37.0), (59, 3, 37.0), (62, 2, 39.0),
                (64, 3, 39.0), (67, 3, 39.0), (70, 2, 39.0), (72, 3, 39.0), (75, 3, 39.0), (78, 2, 42.0),
                (80, 3, 35.0), (83, 3, 35.0), (86, 2, 35.0), (88, 3, 35.0), (91, 3, 35.0), (94, 2, 37.0),
                (96, 3, 42.0), (99, 3, 42.0), (102, 2, 42.0), (104, 3, 42.0), (107, 3, 42.0), (110, 2, 39.0),
                (112, 3, 37.0), (115, 3, 37.0), (118, 2, 37.0), (120, 4, 37.0), (124, 4, 39.0),
            ],
            st,
            0.96,
        );
        // Lush wide nocturnal chords: Ebm7 | Bmaj7 | Gbmaj7 | Db
        let pad = chord_layer(
            &[
                (0, &[51.0, 54.0, 58.0, 61.0]), (16, &[47.0, 51.0, 54.0, 58.0]),
                (32, &[54.0, 58.0, 61.0, 65.0]), (48, &[49.0, 53.0, 56.0, 61.0]),
                (64, &[51.0, 54.0, 58.0, 61.0]), (80, &[47.0, 51.0, 54.0, 58.0]),
                (96, &[54.0, 58.0, 61.0, 65.0]), (112, &[49.0, 53.0, 56.0, 61.0]),
            ],
            st,
            15.0,
            0.70,
        );
        // EXACT chorus melody: "Здесь так красиво, я перестаю дышать / И звуки на минимум, чтобы не мешать / Эти облака, фиолетовая вата / Магия цветов со льдом в наших стаканах"
        let hook = seq_notes(
            &[
                // "Здесь так кра-си-во, я пе-ре-ста-ю ды-шать"
                (0, 2, 66.0), (2, 2, 66.0), (4, 2, 65.0), (6, 2, 63.0), (8, 4, 61.0),
                (14, 2, 63.0), (16, 2, 63.0), (18, 2, 63.0), (20, 2, 65.0), (22, 2, 66.0), (24, 2, 65.0), (26, 6, 63.0),
                // "И зву-ки на ми-ни-мум, что-бы не ме-шать"
                (32, 2, 66.0), (34, 2, 66.0), (36, 2, 65.0), (38, 2, 63.0), (40, 4, 61.0),
                (46, 2, 63.0), (48, 2, 65.0), (50, 2, 66.0), (52, 2, 65.0), (54, 8, 63.0),
                // "Э-ти об-ла-ка, фи-о-ле-то-ва-я ва-та"
                (64, 2, 70.0), (66, 2, 70.0), (68, 2, 68.0), (70, 2, 66.0), (72, 4, 65.0),
                (78, 2, 66.0), (80, 2, 66.0), (82, 2, 65.0), (84, 2, 63.0), (86, 2, 61.0), (88, 6, 63.0),
                // "Ма-ги-я цве-тов со льдом в на-ших ста-ка-нах"
                (96, 2, 70.0), (98, 2, 70.0), (100, 2, 68.0), (102, 2, 66.0), (104, 4, 65.0),
                (110, 2, 66.0), (112, 2, 65.0), (114, 2, 63.0), (116, 2, 61.0), (118, 10, 63.0),
            ],
            st,
            0.94,
        );
        let (mut b_l, mut b_r) = render_layer(find("Eldzhey Slap House Bass"), len, &bass, 0.58);
        let (mut p_l, mut p_r) = render_layer(find("Sayonara Granular Pad"), len, &pad, 0.34);
        let (h_l, h_r) = render_layer(find("Eldzhey Rose Wine Synth Hook"), len, &hook, 0.56);
        let (d_l, d_r) = render_club_groove(len, bpm, 32, 0.30);
        apply_sidechain(&mut b_l, bpm, 0.44);
        apply_sidechain(&mut b_r, bpm, 0.44);
        apply_sidechain(&mut p_l, bpm, 0.38);
        apply_sidechain(&mut p_r, bpm, 0.38);
        let (ml, mr) = mix_and_master(&[(&d_l, &d_r), (&b_l, &b_r), (&p_l, &p_r), (&h_l, &h_r)]);
        write_wav(&out_dir.join("02_eldzhey_rose_wine_chorus.wav"), &ml, &mr).unwrap();
        println!("OK 02_eldzhey_rose_wine_chorus");
    }

    // 3. Eldzhey - "One Love" (Reference-matched: 120 BPM, F# minor G-House / Slap Drop, 58% sub!)
    if only_track.is_none() || only_track == Some(3) {
        let bpm = 120.0;
        let st = 60.0 / bpm / 4.0;
        let len = st * 64.0 + 1.0;
        // Heavy syncopated G-House / Brazilian bass drop from 00:05-00:21 of ref_audio/03_one_love.wav
        let bass = seq_notes(
            &[
                (0, 3, 30.0), (3, 2, 30.0), (6, 2, 33.0), (8, 3, 30.0), (11, 2, 30.0), (14, 2, 35.0),
                (16, 3, 30.0), (19, 2, 30.0), (22, 2, 33.0), (24, 3, 30.0), (27, 2, 37.0), (30, 2, 35.0),
                (32, 3, 33.0), (35, 2, 33.0), (38, 2, 35.0), (40, 3, 33.0), (43, 2, 30.0), (46, 2, 33.0),
                (48, 3, 35.0), (51, 2, 35.0), (54, 2, 33.0), (56, 4, 32.0), (60, 4, 30.0),
            ],
            st,
            0.98,
        );
        // Punchy staccato dark club pluck doubling the drop rhythm an octave up
        let plk = seq_notes(
            &[
                (0, 2, 54.0), (3, 2, 54.0), (6, 2, 57.0), (8, 2, 54.0), (12, 2, 59.0), (14, 2, 57.0),
                (16, 2, 54.0), (19, 2, 54.0), (22, 2, 57.0), (24, 2, 54.0), (28, 2, 61.0), (30, 2, 59.0),
                (32, 2, 57.0), (35, 2, 57.0), (38, 2, 59.0), (40, 2, 57.0), (44, 2, 54.0), (46, 2, 57.0),
                (48, 2, 59.0), (51, 2, 59.0), (54, 2, 57.0), (56, 3, 56.0), (60, 3, 54.0),
            ],
            st,
            0.92,
        );
        // Chopped atmospheric vocal-formant response stabs
        let vocal = seq_notes(
            &[
                (4, 3, 66.0), (10, 3, 69.0), (20, 3, 66.0), (26, 4, 71.0),
                (36, 3, 69.0), (42, 3, 66.0), (52, 4, 68.0), (58, 4, 66.0),
            ],
            st,
            0.84,
        );
        let (mut b_l, mut b_r) = render_layer(find("Imanbek Deep Sub Bounce"), len, &bass, 0.68);
        let (mut p_l, mut p_r) = render_layer(find("Eldzhey One Love Deep Pluck"), len, &plk, 0.50);
        let (v_l, v_r) = render_layer(find("Pop Vocal Formant Lead"), len, &vocal, 0.34);
        let (d_l, d_r) = render_club_groove(len, bpm, 16, 0.38);
        apply_sidechain(&mut b_l, bpm, 0.48);
        apply_sidechain(&mut b_r, bpm, 0.48);
        apply_sidechain(&mut p_l, bpm, 0.36);
        apply_sidechain(&mut p_r, bpm, 0.36);
        let (ml, mr) = mix_and_master(&[(&d_l, &d_r), (&b_l, &b_r), (&p_l, &p_r), (&v_l, &v_r)]);
        write_wav(&out_dir.join("03_eldzhey_one_love_chorus.wav"), &ml, &mr).unwrap();
        println!("OK 03_eldzhey_one_love_chorus");
    }

    // 4. The Prodigy - "Smack My Bitch Up / Breathe" Acid Rave Riff (136 BPM, E minor)
    if only_track.is_none() || only_track == Some(4) {
        let bpm = 136.0;
        let st = 60.0 / bpm / 4.0;
        let len = st * 64.0 + 1.0;
        let sub = seq_notes(
            &[
                (0, 12, 40.0), (12, 4, 43.0), (16, 12, 40.0), (28, 4, 38.0),
                (32, 12, 40.0), (44, 4, 43.0), (48, 8, 45.0), (56, 8, 43.0),
            ],
            st,
            0.95,
        );
        // Classic aggressive 16th-note Prodigy acid bassline riff in E minor
        let acid = seq_notes(
            &[
                (0, 3, 52.0), (3, 3, 52.0), (6, 2, 55.0), (8, 2, 52.0), (10, 3, 58.0), (13, 3, 57.0),
                (16, 3, 52.0), (19, 3, 52.0), (22, 2, 55.0), (24, 2, 52.0), (26, 3, 50.0), (29, 3, 55.0),
                (32, 3, 52.0), (35, 3, 52.0), (38, 2, 55.0), (40, 2, 52.0), (42, 3, 59.0), (45, 3, 57.0),
                (48, 3, 55.0), (51, 3, 57.0), (54, 2, 55.0), (56, 4, 52.0), (60, 4, 50.0),
            ],
            st,
            0.92,
        );
        let stabs = chord_layer(
            &[
                (0, &[64.0, 67.0, 71.0]), (14, &[64.0, 67.0, 71.0]),
                (32, &[64.0, 67.0, 71.0]), (46, &[62.0, 66.0, 69.0]),
            ],
            st,
            3.0,
            0.84,
        );
        let (s_l, s_r) = render_layer(find("Prodigy Breathe Sub & Hook"), len, &sub, 0.44);
        let (a_l, a_r) = render_layer(find("Prodigy Smack My Bitch Up Acid"), len, &acid, 0.46);
        let (st_l, st_r) = render_layer(find("Prodigy Out Of Space Rave Stab"), len, &stabs, 0.34);
        let (d_l, d_r) = render_club_groove(len, bpm, 16, 0.30);
        let (ml, mr) = mix_and_master(&[(&d_l, &d_r), (&s_l, &s_r), (&a_l, &a_r), (&st_l, &st_r)]);
        write_wav(&out_dir.join("04_prodigy_smack_acid_hook.wav"), &ml, &mr).unwrap();
        println!("OK 04_prodigy_smack_acid_hook");
    }

    // 5. The Prodigy - "Firestarter" Raw Acid Screech (142 BPM, F# minor)
    if only_track.is_none() || only_track == Some(5) {
        let bpm = 142.0;
        let st = 60.0 / bpm / 4.0;
        let len = st * 64.0 + 1.0;
        let bass = seq_notes(
            &[
                (0, 8, 42.0), (8, 8, 42.0), (16, 8, 45.0), (24, 8, 44.0),
                (32, 8, 42.0), (40, 8, 42.0), (48, 8, 47.0), (56, 8, 45.0),
            ],
            st,
            0.95,
        );
        let screech = seq_notes(
            &[
                (0, 3, 66.0), (3, 3, 66.0), (6, 2, 69.0), (8, 4, 66.0), (12, 4, 72.0),
                (16, 3, 71.0), (19, 3, 69.0), (22, 2, 66.0), (24, 8, 69.0),
                (32, 3, 66.0), (35, 3, 66.0), (38, 2, 69.0), (40, 4, 71.0), (44, 4, 72.0),
                (48, 4, 73.0), (52, 4, 71.0), (56, 8, 69.0),
            ],
            st,
            0.88,
        );
        let (b_l, b_r) = render_layer(find("Phonk Glide 808 Sub"), len, &bass, 0.48);
        let (sc_l, sc_r) = render_layer(find("Prodigy Firestarter Screech"), len, &screech, 0.46);
        let (d_l, d_r) = render_club_groove(len, bpm, 16, 0.30);
        let (ml, mr) = mix_and_master(&[(&d_l, &d_r), (&b_l, &b_r), (&sc_l, &sc_r)]);
        write_wav(&out_dir.join("05_prodigy_firestarter_rave.wav"), &ml, &mr).unwrap();
        println!("OK 05_prodigy_firestarter_rave");
    }

    // 6. Daft Punk - French House ("Around The World / Voyager / Veridis Quo", 121 BPM, A minor)
    if only_track.is_none() || only_track == Some(6) {
        let bpm = 121.0;
        let st = 60.0 / bpm / 4.0;
        let len = st * 64.0 + 1.2;
        // Funky French-house octave-jumping bassline
        let bass = seq_notes(
            &[
                (0, 2, 45.0), (2, 2, 48.0), (4, 2, 50.0), (6, 2, 52.0), (8, 2, 55.0), (10, 2, 52.0), (12, 2, 50.0), (14, 2, 48.0),
                (16, 2, 43.0), (18, 2, 47.0), (20, 2, 50.0), (22, 2, 55.0), (24, 2, 50.0), (26, 2, 47.0), (28, 2, 43.0), (30, 2, 45.0),
                (32, 2, 41.0), (34, 2, 45.0), (36, 2, 48.0), (38, 2, 53.0), (40, 2, 48.0), (42, 2, 45.0), (44, 2, 41.0), (46, 2, 43.0),
                (48, 2, 40.0), (50, 2, 43.0), (52, 2, 47.0), (54, 2, 52.0), (56, 2, 50.0), (58, 2, 48.0), (60, 2, 47.0), (62, 2, 43.0),
            ],
            st,
            0.92,
        );
        let org = chord_layer(
            &[
                (0, &[57.0, 60.0, 64.0]), (16, &[55.0, 59.0, 62.0]),
                (32, &[53.0, 57.0, 60.0]), (48, &[52.0, 55.0, 59.0]),
            ],
            st,
            14.5,
            0.70,
        );
        let lead = seq_notes(
            &[
                (0, 3, 72.0), (3, 3, 76.0), (6, 2, 74.0), (8, 4, 72.0), (12, 4, 69.0),
                (16, 3, 71.0), (19, 3, 74.0), (22, 2, 72.0), (24, 8, 71.0),
                (32, 3, 69.0), (35, 3, 72.0), (38, 2, 74.0), (40, 4, 76.0), (44, 4, 72.0),
                (48, 4, 71.0), (52, 4, 67.0), (56, 8, 69.0),
            ],
            st,
            0.84,
        );
        let (mut b_l, mut b_r) = render_layer(find("Daft Punk Voyager French Bass"), len, &bass, 0.46);
        let (mut o_l, mut o_r) = render_layer(find("Daft Punk Veridis Quo Organ"), len, &org, 0.32);
        let (l_l, l_r) = render_layer(find("Daft Punk Harder Better Lead"), len, &lead, 0.42);
        let (d_l, d_r) = render_club_groove(len, bpm, 16, 0.28);
        apply_sidechain(&mut b_l, bpm, 0.35);
        apply_sidechain(&mut b_r, bpm, 0.35);
        apply_sidechain(&mut o_l, bpm, 0.35);
        apply_sidechain(&mut o_r, bpm, 0.35);
        let (ml, mr) = mix_and_master(&[(&d_l, &d_r), (&b_l, &b_r), (&o_l, &o_r), (&l_l, &l_r)]);
        write_wav(&out_dir.join("06_daft_punk_french_house.wav"), &ml, &mr).unwrap();
        println!("OK 06_daft_punk_french_house");
    }

    // 7. Planet Funk - "Chase The Sun" Electro-House Hook (128 BPM, E minor)
    if only_track.is_none() || only_track == Some(7) {
        let bpm = 128.0;
        let st = 60.0 / bpm / 4.0;
        let len = st * 64.0 + 1.2;
        let bass = seq_notes(
            &[
                (0, 3, 40.0), (3, 3, 40.0), (6, 2, 40.0), (8, 3, 40.0), (11, 3, 40.0), (14, 2, 43.0),
                (16, 3, 36.0), (19, 3, 36.0), (22, 2, 36.0), (24, 3, 36.0), (27, 3, 36.0), (30, 2, 38.0),
                (32, 3, 43.0), (35, 3, 43.0), (38, 2, 43.0), (40, 3, 43.0), (43, 3, 43.0), (46, 2, 45.0),
                (48, 3, 38.0), (51, 3, 38.0), (54, 2, 38.0), (56, 3, 38.0), (59, 3, 38.0), (62, 2, 35.0),
            ],
            st,
            0.94,
        );
        let chords = chord_layer(
            &[
                (0, &[52.0, 55.0, 59.0]), (16, &[48.0, 52.0, 55.0]),
                (32, &[55.0, 59.0, 62.0]), (48, &[50.0, 54.0, 57.0]),
            ],
            st,
            14.0,
            0.68,
        );
        // Iconic hypnotic "Chase The Sun" lead riff
        let lead = seq_notes(
            &[
                (0, 4, 76.0), (4, 2, 79.0), (6, 2, 78.0), (8, 4, 76.0), (12, 4, 71.0),
                (16, 4, 74.0), (20, 2, 76.0), (22, 2, 74.0), (24, 8, 72.0),
                (32, 4, 76.0), (36, 2, 79.0), (38, 2, 78.0), (40, 4, 76.0), (44, 4, 79.0),
                (48, 4, 78.0), (52, 4, 74.0), (56, 8, 71.0),
            ],
            st,
            0.88,
        );
        let (mut b_l, mut b_r) = render_layer(find("Planet Funk Inside People Bass"), len, &bass, 0.48);
        let (mut c_l, mut c_r) = render_layer(find("Club Night Sidechain Saw"), len, &chords, 0.30);
        let (l_l, l_r) = render_layer(find("Planet Funk Chase The Sun Lead"), len, &lead, 0.46);
        let (d_l, d_r) = render_club_groove(len, bpm, 16, 0.28);
        apply_sidechain(&mut b_l, bpm, 0.40);
        apply_sidechain(&mut b_r, bpm, 0.40);
        apply_sidechain(&mut c_l, bpm, 0.42);
        apply_sidechain(&mut c_r, bpm, 0.42);
        let (ml, mr) = mix_and_master(&[(&d_l, &d_r), (&b_l, &b_r), (&c_l, &c_r), (&l_l, &l_r)]);
        write_wav(&out_dir.join("07_planet_funk_chase_the_sun.wav"), &ml, &mr).unwrap();
        println!("OK 07_planet_funk_chase_the_sun");
    }

    // 8. The Weeknd - "Blinding Lights" 80s Juno Chorus (171 BPM, F minor)
    if only_track.is_none() || only_track == Some(8) {
        let bpm = 171.0;
        let st = 60.0 / bpm / 2.0; // 8th notes at 171 BPM
        let len = st * 64.0 + 1.2;
        let bass = seq_notes(
            &[
                (0, 2, 41.0), (2, 2, 41.0), (4, 2, 41.0), (6, 2, 41.0), (8, 2, 41.0), (10, 2, 41.0), (12, 2, 41.0), (14, 2, 41.0),
                (16, 2, 36.0), (18, 2, 36.0), (20, 2, 36.0), (22, 2, 36.0), (24, 2, 36.0), (26, 2, 36.0), (28, 2, 36.0), (30, 2, 36.0),
                (32, 2, 39.0), (34, 2, 39.0), (36, 2, 39.0), (38, 2, 39.0), (40, 2, 39.0), (42, 2, 39.0), (44, 2, 39.0), (46, 2, 39.0),
                (48, 2, 34.0), (50, 2, 34.0), (52, 2, 34.0), (54, 2, 34.0), (56, 2, 36.0), (58, 2, 36.0), (60, 2, 36.0), (62, 2, 36.0),
            ],
            st,
            0.90,
        );
        let brass = chord_layer(
            &[
                (0, &[53.0, 56.0, 60.0]), (16, &[48.0, 51.0, 55.0]),
                (32, &[51.0, 55.0, 58.0]), (48, &[46.0, 50.0, 53.0]),
            ],
            st,
            14.5,
            0.68,
        );
        // Unmistakable "Blinding Lights" Juno synth riff: F5 - F5 Eb5 F5 G5 C5 Eb5 ...
        let lead = seq_notes(
            &[
                (0, 6, 77.0), (6, 4, 77.0), (10, 2, 75.0), (12, 2, 77.0), (14, 2, 79.0),
                (16, 6, 72.0), (22, 6, 75.0), (28, 4, 77.0),
                (32, 6, 75.0), (38, 4, 77.0), (42, 2, 75.0), (44, 2, 72.0), (46, 2, 70.0),
                (48, 8, 72.0), (56, 8, 70.0),
            ],
            st,
            0.88,
        );
        let (b_l, b_r) = render_layer(find("Kavinsky Nightcall Bass"), len, &bass, 0.44);
        let (br_l, br_r) = render_layer(find("OB-Xa Jump Poly Brass"), len, &brass, 0.30);
        let (l_l, l_r) = render_layer(find("Blinding Lights Juno Lead"), len, &lead, 0.48);
        let (d_l, d_r) = render_club_groove(len, bpm, 32, 0.24);
        let (ml, mr) = mix_and_master(&[(&d_l, &d_r), (&b_l, &b_r), (&br_l, &br_r), (&l_l, &l_r)]);
        write_wav(&out_dir.join("08_blinding_lights_80s_chorus.wav"), &ml, &mr).unwrap();
        println!("OK 08_blinding_lights_80s_chorus");
    }

    // 9. Festival Progressive EDM ("Avicii Levels / Deadmau5 Strobe", 126 BPM, C# minor)
    if only_track.is_none() || only_track == Some(9) {
        let bpm = 126.0;
        let st = 60.0 / bpm / 4.0;
        let len = st * 64.0 + 1.2;
        let sub = seq_notes(
            &[(0, 16, 37.0), (16, 16, 40.0), (32, 16, 35.0), (48, 16, 33.0)],
            st,
            0.90,
        );
        let plk = chord_layer(
            &[
                (0, &[49.0, 52.0, 56.0]), (6, &[49.0, 52.0, 56.0]), (12, &[49.0, 52.0, 56.0]),
                (16, &[52.0, 56.0, 59.0]), (22, &[52.0, 56.0, 59.0]), (28, &[52.0, 56.0, 59.0]),
                (32, &[47.0, 51.0, 54.0]), (38, &[47.0, 51.0, 54.0]), (44, &[47.0, 51.0, 54.0]),
                (48, &[45.0, 49.0, 52.0]), (54, &[45.0, 49.0, 52.0]), (60, &[45.0, 49.0, 52.0]),
            ],
            st,
            4.0,
            0.76,
        );
        // Classic euphoric festival supersaw riff
        let lead = seq_notes(
            &[
                (0, 3, 73.0), (3, 3, 73.0), (6, 2, 71.0), (8, 4, 73.0), (12, 4, 76.0),
                (16, 3, 75.0), (19, 3, 73.0), (22, 2, 71.0), (24, 8, 68.0),
                (32, 3, 71.0), (35, 3, 73.0), (38, 2, 75.0), (40, 4, 76.0), (44, 4, 75.0),
                (48, 4, 73.0), (52, 4, 71.0), (56, 8, 68.0),
            ],
            st,
            0.86,
        );
        let (mut b_l, mut b_r) = render_layer(find("Tape Punch Mono Sub"), len, &sub, 0.44);
        let (mut p_l, mut p_r) = render_layer(find("Deadmau5 Strobe Pluck"), len, &plk, 0.36);
        let (l_l, l_r) = render_layer(find("Avicii Festival Supersaw"), len, &lead, 0.46);
        let (d_l, d_r) = render_club_groove(len, bpm, 16, 0.28);
        apply_sidechain(&mut b_l, bpm, 0.42);
        apply_sidechain(&mut b_r, bpm, 0.42);
        apply_sidechain(&mut p_l, bpm, 0.35);
        apply_sidechain(&mut p_r, bpm, 0.35);
        let (ml, mr) = mix_and_master(&[(&d_l, &d_r), (&b_l, &b_r), (&p_l, &p_r), (&l_l, &l_r)]);
        write_wav(&out_dir.join("09_deadmau5_avicii_festival.wav"), &ml, &mr).unwrap();
        println!("OK 09_deadmau5_avicii_festival");
    }

    // 10. Hans Zimmer + Flume + Porter Granular Cinema Chorus (105 BPM, C minor)
    if only_track.is_none() || only_track == Some(10) {
        let st = 60.0 / 105.0 / 2.0;
        let len = st * 32.0 + 1.8;
        let braaam = seq_notes(
            &[(0, 8, 36.0), (8, 8, 32.0), (16, 8, 39.0), (24, 8, 31.0)],
            st,
            0.94,
        );
        let flume = chord_layer(
            &[
                (0, &[48.0, 55.0, 58.0, 63.0]),
                (8, &[44.0, 51.0, 55.0, 60.0]),
                (16, &[51.0, 55.0, 58.0, 62.0]),
                (24, &[43.0, 50.0, 55.0, 60.0]),
            ],
            st,
            7.4,
            0.76,
        );
        let bell = seq_notes(
            &[
                (0, 4, 72.0), (4, 4, 75.0), (8, 8, 79.0),
                (16, 4, 74.0), (20, 4, 75.0), (24, 8, 72.0),
            ],
            st,
            0.80,
        );
        let (b_l, b_r) = render_layer(find("Hans Zimmer Cinema Braaam"), len, &braaam, 0.46);
        let (f_l, f_r) = render_layer(find("Flume Granular Future Chord"), len, &flume, 0.44);
        let (p_l, p_r) = render_layer(find("Porter Shimmer Bell Pad"), len, &bell, 0.36);
        let (ml, mr) = mix_and_master(&[(&b_l, &b_r), (&f_l, &f_r), (&p_l, &p_r)]);
        write_wav(&out_dir.join("10_zimmer_flume_granular_cinema.wav"), &ml, &mr).unwrap();
        println!("OK 10_zimmer_flume_granular_cinema");
    }
}
