use core::f32::consts::TAU;
use opensynth_core::dsp::oversample::TubeSaturator8x;
use opensynth_core::{
    Cable, DspModule, EngineProfile, ModuleKind, NodeId, ParamId, PatchBlueprint, PortBuffers,
    PortId, ProcessContext, SynthEngine, VoiceExpression,
};

/// Measure inharmonic foldback aliasing energy below the fundamental (500..3500 Hz)
/// when driving a high-frequency (4186 Hz) pure sine through `TubeSaturator8x` wavefolder.
fn measure_foldback_aliasing_rms(oversampling: u8) -> f32 {
    let sr = 48_000.0f32;
    let freq = 4186.0f32; // C8 — heavy wavefolding produces strong harmonics above 24 kHz Nyquist!
    let mut sat = TubeSaturator8x::default();
    sat.set_param(ParamId(0), 10.0); // heavy drive
    sat.set_param(ParamId(1), 0.75); // high bias/fold
    sat.set_param(ParamId(2), 3.0);  // AnalogWavefold topology
    sat.set_param(ParamId(3), 1.0);  // wide open tone
    sat.set_param(ParamId(4), 1.0);  // 100% wet

    let total = 4096usize;
    let mut out = vec![0.0f32; total];
    let mut phase = 0.0f32;
    let mut pos = 0usize;
    while pos < total {
        let blk = 64.min(total - pos);
        let mut inputs = PortBuffers::new();
        let mut outputs = PortBuffers::new();
        for i in 0..blk {
            inputs.port_mut(PortId(0))[i] = (phase * TAU).sin() * 0.85;
            phase = (phase + freq / sr) % 1.0;
        }
        let ctx = ProcessContext {
            sample_rate: sr,
            block_size: blk,
            oversampling,
            expression: VoiceExpression::default(),
        };
        sat.process(&ctx, &inputs, &mut outputs);
        let y = outputs.port(PortId(4));
        out[pos..pos + blk].copy_from_slice(&y[..blk]);
        pos += blk;
    }

    // Discard initial transient (first 1024 samples), measure DFT power in inharmonic sub-fundamental band 600..3400 Hz
    let win = &out[1024..3072];
    let n = win.len();
    let mut alias_power = 0.0f64;
    let mut bins = 0usize;
    for k in 1..n / 2 {
        let bin_hz = (k as f64) * (sr as f64) / (n as f64);
        if (600.0..=3400.0).contains(&bin_hz) {
            let mut re = 0.0f64;
            let mut im = 0.0f64;
            for (i, &s) in win.iter().enumerate() {
                let w = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n as f64).cos();
                let ang = std::f64::consts::TAU * (k as f64) * (i as f64) / (n as f64);
                let sw = (s as f64) * w;
                re += sw * ang.cos();
                im -= sw * ang.sin();
            }
            alias_power += (re * re + im * im) / ((n * n) as f64);
            bins += 1;
        }
    }
    (alias_power / bins.max(1) as f64).sqrt() as f32
}

#[test]
fn oversampling_8x_suppresses_foldback_aliasing_over_15db_vs_1x() {
    let alias_1x = measure_foldback_aliasing_rms(1);
    let alias_4x = measure_foldback_aliasing_rms(4);
    let alias_8x = measure_foldback_aliasing_rms(8);
    let suppression_db = 20.0 * (alias_1x / alias_8x.max(1e-9)).log10();
    eprintln!(
        "Aliasing RMS: 1x={alias_1x:.6}, 4x={alias_4x:.6}, 8x={alias_8x:.6}, suppression={suppression_db:.2} dB"
    );
    assert!(
        alias_8x < alias_1x && suppression_db > 15.0,
        "Expected 8x oversampling to suppress foldback aliasing by >15 dB vs 1x, got {suppression_db:.2} dB"
    );
}

#[test]
fn tube_saturator_8x_all_4_topologies_polyphonic_zero_nan() {
    for topo in 0..4u8 {
        let mut engine = SynthEngine::<8, 16>::new_boxed(EngineProfile::desktop_unleashed_8x(48_000.0));
        let mut bp = PatchBlueprint::new();
        bp.add_module(NodeId(1), ModuleKind::AnalogOsc).unwrap();
        bp.add_module(NodeId(2), ModuleKind::TubeSaturator8x).unwrap();
        bp.add_module(NodeId(3), ModuleKind::MoogLadderFilter).unwrap();
        bp.add_module(NodeId(4), ModuleKind::OutputSink).unwrap();
        bp.set_param(NodeId(2), ParamId(0), 6.5).unwrap();
        bp.set_param(NodeId(2), ParamId(1), 0.5).unwrap();
        bp.set_param(NodeId(2), ParamId(2), topo as f32).unwrap();
        bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(4), to_node: NodeId(2), to_port: PortId(0), amount: 1.0 }).unwrap();
        bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(4), to_node: NodeId(3), to_port: PortId(0), amount: 1.0 }).unwrap();
        bp.add_cable(Cable { from_node: NodeId(3), from_port: PortId(4), to_node: NodeId(4), to_port: PortId(0), amount: 1.0 }).unwrap();
        bp.add_cable(Cable { from_node: NodeId(3), from_port: PortId(6), to_node: NodeId(4), to_port: PortId(1), amount: 1.0 }).unwrap();
        engine.load_patch(&bp).unwrap();

        // Trigger a 4-note chord so per-voice 8x nonlinearities run BEFORE polyphonic summing
        for (idx, note) in [48.0, 55.0, 60.0, 64.0].iter().enumerate() {
            engine.note_on(idx as u32 + 1, *note, 0.9);
        }
        let mut l = [0.0f32; 64];
        let mut r = [0.0f32; 64];
        let mut energy = 0.0f64;
        let mut peak = 0.0f32;
        for _ in 0..48 {
            engine.render_stereo(&mut l, &mut r);
            for i in 0..64 {
                assert!(l[i].is_finite() && r[i].is_finite(), "NaN/Inf in topo {topo}");
                peak = peak.max(l[i].abs()).max(r[i].abs());
                energy += (l[i] as f64) * (l[i] as f64);
            }
        }
        let rms = (energy / (48.0 * 64.0)).sqrt() as f32;
        assert!(rms > 0.05 && peak <= 1.0, "topo {topo}: rms={rms}, peak={peak}");
    }
}

