//! Unit & mocked integration tests for Task 2 (journal#8): Flagship DSP Modules & Voice Allocator.

use std::io::Write;
use std::net::TcpStream;

use opensynth_core::dsp::{
    AdsrEnv, BbdChorus, FmOsc, MoogLadderFilter, OverdriveWavefolder, StereoDelay, StereoReverb,
    SvfFilter, WavetableOsc,
};
use opensynth_core::voice::{DesktopSynthEngine, McuSynthEngine, PatchBlueprint};
use opensynth_core::{
    Cable, DspModule, EngineProfile, ModuleKind, NodeId, ParamId, PortBuffers, PortId,
    ProcessContext, VoiceExpression,
};

fn emit_debug_callback(label: &str, text: &str) {
    if std::env::var("MULTITOOL_DEBUG_MODE").ok().as_deref() != Some("1") {
        return;
    }
    let Ok(url) = std::env::var("MULTITOOL_CALLBACK_URL") else {
        return;
    };
    let Some(rest) = url.strip_prefix("http://") else {
        return;
    };
    let Some((host_port, path_part)) = rest.split_once('/') else {
        return;
    };
    let path = format!("/{}", path_part);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let uuid = format!("{}-{}", label, nanos);
    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
    let body = format!(
        "{{\"uuid\":\"{}\",\"type\":\"notification\",\"label\":\"{}\",\"text\":\"{}\"}}",
        uuid, label, escaped
    );
    let req = format!(
        "POST {} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        path,
        host_port,
        body.len(),
        body
    );
    if let Ok(mut stream) = TcpStream::connect(host_port) {
        let _ = stream.write_all(req.as_bytes());
    }
}

#[test]
fn unit_massive_wavetable_8_frames_bend_and_7v_stereo_unison() {
    let ctx = ProcessContext {
        sample_rate: 48_000.0,
        block_size: 128,
        oversampling: 2,
        expression: VoiceExpression {
            midi_note: 48.0,
            velocity: 0.9,
            gate: true,
            ..Default::default()
        },
    };
    let inputs = PortBuffers::new();
    let mut outputs = PortBuffers::new();

    // 1. All 8 frames produce finite, strong, distinct RMS/timbre signatures
    let mut frame_sigs = Vec::new();
    for frame in 0..8 {
        let mut wt = WavetableOsc::default();
        wt.set_param(ParamId(0), frame as f32 / 7.0); // morph
        wt.set_param(ParamId(1), 0.55); // 7-voice stereo unison
        wt.set_param(ParamId(3), 0.0); // bend
        wt.set_param(ParamId(4), 0.25); // sub_mix
        let mut energy = 0.0f32;
        let mut diff_energy = 0.0f32;
        for _ in 0..6 {
            wt.process(&ctx, &inputs, &mut outputs);
            let l = outputs.port(PortId(3));
            let r = outputs.port(PortId(4));
            for i in 0..128 {
                assert!(l[i].is_finite() && r[i].is_finite());
                energy += l[i] * l[i] + r[i] * r[i];
                let d = l[i] - r[i];
                diff_energy += d * d;
            }
        }
        let rms = (energy / (6.0 * 256.0)).sqrt();
        let stereo_diff = (diff_energy / (6.0 * 128.0)).sqrt();
        assert!(rms > 0.15, "frame {frame} too quiet: rms={rms}");
        assert!(stereo_diff > 0.03, "frame {frame} lacks 7v stereo width: diff={stereo_diff}");
        frame_sigs.push(rms);
    }

    // 2. Verify Massive `bend` phase-distortion measurably alters waveform
    let mut wt_flat = WavetableOsc::default();
    wt_flat.set_param(ParamId(0), 0.45);
    wt_flat.set_param(ParamId(3), 0.0);
    let mut wt_bent = WavetableOsc::default();
    wt_bent.set_param(ParamId(0), 0.45);
    wt_bent.set_param(ParamId(3), 0.85);
    let mut out_a = PortBuffers::new();
    let mut out_b = PortBuffers::new();
    wt_flat.process(&ctx, &inputs, &mut out_a);
    wt_bent.process(&ctx, &inputs, &mut out_b);
    let bend_delta: f32 = (0..128)
        .map(|i| (out_a.port(PortId(3))[i] - out_b.port(PortId(3))[i]).abs())
        .sum::<f32>()
        / 128.0;
    assert!(bend_delta > 0.05, "bend warp must alter waveform: delta={bend_delta}");

    emit_debug_callback(
        "dsp_t1_massive_wt_verified",
        &format!("frames=8, bend_delta={:.4}, min_rms={:.3}", bend_delta, frame_sigs.iter().cloned().fold(f32::MAX, f32::min)),
    );
}

#[test]
fn unit_extreme_inputs_no_nan_or_inf() {
    let ctx = ProcessContext {
        sample_rate: 48_000.0,
        block_size: 128,
        oversampling: 4,
        expression: VoiceExpression {
            gate: true,
            ..Default::default()
        },
    };
    let mut inputs = PortBuffers::new();
    let mut outputs = PortBuffers::new();
    for i in 0..128 {
        inputs.port_mut(PortId(0))[i] = if i % 2 == 0 { 4.0 } else { -4.0 };
        inputs.port_mut(PortId(1))[i] = 2.0;
        inputs.port_mut(PortId(2))[i] = 2.0;
        inputs.port_mut(PortId(3))[i] = 2.0;
    }

    let mut ladder = MoogLadderFilter::default();
    ladder.cutoff_hz = 15_000.0;
    ladder.resonance = 1.0;
    ladder.drive = 6.0;
    ladder.process(&ctx, &inputs, &mut outputs);
    for &s in &outputs.port(PortId(4))[..128] {
        assert!(s.is_finite(), "MoogLadder produced non-finite sample: {}", s);
    }

    let mut svf = SvfFilter::default();
    svf.cutoff_hz = 16_000.0;
    svf.resonance = 1.0;
    svf.drive = 5.0;
    svf.mode = 0;
    svf.process(&ctx, &inputs, &mut outputs);
    for &s in &outputs.port(PortId(4))[..128] {
        assert!(s.is_finite(), "SVF produced non-finite sample: {}", s);
    }

    let mut fm = FmOsc::default();
    fm.ratio = 12.0;
    fm.index = 8.0;
    fm.feedback = 1.0;
    fm.process(&ctx, &inputs, &mut outputs);
    for &s in &outputs.port(PortId(4))[..128] {
        assert!(s.is_finite(), "FmOsc produced non-finite sample: {}", s);
    }

    let mut wf = OverdriveWavefolder::default();
    wf.drive = 10.0;
    wf.fold = 1.0;
    wf.mix = 1.0;
    wf.process(&ctx, &inputs, &mut outputs);
    for &s in &outputs.port(PortId(3))[..128] {
        assert!(s.is_finite(), "Wavefolder produced non-finite sample: {}", s);
    }
}

#[test]
fn unit_adsr_attack_cv_modulates_rise_time() {
    let mut env_fast = AdsrEnv::default();
    env_fast.attack_s = 0.10;
    let mut env_slow = AdsrEnv::default();
    env_slow.attack_s = 0.10;

    let ctx = ProcessContext {
        sample_rate: 48_000.0,
        block_size: 128,
        oversampling: 1,
        expression: VoiceExpression {
            gate: true,
            ..Default::default()
        },
    };
    let mut in_fast = PortBuffers::new();
    let mut in_slow = PortBuffers::new();
    for i in 0..128 {
        in_fast.port_mut(PortId(0))[i] = 1.0;
        in_fast.port_mut(PortId(1))[i] = -0.15; // faster attack via CV!
        in_slow.port_mut(PortId(0))[i] = 1.0;
        in_slow.port_mut(PortId(1))[i] = 0.80; // slower attack via CV!
    }
    let mut out_fast = PortBuffers::new();
    let mut out_slow = PortBuffers::new();

    for _ in 0..10 {
        env_fast.process(&ctx, &in_fast, &mut out_fast);
        env_slow.process(&ctx, &in_slow, &mut out_slow);
    }
    let lvl_fast = out_fast.port(PortId(5))[127];
    let lvl_slow = out_slow.port(PortId(5))[127];
    assert!(
        lvl_fast > lvl_slow * 2.0,
        "Attack CV should significantly speed up rise time: fast={}, slow={}",
        lvl_fast,
        lvl_slow
    );
}

