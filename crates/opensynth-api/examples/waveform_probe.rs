//! Debug waveform probe: plays a single clean note (A2 = 110 Hz) through
//! AnalogOsc -> MoogLadderFilter -> OverdriveWavefolder -> OutputSink at quiet safe volume (0.22),
//! sweeps real knobs across 4 states, saves a quiet stereo WAV preview and dumps waveform samples
//! for visual inspection.

use std::fs;
use std::path::Path;

use opensynth_api::{CommandProcessor, GraphCommand};
use opensynth_core::EngineProfile;
use serde::Serialize;

#[derive(Serialize)]
struct PanelData {
    title: String,
    rms: f32,
    peak: f32,
    samples: Vec<f32>,
}

fn capture_window(proc: &mut CommandProcessor, midi_note: f32) -> (Vec<u8>, f32, f32, Vec<f32>) {
    let (wav, stats) = proc.render_preview_wav(midi_note, 0.25);
    // Extract steady-state ~36 ms window (1728 samples starting at frame 4000) from left channel of 16-bit stereo WAV
    let pcm_bytes = &wav[44..];
    let mut left_all = Vec::with_capacity(pcm_bytes.len() / 4);
    for frame in pcm_bytes.chunks_exact(4) {
        let s = i16::from_le_bytes([frame[0], frame[1]]) as f32 / 32768.0;
        left_all.push(s);
    }
    let start = 4000.min(left_all.len());
    let end = (start + 1400).min(left_all.len());
    (wav, stats.rms, stats.peak, left_all[start..end].to_vec())
}