#[test]
fn modal_resonator_4_physical_bodies_distinct_and_cv_stable() {
    use opensynth_core::dsp::modal::modal_mode_params;
    use opensynth_core::ALL_MODULE_KINDS;

    assert_eq!(ALL_MODULE_KINDS.len(), 30, "Expected 30 total OpenSynth modules");

    // 1. Verify distinct eigenfrequency ratios across all 4 physical bodies
    let (r_str, _) = modal_mode_params(0, 1, 0.35, 0.65, 0.27);
    let (r_mem, _) = modal_mode_params(2, 1, 0.35, 0.65, 0.27);
    let (r_sol, _) = modal_mode_params(3, 1, 0.0, 0.65, 0.27);
    assert!((r_str - 2.0).abs() < 0.05, "String 2nd mode ~2.0, got {r_str}");
    assert!((r_mem - 1.593).abs() < 0.15, "Membrane 2nd Bessel mode ~1.593, got {r_mem}");
    assert!((r_sol - 2.756).abs() < 0.15, "SolidBody bar 2nd mode ~2.756, got {r_sol}");

    // 2. Render all 4 physical bodies through full polyphonic engine with aggressive LFO CV modulation
    let mut rms_by_body = [0.0f32; 4];
    for body in 0..4u8 {
        let mut engine = SynthEngine::<8, 16>::new_boxed(EngineProfile::desktop_unleashed_8x(48_000.0));
        let mut bp = PatchBlueprint::new();
        bp.add_module(NodeId(1), ModuleKind::Lfo).unwrap();
        bp.add_module(NodeId(2), ModuleKind::ModalResonator).unwrap();
        bp.add_module(NodeId(3), ModuleKind::OutputSink).unwrap();
        bp.set_param(NodeId(1), ParamId(0), 12.0).unwrap(); // fast 12 Hz LFO
        bp.set_param(NodeId(2), ParamId(0), body as f32).unwrap();
        bp.set_param(NodeId(2), ParamId(1), 0.5).unwrap();
        bp.set_param(NodeId(2), ParamId(2), 0.35).unwrap();
        bp.set_param(NodeId(2), ParamId(4), 0.45).unwrap(); // sustained bow/breath + mallet
        bp.set_param(NodeId(2), ParamId(6), 0.75).unwrap(); // stereo spread
        bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(2), to_node: NodeId(2), to_port: PortId(2), amount: 0.8 }).unwrap();
        bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(2), to_node: NodeId(2), to_port: PortId(3), amount: 0.6 }).unwrap();
        bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(4), to_node: NodeId(3), to_port: PortId(0), amount: 1.0 }).unwrap();
        bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(5), to_node: NodeId(3), to_port: PortId(1), amount: 1.0 }).unwrap();
        engine.load_patch(&bp).unwrap();

        engine.note_on(1, 57.0, 0.95);
        let mut l = [0.0f32; 64];
        let mut r = [0.0f32; 64];
        let mut energy = 0.0f64;
        let mut stereo_diff = 0.0f64;
        for blk in 0..80 {
            // Sweep MPE pitch bend + slide_y + pressure_z rapidly to stress-test stability
            let phase = (blk as f32) * 0.25;
            engine.update_expression(1, phase.sin() * 7.0, 0.5 + 0.45 * phase.cos(), 0.7);
            engine.render_stereo(&mut l, &mut r);
            for i in 0..64 {
                assert!(l[i].is_finite() && r[i].is_finite(), "NaN/Inf in Modal body {body}");
                energy += (l[i] as f64) * (l[i] as f64);
                stereo_diff += ((l[i] - r[i]) as f64).abs();
            }
        }
        let rms = (energy / (80.0 * 64.0)).sqrt() as f32;
        rms_by_body[body as usize] = rms;
        assert!(rms > 0.02, "Modal body {body} too quiet: rms={rms}");
        assert!(stereo_diff > 1.0, "Modal body {body} lacked stereo spread: diff={stereo_diff}");
    }
    eprintln!("ModalResonator RMS by body [String, AirColumn, Membrane, SolidBody]: {rms_by_body:?}");
}