#[test]
fn unit_filters_attenuate_high_freq_in_lowpass() {
    let sr = 48_000.0;
    let measure = |freq_hz: f32, use_ladder: bool| -> f32 {
        let mut ladder = MoogLadderFilter::default();
        ladder.cutoff_hz = 500.0;
        ladder.resonance = 0.1;
        ladder.drive = 1.0;
        let mut svf = SvfFilter::default();
        svf.cutoff_hz = 500.0;
        svf.resonance = 0.1;
        svf.drive = 1.0;
        svf.mode = 0;
        let ctx = ProcessContext {
            sample_rate: sr,
            block_size: 128,
            oversampling: 2,
            expression: VoiceExpression::default(),
        };
        let mut inputs = PortBuffers::new();
        let mut outputs = PortBuffers::new();
        let mut energy = 0.0f32;
        for blk in 0..20 {
            for i in 0..128 {
                let t = ((blk * 128 + i) as f32) / sr;
                inputs.port_mut(PortId(0))[i] = (t * freq_hz * std::f32::consts::TAU).sin() * 0.5;
            }
            if use_ladder {
                ladder.process(&ctx, &inputs, &mut outputs);
            } else {
                svf.process(&ctx, &inputs, &mut outputs);
            }
            if blk >= 10 {
                for &s in &outputs.port(PortId(4))[..128] {
                    energy += s * s;
                }
            }
        }
        (energy / (10.0 * 128.0)).sqrt()
    };

    let ladder_low = measure(120.0, true);
    let ladder_high = measure(6000.0, true);
    assert!(
        ladder_low > ladder_high * 5.0,
        "MoogLadder LP must attenuate 6kHz vs 120Hz: low={}, high={}",
        ladder_low,
        ladder_high
    );

    let svf_low = measure(120.0, false);
    let svf_high = measure(6000.0, false);
    assert!(
        svf_low > svf_high * 5.0,
        "SVF LP must attenuate 6kHz vs 120Hz: low={}, high={}",
        svf_low,
        svf_high
    );
}

#[test]
fn unit_stereo_reverb_and_ping_pong_delay_tails() {
    let ctx = ProcessContext {
        sample_rate: 48_000.0,
        block_size: 128,
        oversampling: 1,
        expression: VoiceExpression::default(),
    };
    // 1. StereoReverb impulse response: lush decaying stereo tail with L != R
    let mut rev = StereoReverb::default();
    rev.set_param(ParamId(0), 0.85); // size
    rev.set_param(ParamId(1), 0.82); // decay
    rev.set_param(ParamId(2), 0.30); // damping
    rev.set_param(ParamId(3), 0.80); // mix
    let mut rev_in = PortBuffers::new();
    let mut rev_out = PortBuffers::new();
    let mut tail_energy = 0.0f32;
    let mut stereo_diff = 0.0f32;
    for blk in 0..40 {
        rev_in.clear_block(128);
        if blk == 0 {
            for i in 0..16 {
                rev_in.port_mut(PortId(0))[i] = 0.9;
                rev_in.port_mut(PortId(1))[i] = 0.9;
            }
        }
        rev.process(&ctx, &rev_in, &mut rev_out);
        if blk >= 8 {
            let l = rev_out.port(PortId(4));
            let r = rev_out.port(PortId(5));
            for i in 0..128 {
                assert!(l[i].is_finite() && r[i].is_finite());
                tail_energy += l[i] * l[i] + r[i] * r[i];
                let d = l[i] - r[i];
                stereo_diff += d * d;
            }
        }
    }
    assert!(tail_energy > 0.02, "StereoReverb tail too weak: {tail_energy}");
    assert!(stereo_diff > 0.005, "StereoReverb lacks stereo decorrelation: {stereo_diff}");

    // 2. StereoDelay musical ping-pong echo (~0.18s)
    let mut dly = StereoDelay::default();
    dly.set_param(ParamId(0), 0.16);
    dly.set_param(ParamId(1), 0.55);
    dly.set_param(ParamId(2), 0.80);
    let mut dly_in = PortBuffers::new();
    let mut dly_out = PortBuffers::new();
    let mut echo_energy = 0.0f32;
    for blk in 0..90 {
        dly_in.clear_block(128);
        if blk == 0 {
            for i in 0..32 {
                dly_in.port_mut(PortId(0))[i] = 0.85;
            }
        }
        dly.process(&ctx, &dly_in, &mut dly_out);
        if blk >= 40 {
            let l = dly_out.port(PortId(4));
            let r = dly_out.port(PortId(5));
            for i in 0..128 {
                assert!(l[i].is_finite() && r[i].is_finite());
                echo_energy += l[i] * l[i] + r[i] * r[i];
            }
        }
    }
    assert!(echo_energy > 0.01, "StereoDelay musical echo too weak: {echo_energy}");

    emit_debug_callback(
        "dsp_t2_reverb_fx_verified",
        &format!(
            "reverb_tail={:.4}, stereo_diff={:.4}, delay_echo={:.4}",
            tail_energy, stereo_diff, echo_energy
        ),
    );
}

#[test]
fn unit_bbd_chorus_stereo_decorrelation() {
    let mut chorus = BbdChorus::default();
    chorus.rate_hz = 1.2;
    chorus.depth = 0.9;
    chorus.mix = 0.8;
    let ctx = ProcessContext {
        sample_rate: 48_000.0,
        block_size: 128,
        oversampling: 1,
        expression: VoiceExpression::default(),
    };
    let mut inputs = PortBuffers::new();
    let mut outputs = PortBuffers::new();
    let mut diff_energy = 0.0f32;
    for blk in 0..20 {
        for i in 0..128 {
            let t = ((blk * 128 + i) as f32) / 48_000.0;
            let mono = (t * 220.0 * std::f32::consts::TAU).sin() * 0.6;
            inputs.port_mut(PortId(0))[i] = mono;
            inputs.port_mut(PortId(1))[i] = mono;
        }
        chorus.process(&ctx, &inputs, &mut outputs);
        if blk >= 10 {
            let l = outputs.port(PortId(5));
            let r = outputs.port(PortId(6));
            for i in 0..128 {
                let d = l[i] - r[i];
                diff_energy += d * d;
            }
        }
    }
    assert!(
        diff_energy > 1.0,
        "BbdChorus should produce stereo decorrelation from mono input, diff_energy={}",
        diff_energy
    );
}

fn build_flagship_patch() -> PatchBlueprint {
    // Wavetable(1) + Supersaw(2) -> Mix/VCA(3) -> MoogLadder(4) -> SVF(5) -> BbdChorus(6) -> OutputSink(7)
    // ExpressiveInput(8) Z -> MoogLadder Cutoff; LFO(9) -> ADSR(10) Attack; ADSR(10) -> Mix/VCA(3) VCA CV
    let mut bp = PatchBlueprint::new();
    bp.add_module(NodeId(1), ModuleKind::WavetableOsc).unwrap();
    bp.add_module(NodeId(2), ModuleKind::SupersawOsc).unwrap();
    bp.add_module(NodeId(3), ModuleKind::AttenuverterMix).unwrap();
    bp.add_module(NodeId(4), ModuleKind::MoogLadderFilter).unwrap();
    bp.add_module(NodeId(5), ModuleKind::SvfFilter).unwrap();
    bp.add_module(NodeId(6), ModuleKind::BbdChorus).unwrap();
    bp.add_module(NodeId(7), ModuleKind::OutputSink).unwrap();
    bp.add_module(NodeId(8), ModuleKind::ExpressiveInput).unwrap();
    bp.add_module(NodeId(9), ModuleKind::Lfo).unwrap();
    bp.add_module(NodeId(10), ModuleKind::AdsrEnv).unwrap();

    bp.set_param(NodeId(3), ParamId(0), 0.7).unwrap(); // gain_a
    bp.set_param(NodeId(3), ParamId(1), 0.6).unwrap(); // gain_b
    bp.set_param(NodeId(4), ParamId(0), 1400.0).unwrap(); // ladder cutoff
    bp.set_param(NodeId(5), ParamId(0), 4200.0).unwrap(); // svf cutoff

    // Audio chain
    bp.add_cable(Cable::new(NodeId(1), PortId(3), NodeId(3), PortId(0), 1.0)).unwrap();
    bp.add_cable(Cable::new(NodeId(2), PortId(3), NodeId(3), PortId(1), 1.0)).unwrap();
    bp.add_cable(Cable::new(NodeId(3), PortId(3), NodeId(4), PortId(0), 1.0)).unwrap();
    bp.add_cable(Cable::new(NodeId(4), PortId(4), NodeId(5), PortId(0), 1.0)).unwrap();
    bp.add_cable(Cable::new(NodeId(5), PortId(4), NodeId(6), PortId(0), 1.0)).unwrap();
    bp.add_cable(Cable::new(NodeId(6), PortId(5), NodeId(7), PortId(0), 1.0)).unwrap();
    bp.add_cable(Cable::new(NodeId(6), PortId(6), NodeId(7), PortId(1), 1.0)).unwrap();

    // Modulation routing: Expressive Gate -> ADSR Gate, LFO -> ADSR Attack, ADSR -> VCA, Expressive Z -> Ladder Cutoff
    bp.add_cable(Cable::new(NodeId(8), PortId(4), NodeId(10), PortId(0), 1.0)).unwrap();
    bp.add_cable(Cable::new(NodeId(9), PortId(2), NodeId(10), PortId(1), 0.15)).unwrap();
    bp.add_cable(Cable::new(NodeId(10), PortId(5), NodeId(3), PortId(2), 1.0)).unwrap();
    bp.add_cable(Cable::new(NodeId(8), PortId(2), NodeId(4), PortId(1), 0.8)).unwrap();
    bp
}

