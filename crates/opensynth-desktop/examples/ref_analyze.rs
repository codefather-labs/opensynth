//! Native Rust Reference-vs-OpenSynth Spectral & Timbral A/B Analyzer.
//! Usage:
//!   ref_analyze <wav_path>                    -> prints 8-band spectrum, RMS, Crest, M/S Stereo Width, Centroid
//!   ref_analyze <ref_wav> <synth_wav>         -> prints both profiles + Cosine Spectral Similarity & Delta dB

use std::env;
use std::f32::consts::TAU;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

struct AudioStats {
    sample_rate: f32,
    duration_s: f32,
    rms_db: f32,
    peak_db: f32,
    crest_db: f32,
    stereo_width: f32, // side_rms / (mid_rms + 1e-6)
    bands_pct: [f32; 8],
    centroid_hz: f32,
}

const BAND_NAMES: [&str; 8] = [
    "Sub(30-80)",
    "Bass(80-200)",
    "LoMid(200-500)",
    "Mid(500-1.5k)",
    "HiMid(1.5-4k)",
    "Pres(4-8k)",
    "Bril(8-12k)",
    "Air(12-18k)",
];

const BAND_EDGES: [f32; 9] = [
    30.0, 80.0, 200.0, 500.0, 1500.0, 4000.0, 8000.0, 12000.0, 18000.0,
];

fn read_wav_stereo(path: &Path) -> Result<(f32, Vec<f32>, Vec<f32>), String> {
    let mut f = BufReader::new(File::open(path).map_err(|e| e.to_string())?);
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("Not a valid RIFF WAVE file".into());
    }
    let mut pos = 12usize;
    let mut sr = 48_000.0f32;
    let mut channels = 2u16;
    let mut bits = 16u16;
    let mut data_slice: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().unwrap()) as usize;
        let body_start = pos + 8;
        let body_end = (body_start + size).min(bytes.len());
        if id == b"fmt " && size >= 16 {
            channels = u16::from_le_bytes(bytes[body_start + 2..body_start + 4].try_into().unwrap());
            sr = u32::from_le_bytes(bytes[body_start + 4..body_start + 8].try_into().unwrap()) as f32;
            bits = u16::from_le_bytes(bytes[body_start + 14..body_start + 16].try_into().unwrap());
        } else if id == b"data" {
            data_slice = Some(&bytes[body_start..body_end]);
            break;
        }
        pos = body_start + size + (size & 1);
    }

    let data = data_slice.ok_or("No data chunk in WAV")?;
    if bits != 16 {
        return Err(format!("Expected 16-bit PCM WAV, got {bits}-bit"));
    }
    let frame_bytes = (channels as usize) * 2;
    let frames = data.len() / frame_bytes;
    let mut l = Vec::with_capacity(frames);
    let mut r = Vec::with_capacity(frames);
    for i in 0..frames {
        let base = i * frame_bytes;
        let sl = i16::from_le_bytes([data[base], data[base + 1]]) as f32 / 32768.0;
        let sr_s = if channels >= 2 {
            i16::from_le_bytes([data[base + 2], data[base + 3]]) as f32 / 32768.0
        } else {
            sl
        };
        l.push(sl);
        r.push(sr_s);
    }
    Ok((sr, l, r))
}

/// Simple radix-2 Cooley-Tukey FFT on power-of-two real-valued frame.
fn fft_mag_sq(frame: &[f32]) -> Vec<f32> {
    let n = frame.len();
    let mut re = vec![0.0f32; n];
    let mut im = vec![0.0f32; n];
    for i in 0..n {
        let win = 0.5 - 0.5 * (TAU * i as f32 / n as f32).cos();
        re[i] = frame[i] * win;
    }

    // Bit-reversal permutation
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    let mut len = 2usize;
    while len <= n {
        let ang = -TAU / len as f32;
        let wlen_re = ang.cos();
        let wlen_im = ang.sin();
        let mut i = 0usize;
        while i < n {
            let mut w_re = 1.0f32;
            let mut w_im = 0.0f32;
            for k in 0..(len / 2) {
                let u_re = re[i + k];
                let u_im = im[i + k];
                let v_re = re[i + k + len / 2] * w_re - im[i + k + len / 2] * w_im;
                let v_im = re[i + k + len / 2] * w_im + im[i + k + len / 2] * w_re;
                re[i + k] = u_re + v_re;
                im[i + k] = u_im + v_im;
                re[i + k + len / 2] = u_re - v_re;
                im[i + k + len / 2] = u_im - v_im;
                let next_re = w_re * wlen_re - w_im * wlen_im;
                let next_im = w_re * wlen_im + w_im * wlen_re;
                w_re = next_re;
                w_im = next_im;
            }
            i += len;
        }
        len <<= 1;
    }

    let half = n / 2;
    let mut mag_sq = vec![0.0f32; half];
    for k in 0..half {
        mag_sq[k] = re[k] * re[k] + im[k] * im[k];
    }
    mag_sq
}