fn main() {
    let out_dir = Path::new("target/debug_probe");
    fs::create_dir_all(out_dir).expect("create target/debug_probe");

    let mut proc = CommandProcessor::new(EngineProfile::desktop_unleashed(48_000.0));
    let setup = [
        GraphCommand::ClearGraph,
        GraphCommand::AddModule { id: 1, kind: "ExpressiveInput".into(), ui_pos: [0.0, 0.0] },
        GraphCommand::AddModule { id: 2, kind: "AnalogOsc".into(), ui_pos: [0.0, 0.0] },
        GraphCommand::AddModule { id: 3, kind: "MoogLadderFilter".into(), ui_pos: [0.0, 0.0] },
        GraphCommand::AddModule { id: 4, kind: "OverdriveWavefolder".into(), ui_pos: [0.0, 0.0] },
        GraphCommand::AddModule { id: 5, kind: "OutputSink".into(), ui_pos: [0.0, 0.0] },
        // Audio chain: AnalogOsc -> MoogLadder -> OverdriveWavefolder -> OutputSink (quiet gain = 0.22!)
        GraphCommand::ConnectCable { from_node: 2, from_port: 4, to_node: 3, to_port: 0, amount: 1.0 },
        GraphCommand::ConnectCable { from_node: 3, from_port: 4, to_node: 4, to_port: 0, amount: 1.0 },
        GraphCommand::ConnectCable { from_node: 4, from_port: 3, to_node: 5, to_port: 0, amount: 1.0 },
        // Clean saw, no sub, quiet safe output gain = 0.22
        GraphCommand::SetParam { node_id: 2, param_id: 0, value: 0.0 },
        GraphCommand::SetParam { node_id: 2, param_id: 3, value: 0.0 },
        GraphCommand::SetParam { node_id: 2, param_id: 4, value: 0.0 },
        GraphCommand::SetParam { node_id: 5, param_id: 0, value: 0.22 },
    ];
    for c in setup {
        proc.execute(c);
    }

    let mut panels = Vec::new();

    // Panel 1: Raw PolyBLEP Sawtooth (Filter wide open 14kHz, Drive=1.0, Fold=0.0)
    proc.execute(GraphCommand::SetParam { node_id: 3, param_id: 0, value: 14_000.0 });
    proc.execute(GraphCommand::SetParam { node_id: 3, param_id: 1, value: 0.0 });
    proc.execute(GraphCommand::SetParam { node_id: 3, param_id: 2, value: 1.0 });
    proc.execute(GraphCommand::SetParam { node_id: 4, param_id: 0, value: 1.0 });
    proc.execute(GraphCommand::SetParam { node_id: 4, param_id: 1, value: 0.0 });
    let (wav1, rms1, peak1, s1) = capture_window(&mut proc, 45.0);
    fs::write(out_dir.join("01_raw_saw_quiet.wav"), &wav1).unwrap();
    panels.push(PanelData {
        title: format!("1. Raw PolyBLEP Saw (Cutoff=14kHz, Res=0, Fold=0) | RMS={:.3} Peak={:.3}", rms1, peak1),
        rms: rms1,
        peak: peak1,
        samples: s1,
    });

    // Panel 2: Moog 24dB Ladder Filter Closed + Resonance (Cutoff=380Hz, Res=0.72, Drive=1.4)
    proc.execute(GraphCommand::SetParam { node_id: 3, param_id: 0, value: 380.0 });
    proc.execute(GraphCommand::SetParam { node_id: 3, param_id: 1, value: 0.72 });
    proc.execute(GraphCommand::SetParam { node_id: 3, param_id: 2, value: 1.4 });
    let (wav2, rms2, peak2, s2) = capture_window(&mut proc, 45.0);
    fs::write(out_dir.join("02_moog_ladder_380hz_quiet.wav"), &wav2).unwrap();
    panels.push(PanelData {
        title: format!("2. MoogLadder 24dB Closed (Cutoff=380Hz, Res=0.72, Drive=1.4) | RMS={:.3} Peak={:.3}", rms2, peak2),
        rms: rms2,
        peak: peak2,
        samples: s2,
    });

    // Panel 3: Overdrive + Wavefolder FX Engaged (Cutoff=2400Hz, Drive=4.8, Fold=0.75)
    proc.execute(GraphCommand::SetParam { node_id: 3, param_id: 0, value: 2400.0 });
    proc.execute(GraphCommand::SetParam { node_id: 3, param_id: 1, value: 0.25 });
    proc.execute(GraphCommand::SetParam { node_id: 4, param_id: 0, value: 4.8 });
    proc.execute(GraphCommand::SetParam { node_id: 4, param_id: 1, value: 0.75 });
    let (wav3, rms3, peak3, s3) = capture_window(&mut proc, 45.0);
    fs::write(out_dir.join("03_wavefolder_fx_quiet.wav"), &wav3).unwrap();
    panels.push(PanelData {
        title: format!("3. Overdrive + Wavefolder FX (Cutoff=2.4kHz, Drive=4.8, Fold=0.75) | RMS={:.3} Peak={:.3}", rms3, peak3),
        rms: rms3,
        peak: peak3,
        samples: s3,
    });

    // Panel 4: Square + Sub-Osc (-1 oct) + Warm Ladder (Waveform=1.0, Sub=0.65, Cutoff=900Hz, Drive=2.5, Fold=0.0)
    proc.execute(GraphCommand::SetParam { node_id: 2, param_id: 0, value: 1.0 });
    proc.execute(GraphCommand::SetParam { node_id: 2, param_id: 3, value: 0.65 });
    proc.execute(GraphCommand::SetParam { node_id: 3, param_id: 0, value: 900.0 });
    proc.execute(GraphCommand::SetParam { node_id: 3, param_id: 1, value: 0.45 });
    proc.execute(GraphCommand::SetParam { node_id: 3, param_id: 2, value: 2.5 });
    proc.execute(GraphCommand::SetParam { node_id: 4, param_id: 0, value: 1.0 });
    proc.execute(GraphCommand::SetParam { node_id: 4, param_id: 1, value: 0.0 });
    let (wav4, rms4, peak4, s4) = capture_window(&mut proc, 45.0);
    fs::write(out_dir.join("04_square_sub_ladder_quiet.wav"), &wav4).unwrap();
    panels.push(PanelData {
        title: format!("4. Square + Sub (-1 oct) + Warm Ladder (Cutoff=900Hz, Drive=2.5) | RMS={:.3} Peak={:.3}", rms4, peak4),
        rms: rms4,
        peak: peak4,
        samples: s4,
    });

    let json = serde_json::to_string(&panels).unwrap();
    fs::write(out_dir.join("waveforms.json"), json).unwrap();
    println!("Wrote 4 quiet WAVs + waveforms.json to target/debug_probe/");
}