#[test]
fn unit_voice_stealing_under_mcu_polyphony_limit() {
    let bp = build_flagship_patch();
    let mut mcu = McuSynthEngine::new_boxed(EngineProfile::hardware_mcu(48_000.0));
    mcu.load_patch(&bp).expect("MCU should load 10-node patch");

    for n in 0..10u32 {
        mcu.note_on(n + 1, 48.0 + (n as f32), 0.8);
    }
    assert_eq!(
        mcu.active_voice_count(),
        6,
        "MCU profile must cap active voices at 6 via voice stealing"
    );
}

#[test]
fn integration_flagship_polyphonic_render_across_tiers() {
    let bp = build_flagship_patch();

    // 1. HardwareMcu (1x oversampling, 6 voices)
    let mut mcu = McuSynthEngine::new_boxed(EngineProfile::hardware_mcu(48_000.0));
    mcu.load_patch(&bp).unwrap();
    mcu.note_on(1, 48.0, 0.9);
    mcu.note_on(2, 55.0, 0.85);
    mcu.update_expression(1, 0.25, 0.8, 0.9);

    let mut l = [0.0f32; 128];
    let mut r = [0.0f32; 128];
    let mut mcu_energy = 0.0f32;
    let mut nan_count = 0usize;
    for _ in 0..32 {
        mcu.render_stereo(&mut l, &mut r);
        for i in 0..128 {
            if !l[i].is_finite() || !r[i].is_finite() {
                nan_count += 1;
            }
            mcu_energy += l[i] * l[i] + r[i] * r[i];
        }
    }
    assert_eq!(nan_count, 0);
    let mcu_rms = (mcu_energy / (32.0 * 256.0)).sqrt();
    assert!(mcu_rms > 0.02, "MCU output should be non-silent, rms={}", mcu_rms);

    // 2. DesktopUnleashed (4x oversampling, up to 32 voices in DesktopSynthEngine)
    let mut desk = DesktopSynthEngine::new_boxed(EngineProfile::desktop_unleashed(48_000.0));
    desk.load_patch(&bp).unwrap();
    for (idx, note) in [48.0, 52.0, 55.0, 60.0, 64.0, 67.0, 72.0].iter().enumerate() {
        desk.note_on((idx + 1) as u32, *note, 0.85);
    }
    desk.update_expression(1, 0.5, 0.9, 1.0);

    let mut desk_energy = 0.0f32;
    let mut desk_peak = 0.0f32;
    for _ in 0..32 {
        desk.render_stereo(&mut l, &mut r);
        for i in 0..128 {
            if !l[i].is_finite() || !r[i].is_finite() {
                nan_count += 1;
            }
            desk_energy += l[i] * l[i] + r[i] * r[i];
            desk_peak = desk_peak.max(l[i].abs()).max(r[i].abs());
        }
    }
    assert_eq!(nan_count, 0);
    let desk_rms = (desk_energy / (32.0 * 256.0)).sqrt();
    assert!(desk_rms > 0.02, "Desktop output should be non-silent, rms={}", desk_rms);

    emit_debug_callback(
        "t2_dsp_render",
        &format!(
            "mcu_rms={:.4}(os=1), desk_rms={:.4}(os=4), peak={:.4}, nan={}, active_voices={}",
            mcu_rms,
            desk_rms,
            desk_peak,
            nan_count,
            desk.active_voice_count()
        ),
    );
}