fn analyze(path: &Path) -> Result<AudioStats, String> {
    let (sr, l, r) = read_wav_stereo(path)?;
    let n = l.len();
    if n < 2048 {
        return Err("Audio too short".into());
    }
    let mut sum_sq = 0.0f64;
    let mut mid_sq = 0.0f64;
    let mut side_sq = 0.0f64;
    let mut peak = 0.0f32;
    let mut mono = Vec::with_capacity(n);
    for i in 0..n {
        let m = 0.5 * (l[i] + r[i]);
        let s = 0.5 * (l[i] - r[i]);
        mono.push(m);
        sum_sq += 0.5 * ((l[i] * l[i] + r[i] * r[i]) as f64);
        mid_sq += (m * m) as f64;
        side_sq += (s * s) as f64;
        peak = peak.max(l[i].abs()).max(r[i].abs());
    }
    let rms = (sum_sq / n as f64).sqrt().max(1e-9) as f32;
    let rms_db = 20.0 * rms.log10();
    let peak_db = 20.0 * peak.max(1e-9).log10();
    let crest_db = peak_db - rms_db;
    let stereo_width = ((side_sq / n as f64).sqrt() / ((mid_sq / n as f64).sqrt() + 1e-9)) as f32;

    let fft_n = 2048usize;
    let hop = 2048usize;
    let mut bands = [0.0f64; 8];
    let mut weighted_hz = 0.0f64;
    let mut total_mag = 0.0f64;

    let mut pos = 0usize;
    while pos + fft_n <= n {
        let msq = fft_mag_sq(&mono[pos..pos + fft_n]);
        for (k, &e) in msq.iter().enumerate() {
            let hz = (k as f32) * sr / (fft_n as f32);
            let mag = (e as f64).sqrt();
            if hz >= 30.0 && hz <= 18_000.0 {
                weighted_hz += (hz as f64) * mag;
                total_mag += mag;
                for b in 0..8 {
                    if hz >= BAND_EDGES[b] && hz < BAND_EDGES[b + 1] {
                        bands[b] += e as f64;
                        break;
                    }
                }
            }
        }
        pos += hop;
    }

    let total_e: f64 = bands.iter().sum::<f64>().max(1e-12);
    let mut bands_pct = [0.0f32; 8];
    for b in 0..8 {
        bands_pct[b] = ((bands[b] / total_e) * 100.0) as f32;
    }

    Ok(AudioStats {
        sample_rate: sr,
        duration_s: n as f32 / sr,
        rms_db,
        peak_db,
        crest_db,
        stereo_width,
        bands_pct,
        centroid_hz: (weighted_hz / total_mag.max(1e-12)) as f32,
    })
}

fn cosine_sim(a: &[f32; 8], b: &[f32; 8]) -> f32 {
    let mut dot = 0.0f32;
    let mut na = 0.0f32;
    let mut nb = 0.0f32;
    for i in 0..8 {
        // Log-compressed energy for perceptual balance across sub..air
        let xa = (a[i] + 0.5).ln();
        let xb = (b[i] + 0.5).ln();
        dot += xa * xb;
        na += xa * xa;
        nb += xb * xb;
    }
    dot / (na.sqrt() * nb.sqrt()).max(1e-9)
}

fn print_stats(label: &str, s: &AudioStats) {
    println!(
        "[{label}] sr={:.0}Hz dur={:.1}s RMS={:.1}dB Peak={:.1}dB Crest={:.1}dB Width={:.2} Centroid={:.0}Hz",
        s.sample_rate, s.duration_s, s.rms_db, s.peak_db, s.crest_db, s.stereo_width, s.centroid_hz
    );
    print!("  Bands(%): ");
    for i in 0..8 {
        print!("{}={:.1}% ", BAND_NAMES[i], s.bands_pct[i]);
    }
    println!();
}

fn midi_to_name(m: i32) -> String {
    const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    let oct = (m / 12) - 1;
    let idx = ((m % 12) + 12) % 12;
    format!("{}{}", NAMES[idx as usize], oct)
}

fn trace_bass_notes(path: &Path) {
    let (sr, l, r) = read_wav_stereo(path).expect("read wav");
    let mono: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| 0.5 * (a + b)).collect();
    let fft_n = 8192usize;
    let hop = (sr * 0.05) as usize; // 50 ms
    let min_bin = ((45.0 * fft_n as f32) / sr).floor() as usize;
    let max_bin = ((450.0 * fft_n as f32) / sr).ceil() as usize;
    let mut pos = 0usize;
    while pos + fft_n <= mono.len() {
        let t = pos as f32 / sr;
        let mag = fft_mag_sq(&mono[pos..pos + fft_n]);
        let mut best_k = min_bin;
        let mut best_v = 0.0f32;
        let mut band_sum = 0.0f32;
        for k in min_bin..=max_bin.min(mag.len() - 2) {
            band_sum += mag[k];
            if mag[k] > best_v {
                best_v = mag[k];
                best_k = k;
            }
        }
        let rms = (band_sum.sqrt()) / (fft_n as f32);
        let freq = best_k as f32 * sr / fft_n as f32;
        let midi = (69.0 + 12.0 * (freq / 440.0).log2()).round() as i32;
        if rms > 0.004 {
            println!("{:5.2}s | {:6.1} Hz | MIDI {:2} ({:>3}) | lvl={:.4}", t, freq, midi, midi_to_name(midi), rms);
        }
        pos += hop;
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: ref_analyze <wav_a> [wav_b | --notes]");
        std::process::exit(1);
    }
    if args.len() >= 3 && args[2] == "--notes" {
        trace_bass_notes(Path::new(&args[1]));
        return;
    }
    let a = analyze(Path::new(&args[1])).expect("analyze wav_a");
    print_stats("REF", &a);
    if args.len() >= 3 {
        let b = analyze(Path::new(&args[2])).expect("analyze wav_b");
        print_stats("SYN", &b);
        let sim = cosine_sim(&a.bands_pct, &b.bands_pct);
        println!(
            "A/B Spectral Similarity = {:.4} | Width delta = {:+.2} | Centroid delta = {:+.0}Hz",
            sim,
            b.stereo_width - a.stereo_width,
            b.centroid_hz - a.centroid_hz
        );
    }
}