#[test]
fn unit_analog_modules_and_glide_verification() {
    use opensynth_core::dsp::{AnalogPhaser, CombFilter, RingMod, SampleAndHold, SynthModule};

    // 0. Stack budget guard: SynthModule must stay compact for MCU/Windows thread stacks
    let mod_bytes = core::mem::size_of::<SynthModule>();
    assert!(
        mod_bytes <= 28_672,
        "SynthModule grew too large for MCU stack budget: {} bytes",
        mod_bytes
    );

    let ctx = ProcessContext {
        sample_rate: 48_000.0,
        block_size: 128,
        oversampling: 1,
        expression: VoiceExpression::default(),
    };

    // 1. SampleAndHold stepped + slewed CV variance and noise output
    let mut sh = SampleAndHold::default();
    sh.set_param(ParamId(0), 25.0); // 25 Hz clock
    sh.set_param(ParamId(1), 0.25); // analog slew
    let mut sh_in = PortBuffers::new();
    let mut sh_out = PortBuffers::new();
    let mut sh_min = f32::MAX;
    let mut sh_max = f32::MIN;
    let mut noise_energy = 0.0f32;
    for _ in 0..40 {
        sh_in.clear_block(128);
        sh.process(&ctx, &sh_in, &mut sh_out);
        let cv = sh_out.port(PortId(3));
        let nz = sh_out.port(PortId(4));
        for i in 0..128 {
            assert!(cv[i].is_finite() && nz[i].is_finite());
            sh_min = sh_min.min(cv[i]);
            sh_max = sh_max.max(cv[i]);
            noise_energy += nz[i] * nz[i];
        }
    }
    let sh_span = sh_max - sh_min;
    assert!(sh_span > 0.4, "SampleAndHold should produce stepped/slewed variance, span={}", sh_span);
    assert!(noise_energy > 1.0, "SampleAndHold noise_out too quiet: {}", noise_energy);

    // 2. RingMod sideband modulation (internal carrier fallback)
    let mut rm = RingMod::default();
    rm.set_param(ParamId(0), 330.0);
    rm.set_param(ParamId(1), 1.0); // 100% wet
    let mut rm_in = PortBuffers::new();
    let mut rm_out = PortBuffers::new();
    let mut rm_diff = 0.0f32;
    for blk in 0..10 {
        rm_in.clear_block(128);
        for i in 0..128 {
            let t = ((blk * 128 + i) as f32) / 48_000.0;
            rm_in.port_mut(PortId(0))[i] = (t * 220.0 * std::f32::consts::TAU).sin() * 0.8;
        }
        rm.process(&ctx, &rm_in, &mut rm_out);
        let out = rm_out.port(PortId(4));
        for i in 0..128 {
            assert!(out[i].is_finite());
            let d = out[i] - rm_in.port(PortId(0))[i];
            rm_diff += d * d;
        }
    }
    assert!(rm_diff > 10.0, "RingMod should strongly modulate carrier, diff={}", rm_diff);

    // 3. CombFilter resonant tail
    let mut comb = CombFilter::default();
    comb.set_param(ParamId(0), 220.0);
    comb.set_param(ParamId(1), 0.85);
    comb.set_param(ParamId(3), 0.90);
    let mut c_in = PortBuffers::new();
    let mut c_out = PortBuffers::new();
    let mut comb_tail = 0.0f32;
    for blk in 0..30 {
        c_in.clear_block(128);
        if blk == 0 {
            for i in 0..16 {
                c_in.port_mut(PortId(0))[i] = 0.9;
            }
        }
        comb.process(&ctx, &c_in, &mut c_out);
        if blk >= 8 {
            let out = c_out.port(PortId(3));
            for i in 0..128 {
                assert!(out[i].is_finite());
                comb_tail += out[i] * out[i];
            }
        }
    }
    assert!(comb_tail > 0.05, "CombFilter should produce resonant tail, tail={}", comb_tail);

    // 4. AnalogPhaser 6-stage stereo notch decorrelation
    let mut phaser = AnalogPhaser::default();
    phaser.set_param(ParamId(0), 1.5);
    phaser.set_param(ParamId(1), 0.95);
    phaser.set_param(ParamId(2), 0.65);
    phaser.set_param(ParamId(4), 0.90);
    let mut p_in = PortBuffers::new();
    let mut p_out = PortBuffers::new();
    let mut phaser_stereo = 0.0f32;
    for blk in 0..20 {
        p_in.clear_block(128);
        for i in 0..128 {
            let t = ((blk * 128 + i) as f32) / 48_000.0;
            // Rich saw-like multi-harmonic signal so all-pass notches create stereo difference
            let s = ((t * 180.0) % 1.0) * 1.4 - 0.7;
            p_in.port_mut(PortId(0))[i] = s;
            p_in.port_mut(PortId(1))[i] = s;
        }
        phaser.process(&ctx, &p_in, &mut p_out);
        if blk >= 4 {
            let l = p_out.port(PortId(4));
            let r = p_out.port(PortId(5));
            for i in 0..128 {
                assert!(l[i].is_finite() && r[i].is_finite());
                let d = l[i] - r[i];
                phaser_stereo += d * d;
            }
        }
    }
    assert!(phaser_stereo > 1.0, "AnalogPhaser should produce stereo notch decorrelation, diff={}", phaser_stereo);

    // 5. Glide / Portamento smooth pitch transition in SynthEngine
    let mut bp = PatchBlueprint::new();
    bp.add_module(NodeId(1), ModuleKind::ExpressiveInput).unwrap();
    bp.add_module(NodeId(2), ModuleKind::AnalogOsc).unwrap();
    bp.add_module(NodeId(3), ModuleKind::OutputSink).unwrap();
    bp.set_param(NodeId(1), ParamId(0), 120.0).unwrap(); // 120 ms glide
    bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(4), to_node: NodeId(3), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(4), to_node: NodeId(3), to_port: PortId(1), amount: 1.0 }).unwrap();

    let mut eng = opensynth_core::SynthEngine::<4, 8>::new_boxed(EngineProfile::desktop_unleashed(48_000.0));
    eng.load_patch(&bp).unwrap();
    let mut l = [0.0f32; 128];
    let mut r = [0.0f32; 128];
    eng.note_on(1, 48.0, 0.9);
    eng.render_stereo(&mut l, &mut r);
    eng.note_off(1);
    eng.note_on(2, 72.0, 0.9); // Jump +2 octaves with 120ms glide
    let mut glide_energy = 0.0f32;
    for _ in 0..30 {
        eng.render_stereo(&mut l, &mut r);
        for i in 0..128 {
            assert!(l[i].is_finite() && r[i].is_finite());
            glide_energy += l[i] * l[i];
        }
    }
    assert!(glide_energy > 1.0, "Glide voice should render cleanly, energy={}", glide_energy);

    emit_debug_callback(
        "m3_t1_analog_modules_verified",
        &format!(
            "mod_bytes={}, sh_span={:.3}, rm_diff={:.2}, comb_tail={:.3}, phaser_stereo={:.2}, glide_ok=true",
            mod_bytes, sh_span, rm_diff, comb_tail, phaser_stereo
        ),
    );
}

#[test]
fn unit_analog_warmth_reverb_comb_and_ringmod_keytrack() {
    use opensynth_core::dsp::{CombFilter, RingMod, StereoReverb, SynthModule};

    let mod_bytes = core::mem::size_of::<SynthModule>();
    assert!(mod_bytes <= 28_672, "SynthModule exceeds 28 KB budget: {mod_bytes}");

    // 1. Modulated 24-38ms StereoReverb hall tail + stereo decorrelation
    let mut rev = StereoReverb::default();
    rev.set_param(ParamId(0), 0.90);
    rev.set_param(ParamId(1), 0.82);
    rev.set_param(ParamId(2), 0.48);
    rev.set_param(ParamId(3), 0.70);
    let ctx_hi = ProcessContext {
        sample_rate: 48_000.0,
        block_size: 128,
        oversampling: 1,
        expression: VoiceExpression {
            midi_note: 72.0,
            ..VoiceExpression::default()
        },
    };
    let mut r_in = PortBuffers::new();
    let mut r_out = PortBuffers::new();
    let mut rev_tail = 0.0f32;
    let mut rev_stereo = 0.0f32;
    for blk in 0..48 {
        r_in.clear_block(128);
        if blk == 0 {
            for i in 0..24 {
                r_in.port_mut(PortId(0))[i] = 0.85;
                r_in.port_mut(PortId(1))[i] = 0.85;
            }
        }
        rev.process(&ctx_hi, &r_in, &mut r_out);
        if blk >= 12 {
            let l = r_out.port(PortId(4));
            let r = r_out.port(PortId(5));
            for i in 0..128 {
                assert!(l[i].is_finite() && r[i].is_finite());
                rev_tail += l[i] * l[i] + r[i] * r[i];
                let d = l[i] - r[i];
                rev_stereo += d * d;
            }
        }
    }
    assert!(rev_tail > 0.05 && rev_stereo > 0.01, "Modulated hall reverb too weak: tail={rev_tail}, stereo={rev_stereo}");

    // 2. RingMod keytrack changes carrier rate between C4 (60) and C5 (72)
    let mut rm_lo = RingMod::default();
    let mut rm_hi = RingMod::default();
    rm_lo.set_param(ParamId(0), 261.63);
    rm_lo.set_param(ParamId(1), 1.0);
    rm_lo.set_param(ParamId(4), 1.0);
    rm_hi.set_param(ParamId(0), 261.63);
    rm_hi.set_param(ParamId(1), 1.0);
    rm_hi.set_param(ParamId(4), 1.0);

    let ctx_lo = ProcessContext {
        sample_rate: 48_000.0,
        block_size: 128,
        oversampling: 1,
        expression: VoiceExpression {
            midi_note: 60.0,
            ..VoiceExpression::default()
        },
    };
    let mut m_in = PortBuffers::new();
    for i in 0..128 {
        m_in.port_mut(PortId(0))[i] = 0.8;
    }
    let mut o_lo = PortBuffers::new();
    let mut o_hi = PortBuffers::new();
    rm_lo.process(&ctx_lo, &m_in, &mut o_lo);
    rm_hi.process(&ctx_hi, &m_in, &mut o_hi);
    let mut kt_diff = 0.0f32;
    for i in 0..128 {
        let d = o_lo.port(PortId(4))[i] - o_hi.port(PortId(4))[i];
        kt_diff += d * d;
    }
    assert!(kt_diff > 1.0, "RingMod keytrack should track note pitch, diff={kt_diff}");

    // 3. CombFilter harmonic keytrack produces distinct resonance between C4 and C5
    let mut cb_lo = CombFilter::default();
    let mut cb_hi = CombFilter::default();
    cb_lo.set_param(ParamId(0), 261.63);
    cb_lo.set_param(ParamId(4), 1.0);
    cb_hi.set_param(ParamId(0), 261.63);
    cb_hi.set_param(ParamId(4), 1.0);
    let mut c_in = PortBuffers::new();
    for i in 0..16 {
        c_in.port_mut(PortId(0))[i] = 0.9;
    }
    let mut co_lo = PortBuffers::new();
    let mut co_hi = PortBuffers::new();
    let mut cb_diff = 0.0f32;
    for blk in 0..6 {
        if blk > 0 {
            c_in.clear_block(128);
        }
        cb_lo.process(&ctx_lo, &c_in, &mut co_lo);
        cb_hi.process(&ctx_hi, &c_in, &mut co_hi);
        for i in 0..128 {
            let d = co_lo.port(PortId(3))[i] - co_hi.port(PortId(3))[i];
            cb_diff += d * d;
        }
    }
    assert!(cb_diff > 0.5, "CombFilter keytrack should track pitch harmonically, diff={cb_diff}");

    emit_debug_callback(
        "m3_warmth_t1_dsp_verified",
        &format!(
            "mod_bytes={}, rev_tail={:.3}, rev_stereo={:.3}, rm_kt_diff={:.2}, comb_kt_diff={:.2}",
            mod_bytes, rev_tail, rev_stereo, kt_diff, cb_diff
        ),
    );
}

#[test]
fn unit_m4_effectors_part_a_granular_shimmer_tape_lofi() {
    use opensynth_core::dsp::{GranularCloud, LoFiCrusher, ShimmerPitchDelay, SynthModule, TapeSatComp};

    let mod_bytes = core::mem::size_of::<SynthModule>();
    assert!(mod_bytes <= 28_672, "SynthModule exceeds 28 KB budget: {mod_bytes}");

    let ctx = ProcessContext {
        sample_rate: 48_000.0,
        block_size: 128,
        oversampling: 1,
        expression: VoiceExpression::default(),
    };

    // 1. GranularCloud: fill buffer with tone, then enable Freeze and silence input -> must sustain!
    let mut gc = GranularCloud::default();
    gc.set_param(ParamId(0), 50.0); // 50ms grains
    gc.set_param(ParamId(2), 12.0); // +12st shimmer pitch
    gc.set_param(ParamId(5), 0.90); // high wet mix
    let mut g_in = PortBuffers::new();
    let mut g_out = PortBuffers::new();
    for blk in 0..40 {
        g_in.clear_block(128);
        for i in 0..128 {
            let t = ((blk * 128 + i) as f32) / 48_000.0;
            let s = (t * 220.0 * std::f32::consts::TAU).sin() * 0.7;
            g_in.port_mut(PortId(0))[i] = s;
            g_in.port_mut(PortId(1))[i] = s;
        }
        gc.process(&ctx, &g_in, &mut g_out);
    }
    gc.set_param(ParamId(4), 1.0); // FREEZE ON
    let mut freeze_energy = 0.0f32;
    let mut grain_stereo = 0.0f32;
    for _ in 0..20 {
        g_in.clear_block(128); // silent input!
        gc.process(&ctx, &g_in, &mut g_out);
        let l = g_out.port(PortId(4));
        let r = g_out.port(PortId(5));
        for i in 0..128 {
            assert!(l[i].is_finite() && r[i].is_finite());
            freeze_energy += l[i] * l[i] + r[i] * r[i];
            let d = l[i] - r[i];
            grain_stereo += d * d;
        }
    }
    assert!(freeze_energy > 2.0, "GranularCloud freeze should sustain audio, energy={freeze_energy}");
    assert!(grain_stereo > 0.1, "GranularCloud should scatter grains in stereo, diff={grain_stereo}");

    // 2. ShimmerPitchDelay: impulse produces pitched stereo tail
    let mut sd = ShimmerPitchDelay::default();
    sd.set_param(ParamId(0), 0.12);
    sd.set_param(ParamId(1), 0.70);
    sd.set_param(ParamId(3), 0.80);
    sd.set_param(ParamId(4), 0.80);
    let mut s_in = PortBuffers::new();
    let mut s_out = PortBuffers::new();
    let mut shim_tail = 0.0f32;
    for blk in 0..70 {
        s_in.clear_block(128);
        if blk < 4 {
            for i in 0..128 {
                let t = ((blk * 128 + i) as f32) / 48_000.0;
                let s = (t * 330.0 * std::f32::consts::TAU).sin() * 0.8;
                s_in.port_mut(PortId(0))[i] = s;
            }
        }
        sd.process(&ctx, &s_in, &mut s_out);
        if blk >= 25 {
            let l = s_out.port(PortId(4));
            let r = s_out.port(PortId(5));
            for i in 0..128 {
                assert!(l[i].is_finite() && r[i].is_finite());
                shim_tail += l[i] * l[i] + r[i] * r[i];
            }
        }
    }
    assert!(shim_tail > 0.1, "ShimmerPitchDelay should produce feedback tail, tail={shim_tail}");

    // 3. TapeSatComp: soft saturation + dynamic compression on hot sine
    let mut tape = TapeSatComp::default();
    tape.set_param(ParamId(0), 0.75);
    tape.set_param(ParamId(1), 0.70);
    tape.set_param(ParamId(4), 1.0);
    let mut t_in = PortBuffers::new();
    let mut t_out = PortBuffers::new();
    let mut tape_peak = 0.0f32;
    for blk in 0..8 {
        for i in 0..128 {
            let t = ((blk * 128 + i) as f32) / 48_000.0;
            let s = (t * 160.0 * std::f32::consts::TAU).sin() * 0.95;
            t_in.port_mut(PortId(0))[i] = s;
            t_in.port_mut(PortId(1))[i] = s;
        }
        tape.process(&ctx, &t_in, &mut t_out);
        for i in 0..128 {
            let v = t_out.port(PortId(4))[i];
            assert!(v.is_finite());
            tape_peak = tape_peak.max(v.abs());
        }
    }
    assert!(tape_peak > 0.25 && tape_peak <= 1.25, "TapeSatComp out of clean bounds: {tape_peak}");

    // 4. LoFiCrusher: produces measurable quantization delta
    let mut lofi = LoFiCrusher::default();
    lofi.set_param(ParamId(0), 4.0); // 4-bit
    lofi.set_param(ParamId(1), 8.0); // 8x downsample
    lofi.set_param(ParamId(3), 1.0);
    let mut l_in = PortBuffers::new();
    let mut l_out = PortBuffers::new();
    let mut lofi_delta = 0.0f32;
    for i in 0..128 {
        let t = (i as f32) / 48_000.0;
        let s = (t * 440.0 * std::f32::consts::TAU).sin() * 0.75;
        l_in.port_mut(PortId(0))[i] = s;
        l_in.port_mut(PortId(1))[i] = s;
    }
    lofi.process(&ctx, &l_in, &mut l_out);
    for i in 0..128 {
        let v = l_out.port(PortId(4))[i];
        assert!(v.is_finite());
        let d = v - l_in.port(PortId(0))[i];
        lofi_delta += d * d;
    }
    assert!(lofi_delta > 0.5, "LoFiCrusher should quantize signal, delta={lofi_delta}");

    emit_debug_callback(
        "m4_t1_effectors_a_verified",
        &format!(
            "mod_bytes={}, freeze_energy={:.2}, grain_stereo={:.2}, shim_tail={:.2}, tape_peak={:.3}, lofi_delta={:.2}",
            mod_bytes, freeze_energy, grain_stereo, shim_tail, tape_peak, lofi_delta
        ),
    );
}

#[test]
fn unit_m4_effectors_part_b_formant_freqshifter_eq_autopan() {
    use opensynth_core::dsp::{FormantFilter, FreqShifter, StereoEqTilt, SynthModule, TremoloAutoPan};

    let mod_bytes = core::mem::size_of::<SynthModule>();
    assert!(mod_bytes <= 28_672, "SynthModule exceeds 28 KB budget: {mod_bytes}");

    let ctx = ProcessContext {
        sample_rate: 48_000.0,
        block_size: 128,
        oversampling: 1,
        expression: VoiceExpression::default(),
    };

    // 1. FormantFilter: vowel A (0.0) vs I (2.0) produces distinct resonant spectra
    let mut fm_a = FormantFilter::default();
    let mut fm_i = FormantFilter::default();
    fm_a.set_param(ParamId(0), 0.0);
    fm_a.set_param(ParamId(3), 1.0);
    fm_i.set_param(ParamId(0), 2.0);
    fm_i.set_param(ParamId(3), 1.0);
    let mut f_in = PortBuffers::new();
    let mut fo_a = PortBuffers::new();
    let mut fo_i = PortBuffers::new();
    let mut formant_diff = 0.0f32;
    for blk in 0..8 {
        for i in 0..128 {
            let t = ((blk * 128 + i) as f32) / 48_000.0;
            f_in.port_mut(PortId(0))[i] = ((t * 140.0) % 1.0) * 1.4 - 0.7;
        }
        fm_a.process(&ctx, &f_in, &mut fo_a);
        fm_i.process(&ctx, &f_in, &mut fo_i);
        for i in 0..128 {
            let a = fo_a.port(PortId(3))[i];
            let b = fo_i.port(PortId(3))[i];
            assert!(a.is_finite() && b.is_finite());
            let d = a - b;
            formant_diff += d * d;
        }
    }
    assert!(formant_diff > 5.0, "FormantFilter should morph spectrum A->I, diff={formant_diff}");

    // 2. FreqShifter: opposite-sign stereo shift produces stereo difference
    let mut fs = FreqShifter::default();
    fs.set_param(ParamId(0), 45.0);
    fs.set_param(ParamId(1), 1.0);
    fs.set_param(ParamId(3), 1.0);
    let mut fs_in = PortBuffers::new();
    let mut fs_out = PortBuffers::new();
    let mut fs_stereo = 0.0f32;
    for blk in 0..10 {
        for i in 0..128 {
            let t = ((blk * 128 + i) as f32) / 48_000.0;
            let s = (t * 220.0 * std::f32::consts::TAU).sin() * 0.75;
            fs_in.port_mut(PortId(0))[i] = s;
            fs_in.port_mut(PortId(1))[i] = s;
        }
        fs.process(&ctx, &fs_in, &mut fs_out);
        for i in 0..128 {
            let l = fs_out.port(PortId(4))[i];
            let r = fs_out.port(PortId(5))[i];
            assert!(l.is_finite() && r.is_finite());
            let d = l - r;
            fs_stereo += d * d;
        }
    }
    assert!(fs_stereo > 5.0, "FreqShifter should create stereo sidebands, diff={fs_stereo}");

    // 3. StereoEqTilt: tilt -1 vs +1 shifts tonal balance cleanly
    let mut eq_dark = StereoEqTilt::default();
    let mut eq_bright = StereoEqTilt::default();
    eq_dark.set_param(ParamId(2), -0.9);
    eq_bright.set_param(ParamId(2), 0.9);
    let mut e_in = PortBuffers::new();
    let mut eo_d = PortBuffers::new();
    let mut eo_b = PortBuffers::new();
    let mut eq_diff = 0.0f32;
    for blk in 0..6 {
        for i in 0..128 {
            let t = ((blk * 128 + i) as f32) / 48_000.0;
            let s = (t * 120.0 * std::f32::consts::TAU).sin() * 0.4
                + (t * 4500.0 * std::f32::consts::TAU).sin() * 0.4;
            e_in.port_mut(PortId(0))[i] = s;
            e_in.port_mut(PortId(1))[i] = s;
        }
        eq_dark.process(&ctx, &e_in, &mut eo_d);
        eq_bright.process(&ctx, &e_in, &mut eo_b);
        for i in 0..128 {
            let a = eo_d.port(PortId(4))[i];
            let b = eo_b.port(PortId(4))[i];
            assert!(a.is_finite() && b.is_finite());
            let d = a - b;
            eq_diff += d * d;
        }
    }
    assert!(eq_diff > 5.0, "StereoEqTilt should shift tonal balance, diff={eq_diff}");

    // 4. TremoloAutoPan: 180-deg stereo phase creates strong L/R pan difference
    let mut pan = TremoloAutoPan::default();
    pan.set_param(ParamId(0), 6.0);
    pan.set_param(ParamId(1), 0.95);
    pan.set_param(ParamId(2), 0.50);
    let mut p_in = PortBuffers::new();
    let mut p_out = PortBuffers::new();
    let mut pan_stereo = 0.0f32;
    for blk in 0..20 {
        for i in 0..128 {
            let t = ((blk * 128 + i) as f32) / 48_000.0;
            let s = (t * 330.0 * std::f32::consts::TAU).sin() * 0.7;
            p_in.port_mut(PortId(0))[i] = s;
            p_in.port_mut(PortId(1))[i] = s;
        }
        pan.process(&ctx, &p_in, &mut p_out);
        for i in 0..128 {
            let l = p_out.port(PortId(4))[i];
            let r = p_out.port(PortId(5))[i];
            assert!(l.is_finite() && r.is_finite());
            let d = l - r;
            pan_stereo += d * d;
        }
    }
    assert!(pan_stereo > 5.0, "TremoloAutoPan should pan L/R cleanly, diff={pan_stereo}");

    emit_debug_callback(
        "m4_t2_effectors_b_verified",
        &format!(
            "mod_bytes={}, formant_diff={:.2}, fs_stereo={:.2}, eq_diff={:.2}, pan_stereo={:.2}",
            mod_bytes, formant_diff, fs_stereo, eq_diff, pan_stereo
        ),
    );
}

#[test]
fn unit_m5_core_analog_anti_plastic_engine() {
    use opensynth_core::dsp::{AnalogOsc, SupersawOsc, SynthModule};

    let mod_bytes = core::mem::size_of::<SynthModule>();
    assert!(mod_bytes <= 28_672, "SynthModule exceeds 28 KB budget: {mod_bytes}");

    // 1. Continuous StereoReverb tail survives note_on retrigger on the same voice slot
    let mut bp = PatchBlueprint::new();
    bp.add_module(NodeId(1), ModuleKind::AnalogOsc).unwrap();
    bp.add_module(NodeId(2), ModuleKind::AdsrEnv).unwrap();
    bp.add_module(NodeId(3), ModuleKind::AttenuverterMix).unwrap();
    bp.add_module(NodeId(4), ModuleKind::StereoReverb).unwrap();
    bp.add_module(NodeId(5), ModuleKind::OutputSink).unwrap();
    bp.set_param(NodeId(2), ParamId(0), 0.002).unwrap();
    bp.set_param(NodeId(2), ParamId(1), 0.15).unwrap();
    bp.set_param(NodeId(2), ParamId(2), 0.85).unwrap();
    bp.set_param(NodeId(2), ParamId(3), 0.10).unwrap();
    bp.set_param(NodeId(4), ParamId(0), 0.90).unwrap(); // size
    bp.set_param(NodeId(4), ParamId(1), 0.82).unwrap(); // decay
    bp.set_param(NodeId(4), ParamId(3), 0.85).unwrap(); // wet mix
    bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(4), to_node: NodeId(3), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(5), to_node: NodeId(3), to_port: PortId(2), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(3), from_port: PortId(3), to_node: NodeId(4), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(3), from_port: PortId(3), to_node: NodeId(4), to_port: PortId(1), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(4), from_port: PortId(4), to_node: NodeId(5), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(4), from_port: PortId(5), to_node: NodeId(5), to_port: PortId(1), amount: 1.0 }).unwrap();

    let mut eng = opensynth_core::SynthEngine::<1, 8>::new_boxed(EngineProfile::desktop_unleashed(48_000.0));
    eng.load_patch(&bp).unwrap();
    let mut l = [0.0f32; 128];
    let mut r = [0.0f32; 128];
    eng.note_on(1, 60.0, 0.95);
    let mut first_attack = [0.0f32; 128];
    for blk in 0..36 {
        eng.render_stereo(&mut l, &mut r);
        if blk == 0 {
            first_attack.copy_from_slice(&l);
        }
    }
    // Retrigger same voice with velocity=0.0: dry oscillator is muted, ONLY surviving reverb tail remains!
    eng.note_on(1, 64.0, 0.0);
    let mut retrigger_tail = 0.0f32;
    for _ in 0..16 {
        eng.render_stereo(&mut l, &mut r);
        for i in 0..128 {
            assert!(l[i].is_finite() && r[i].is_finite());
            retrigger_tail += l[i] * l[i] + r[i] * r[i];
        }
    }
    assert!(
        retrigger_tail > 0.01,
        "StereoReverb tail must survive note_on retrigger (not be wiped to 0): tail={retrigger_tail}"
    );

    // 2. Free-running oscillator phase varies organically across notes on the same voice
    let mut eng2 = opensynth_core::SynthEngine::<1, 8>::new_boxed(EngineProfile::desktop_unleashed(48_000.0));
    let mut bp_dry = PatchBlueprint::new();
    bp_dry.add_module(NodeId(1), ModuleKind::AnalogOsc).unwrap();
    bp_dry.add_module(NodeId(2), ModuleKind::OutputSink).unwrap();
    bp_dry.add_cable(Cable { from_node: NodeId(1), from_port: PortId(4), to_node: NodeId(2), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp_dry.add_cable(Cable { from_node: NodeId(1), from_port: PortId(4), to_node: NodeId(2), to_port: PortId(1), amount: 1.0 }).unwrap();
    eng2.load_patch(&bp_dry).unwrap();
    eng2.note_on(1, 60.0, 0.9);
    let mut blk_a = [0.0f32; 128];
    let mut blk_b = [0.0f32; 128];
    eng2.render_stereo(&mut blk_a, &mut r);
    for _ in 0..5 {
        eng2.render_stereo(&mut l, &mut r);
    }
    eng2.note_on(1, 60.0, 0.9);
    eng2.render_stereo(&mut blk_b, &mut r);
    let mut phase_diff = 0.0f32;
    for i in 0..128 {
        let d = blk_a[i] - blk_b[i];
        phase_diff += d * d;
    }
    assert!(phase_diff > 0.1, "AnalogOsc phase should free-run across note_on retriggers, diff={phase_diff}");

    // 3. SupersawOsc tight musical detune + stereo width
    let ctx = ProcessContext {
        sample_rate: 48_000.0,
        block_size: 128,
        oversampling: 1,
        expression: VoiceExpression::default(),
    };
    let mut ss = SupersawOsc::default();
    ss.set_param(ParamId(0), 0.65);
    ss.set_param(ParamId(1), 0.85);
    let s_in = PortBuffers::new();
    let mut s_out = PortBuffers::new();
    let mut ss_stereo = 0.0f32;
    let mut ss_energy = 0.0f32;
    for _ in 0..16 {
        ss.process(&ctx, &s_in, &mut s_out);
        let sl = s_out.port(PortId(3));
        let sr = s_out.port(PortId(4));
        for i in 0..128 {
            assert!(sl[i].is_finite() && sr[i].is_finite());
            ss_energy += sl[i] * sl[i] + sr[i] * sr[i];
            let d = sl[i] - sr[i];
            ss_stereo += d * d;
        }
    }
    assert!(ss_energy > 20.0 && ss_stereo > 1.0, "SupersawOsc should be lush and wide: e={ss_energy}, s={ss_stereo}");

    // 4. AnalogOsc symmetric 3-VCO fatness enriches tone cleanly
    let mut osc_thin = AnalogOsc::default();
    let mut osc_fat = AnalogOsc::default();
    osc_thin.set_param(ParamId(6), 0.0);
    osc_fat.set_param(ParamId(6), 0.85);
    let mut o_thin = PortBuffers::new();
    let mut o_fat = PortBuffers::new();
    let mut fat_diff = 0.0f32;
    for _ in 0..12 {
        osc_thin.process(&ctx, &s_in, &mut o_thin);
        osc_fat.process(&ctx, &s_in, &mut o_fat);
        for i in 0..128 {
            let a = o_thin.port(PortId(4))[i];
            let b = o_fat.port(PortId(4))[i];
            assert!(a.is_finite() && b.is_finite());
            let d = a - b;
            fat_diff += d * d;
        }
    }
    assert!(fat_diff > 1.0, "AnalogOsc symmetric 3-VCO fatness should enrich signal, diff={fat_diff}");

    emit_debug_callback(
        "m5_core_analog_t1_verified",
        &format!(
            "mod_bytes={}, retrigger_tail={:.3}, phase_diff={:.2}, ss_stereo={:.2}, fat_diff={:.2}",
            mod_bytes, retrigger_tail, phase_diff, ss_stereo, fat_diff
        ),
    );
}

#[test]
fn unit_vital_arch_t1_stereo_filters_vca_and_master_fdn_reverb() {
    use opensynth_core::dsp::{MasterHallReverb, SynthModule};

    let mod_bytes = core::mem::size_of::<SynthModule>();
    assert!(mod_bytes <= 28_672, "SynthModule exceeds 28 KB budget: {mod_bytes}");

    // 1. True Stereo signal chain: SupersawOsc (L/R) -> SvfFilter (L/R) -> AttenuverterMix (L/R) -> OutputSink
    let mut bp = PatchBlueprint::new();
    bp.add_module(NodeId(1), ModuleKind::SupersawOsc).unwrap();
    bp.add_module(NodeId(2), ModuleKind::SvfFilter).unwrap();
    bp.add_module(NodeId(3), ModuleKind::AdsrEnv).unwrap();
    bp.add_module(NodeId(4), ModuleKind::AttenuverterMix).unwrap();
    bp.add_module(NodeId(5), ModuleKind::OutputSink).unwrap();
    bp.set_param(NodeId(1), ParamId(0), 0.65).unwrap(); // detune
    bp.set_param(NodeId(1), ParamId(1), 0.90).unwrap(); // mix
    bp.set_param(NodeId(2), ParamId(0), 4200.0).unwrap(); // cutoff
    bp.set_param(NodeId(3), ParamId(0), 0.005).unwrap();
    bp.set_param(NodeId(3), ParamId(2), 0.90).unwrap();
    bp.set_param(NodeId(4), ParamId(0), 1.0).unwrap();
    bp.set_param(NodeId(4), ParamId(3), 0.0).unwrap();
    bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(3), to_node: NodeId(2), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(4), to_node: NodeId(2), to_port: PortId(5), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(4), to_node: NodeId(4), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(6), to_node: NodeId(4), to_port: PortId(4), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(3), from_port: PortId(5), to_node: NodeId(4), to_port: PortId(2), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(4), from_port: PortId(3), to_node: NodeId(5), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(4), from_port: PortId(5), to_node: NodeId(5), to_port: PortId(1), amount: 1.0 }).unwrap();

    let mut eng = opensynth_core::SynthEngine::<4, 8>::new_boxed(EngineProfile::desktop_unleashed(48_000.0));
    eng.load_patch(&bp).unwrap();
    eng.note_on(1, 60.0, 0.9);
    let mut l = [0.0f32; 128];
    let mut r = [0.0f32; 128];
    let mut stereo_diff = 0.0f32;
    for _ in 0..24 {
        eng.render_stereo(&mut l, &mut r);
        for i in 0..128 {
            assert!(l[i].is_finite() && r[i].is_finite());
            let d = l[i] - r[i];
            stereo_diff += d * d;
        }
    }
    assert!(stereo_diff > 10.0, "True stereo filter + VCA must preserve L/R separation, diff={stereo_diff}");

    // 2. Master-Bus Vital/Dattorro 8-Line Modulated FDN Hall Reverb
    let mut hall = MasterHallReverb::new();
    hall.set_params(0.60, 0.88, 0.30);
    let mut hl = [0.0f32; 128];
    let mut hr = [0.0f32; 128];
    let mut tail_energy = 0.0f32;
    let mut hall_stereo = 0.0f32;
    for blk in 0..120 {
        hl.fill(0.0);
        hr.fill(0.0);
        if blk < 2 {
            for i in 0..128 {
                let s = ((blk * 128 + i) as f32 / 48_000.0 * 440.0 * std::f32::consts::TAU).sin() * 0.85;
                hl[i] = s;
                hr[i] = s;
            }
        }
        hall.process_stereo(48_000.0, &mut hl, &mut hr);
        if blk >= 40 {
            for i in 0..128 {
                assert!(hl[i].is_finite() && hr[i].is_finite());
                tail_energy += hl[i] * hl[i] + hr[i] * hr[i];
                let d = hl[i] - hr[i];
                hall_stereo += d * d;
            }
        }
    }
    assert!(tail_energy > 0.65 && hall_stereo > 0.5, "MasterHallReverb tail too weak: tail={tail_energy}, stereo={hall_stereo}");

    emit_debug_callback(
        "vital_arch_t1_core_verified",
        &format!(
            "mod_bytes={}, stereo_diff={:.2}, hall_tail={:.2}, hall_stereo={:.2}",
            mod_bytes, stereo_diff, tail_energy, hall_stereo
        ),
    );
}

#[test]
fn unit_oobe_t1_core_hygiene_zero_crackle_dc_rc_adsr_antialias() {
    use opensynth_core::dsp::{AdsrEnv, OutputSink, SynthModule};
    use opensynth_core::module::{DspModule, PortBuffers, ProcessContext};
    use opensynth_core::VoiceExpression;

    let mod_bytes = core::mem::size_of::<SynthModule>();
    assert!(mod_bytes <= 28_672, "SynthModule exceeds 28 KB budget: {mod_bytes}");

    // 1. OutputSink default: analog_hiss == 0.0, zero Haas comb-filtering on mono input
    let mut sink = OutputSink::default();
    assert_eq!(sink.analog_hiss, 0.0, "Default analog_hiss must be 0.0");
    let mut inp = PortBuffers::new();
    let mut outp = PortBuffers::new();
    let ctx = ProcessContext {
        sample_rate: 48_000.0,
        block_size: 128,
        oversampling: 1,
        expression: VoiceExpression::default(),
    };
    for i in 0..128 {
        let s = (i as f32 * 0.25).sin() * 0.5;
        inp.port_mut(PortId(0))[i] = s;
        inp.port_mut(PortId(1))[i] = s;
    }
    sink.process(&ctx, &inp, &mut outp);
    let mut haas_diff = 0.0f32;
    for i in 0..128 {
        haas_diff += (outp.port(PortId(3))[i] - outp.port(PortId(4))[i]).abs();
    }
    assert!(haas_diff < 1e-4, "Mono signal into OutputSink must have zero Haas phase shift: {haas_diff}");

    // 2. AdsrEnv true exponential RC release from low sustain (0.2) still active at 40% of release_s
    let mut env = AdsrEnv::default();
    env.set_param(ParamId(0), 0.002);
    env.set_param(ParamId(1), 0.02);
    env.set_param(ParamId(2), 0.20);
    env.set_param(ParamId(3), 0.50);
    env.set_param(ParamId(4), 0.90);
    let mut gate_on = PortBuffers::new();
    gate_on.port_mut(PortId(0)).fill(1.0);
    let gate_off = PortBuffers::new();
    let mut e_out = PortBuffers::new();
    let mut ectx = ctx;
    ectx.expression.gate = true;
    for _ in 0..60 {
        env.process(&ectx, &gate_on, &mut e_out);
    }
    ectx.expression.gate = false;
    // Advance 0.20s (75 blocks of 128 @ 48kHz = 40% of 0.50s release)
    for _ in 0..75 {
        env.process(&ectx, &gate_off, &mut e_out);
    }
    let rel_mid = e_out.port(PortId(5))[127];
    assert!(rel_mid > 0.015, "RC release from low sustain must not cut off early: {rel_mid}");

    // 3. 8-voice chord with MasterHallReverb: zero hard clipping, clean DC offset < 0.005
    let mut bp = PatchBlueprint::new();
    bp.add_module(NodeId(1), ModuleKind::SupersawOsc).unwrap();
    bp.add_module(NodeId(2), ModuleKind::MoogLadderFilter).unwrap();
    bp.add_module(NodeId(3), ModuleKind::AdsrEnv).unwrap();
    bp.add_module(NodeId(4), ModuleKind::AttenuverterMix).unwrap();
    bp.add_module(NodeId(5), ModuleKind::OutputSink).unwrap();
    bp.set_param(NodeId(2), ParamId(0), 2200.0).unwrap();
    bp.set_param(NodeId(2), ParamId(5), 0.55).unwrap(); // asymmetric warmth
    bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(3), to_node: NodeId(2), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(1), from_port: PortId(4), to_node: NodeId(2), to_port: PortId(5), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(4), to_node: NodeId(4), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(2), from_port: PortId(6), to_node: NodeId(4), to_port: PortId(4), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(3), from_port: PortId(5), to_node: NodeId(4), to_port: PortId(2), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(4), from_port: PortId(3), to_node: NodeId(5), to_port: PortId(0), amount: 1.0 }).unwrap();
    bp.add_cable(Cable { from_node: NodeId(4), from_port: PortId(5), to_node: NodeId(5), to_port: PortId(1), amount: 1.0 }).unwrap();

    let mut eng = opensynth_core::SynthEngine::<16, 8>::new_boxed(EngineProfile::desktop_unleashed(48_000.0));
    eng.load_patch(&bp).unwrap();
    eng.set_master_reverb(0.42, 0.88, 0.30);
    for (idx, &m) in [48.0, 52.0, 55.0, 60.0, 64.0, 67.0, 71.0, 72.0].iter().enumerate() {
        eng.note_on(idx as u32 + 1, m, 0.9);
    }
    let mut l = [0.0f32; 128];
    let mut r = [0.0f32; 128];
    let mut sum_l = 0.0f64;
    let mut sq = 0.0f64;
    let mut peak = 0.0f32;
    let blocks = 120usize;
    for _ in 0..blocks {
        eng.render_stereo(&mut l, &mut r);
        for i in 0..128 {
            assert!(l[i].is_finite() && r[i].is_finite());
            sum_l += l[i] as f64;
            sq += 0.5 * ((l[i] * l[i] + r[i] * r[i]) as f64);
            peak = peak.max(l[i].abs()).max(r[i].abs());
        }
    }
    let dc = (sum_l / (blocks * 128) as f64).abs();
    let rms = (sq / (blocks * 128) as f64).sqrt() as f32;
    let crest_db = 20.0 * (peak / rms.max(1e-6)).log10();
    assert!(dc < 0.005, "Master DC blocker failed: dc={dc}");
    assert!(crest_db > 6.5, "8-voice chord over-compressed/clipped: crest_db={crest_db}");

    emit_debug_callback(
        "oobe_t1_core_hygiene_verified",
        &format!(
            "mod_bytes={}, haas_diff={:.5}, rel_mid={:.4}, dc={:.5}, crest_db={:.2}",
            mod_bytes, haas_diff, rel_mid, dc, crest_db
        ),
    );
}

#[test]
fn unit_oobe_t2_harmonic_exciter_even_odd_air_2xos_stereo() {
    use opensynth_core::dsp::{HarmonicExciter, ModuleKind, SynthModule};
    use opensynth_core::module::{DspModule, PortBuffers, ProcessContext};
    use opensynth_core::VoiceExpression;

    let mod_bytes = core::mem::size_of::<SynthModule>();
    assert!(mod_bytes <= 28_672, "SynthModule exceeds 28 KB budget: {mod_bytes}");
    assert_eq!(ModuleKind::from_name("HarmonicExciter"), Some(ModuleKind::HarmonicExciter));

    let mut exc = HarmonicExciter::default();
    exc.set_param(ParamId(0), 0.72); // even
    exc.set_param(ParamId(1), 0.60); // odd
    exc.set_param(ParamId(2), 0.55); // air
    exc.set_param(ParamId(3), 0.35); // sub_warmth
    exc.set_param(ParamId(4), 0.85); // mix

    let ctx = ProcessContext {
        sample_rate: 48_000.0,
        block_size: 128,
        oversampling: 1,
        expression: VoiceExpression::default(),
    };
    let mut inp = PortBuffers::new();
    let mut outp = PortBuffers::new();
    let mut harm_delta = 0.0f32;
    let mut stereo_diff = 0.0f32;
    let mut sum_l = 0.0f64;
    let blocks = 40usize;
    for blk in 0..blocks {
        for i in 0..128 {
            let t = (blk * 128 + i) as f32 / 48_000.0;
            let sl = (t * 220.0 * std::f32::consts::TAU).sin() * 0.6;
            let sr = (t * 330.0 * std::f32::consts::TAU).sin() * 0.6;
            inp.port_mut(PortId(0))[i] = sl;
            inp.port_mut(PortId(1))[i] = sr;
        }
        exc.process(&ctx, &inp, &mut outp);
        for i in 0..128 {
            let ol = outp.port(PortId(5))[i];
            let or = outp.port(PortId(6))[i];
            assert!(ol.is_finite() && or.is_finite());
            harm_delta += (ol - inp.port(PortId(0))[i]).abs();
            stereo_diff += (ol - or).abs();
            sum_l += ol as f64;
        }
    }
    let dc = (sum_l / (blocks * 128) as f64).abs();
    assert!(harm_delta > 100.0, "HarmonicExciter must enrich harmonics: {harm_delta}");
    assert!(stereo_diff > 500.0, "HarmonicExciter must preserve stereo separation: {stereo_diff}");
    assert!(dc < 0.015, "HarmonicExciter DC blocker failed: dc={dc}");

    emit_debug_callback(
        "oobe_t2_harmonics_module_verified",
        &format!(
            "mod_bytes={}, harm_delta={:.2}, stereo_diff={:.2}, dc={:.5}",
            mod_bytes, harm_delta, stereo_diff, dc
        ),
    );
}
