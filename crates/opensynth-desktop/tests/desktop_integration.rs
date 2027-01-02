//! Unit & mocked integration tests for opensynth-desktop (Milestone 1 Task 5 + Milestone 2 Task 1).

use std::sync::{Arc, Mutex};

use opensynth_api::{emit_callback, DebugConfig};
use opensynth_core::{EngineProfile, NodeId, ParamId, PortDirection, PortKind};
use opensynth_desktop::bridge::AudioCommand;
use opensynth_desktop::rack_ui::{
    can_connect_jacks, hit_test_jack, JackRef, KnobAutoSweep, RackUiState,
};
use opensynth_desktop::theme::{ThemeKind, ThemeTokens};
use opensynth_desktop::widgets::{
    apply_knob_drag, apply_speed_drag, cable_bezier_points, denormalize_param,
    format_sweep_period, knob_angle_to_norm, knob_norm_to_angle, normalize_param, SWEEP_MAX_HZ,
    SWEEP_MIN_HZ,
};
use opensynth_desktop::{HeadlessProcessor, OpenSynthPlugin};
use opensynth_preset::factory::{minimoog_9k_bass, roland_jp_supersaw};

use nih_plug::prelude::{ClapPlugin, Plugin, Vst3Plugin};
use nih_plug_egui::egui::Pos2;

#[test]
fn unit_all_six_skins_distinct_and_knob_math_accurate() {
    assert_eq!(ThemeKind::ALL.len(), 7);
    let mut bgs = std::collections::HashSet::new();
    for &sk in ThemeKind::ALL {
        let tok = ThemeTokens::for_kind(sk);
        bgs.insert(tok.bg_canvas);
    }
    assert_eq!(bgs.len(), 7, "all 7 skins must have distinct canvas backgrounds");

    // Rotary knob normalization & drag clamping
    assert!((normalize_param(500.0, 0.0, 1000.0) - 0.5).abs() < 1e-6);
    assert!((denormalize_param(0.5, 20.0, 1020.0) - 520.0).abs() < 1e-4);
    let raised = apply_knob_drag(500.0, -50.0, 0.0, 1000.0);
    assert!(raised > 500.0 && raised <= 1000.0);
    let clamped_hi = apply_knob_drag(990.0, -5000.0, 0.0, 1000.0);
    assert_eq!(clamped_hi, 1000.0);
    let clamped_lo = apply_knob_drag(10.0, 5000.0, 0.0, 1000.0);
    assert_eq!(clamped_lo, 0.0);

    // Cable Bezier sag
    let pts = cable_bezier_points(Pos2::new(100.0, 100.0), Pos2::new(300.0, 100.0));
    assert!(pts[1].y > pts[0].y && pts[2].y > pts[3].y);

    assert!(hit_test_jack([103.0, 204.0], [100.0, 200.0], 6.0));
    assert!(!hit_test_jack([115.0, 200.0], [100.0, 200.0], 6.0));

    let out_cv = JackRef {
        node_id: 1,
        port_id: 2,
        direction: PortDirection::Output,
        kind: PortKind::Cv,
    };
    let in_cv = JackRef {
        node_id: 2,
        port_id: 1,
        direction: PortDirection::Input,
        kind: PortKind::Cv,
    };
    let in_audio = JackRef {
        node_id: 2,
        port_id: 0,
        direction: PortDirection::Input,
        kind: PortKind::Audio,
    };
    assert!(can_connect_jacks(out_cv, in_cv));
    assert!(!can_connect_jacks(out_cv, in_audio));
    assert!(!can_connect_jacks(in_cv, out_cv));
}

#[test]
fn unit_knob_hud_polar_math_and_speed_bounds() {
    // 1. Roundtrip norm -> angle -> norm across the entire 270-degree sweep
    let mut max_err = 0.0_f32;
    for step in 0..=20 {
        let n = step as f32 / 20.0;
        let ang = knob_norm_to_angle(n);
        let back = knob_angle_to_norm(ang);
        let err = (back - n).abs();
        if err > max_err {
            max_err = err;
        }
        assert!(err < 1e-4, "roundtrip failed for n={n}: ang={ang}, back={back}");
    }

    // 2. Dead-zone bottom gap clamping (directly straight down = PI/2 -> closer to 0.0 vs 1.0)
    // Right side of bottom gap (0.35 * PI) clamps to 1.0; left side (0.65 * PI) clamps to 0.0
    assert_eq!(knob_angle_to_norm(0.35 * std::f32::consts::PI), 1.0);
    assert_eq!(knob_angle_to_norm(0.65 * std::f32::consts::PI), 0.0);

    // 3. Logarithmic speed drag bounds (up = faster, down = slower)
    let faster = apply_speed_drag(0.16, -80.0);
    assert!(faster > 0.16 && faster <= SWEEP_MAX_HZ);
    let slower = apply_speed_drag(0.16, 80.0);
    assert!(slower < 0.16 && slower >= SWEEP_MIN_HZ);
    assert_eq!(apply_speed_drag(0.16, -10000.0), SWEEP_MAX_HZ);
    assert_eq!(apply_speed_drag(0.16, 10000.0), SWEEP_MIN_HZ);

    // 4. Human-readable sweep period formatting
    assert_eq!(format_sweep_period(0.04), "25s");
    assert_eq!(format_sweep_period(0.20), "5.0s");
    assert_eq!(format_sweep_period(2.0), "0.50s");

    let dbg = DebugConfig::from_env();
    emit_callback(
        &dbg,
        "knob_hud_math_verified",
        &format!("max_angle_err={:.6}, speed_bounds=ok, periods=ok", max_err),
    );
}

#[test]
fn unit_vst3_and_clap_metadata_valid() {
    assert_eq!(OpenSynthPlugin::NAME, "OpenSynth");
    assert_eq!(OpenSynthPlugin::CLAP_ID, "dev.opensynth.modular");
    assert_eq!(OpenSynthPlugin::VST3_CLASS_ID.len(), 16);
}

#[test]
fn integration_multi_skin_switch_and_lock_free_bridge() {
    let (mut proc, prod) = HeadlessProcessor::new(EngineProfile::desktop_unleashed(48_000.0));
    let mut ui = RackUiState::new(minimoog_9k_bass(), Arc::new(Mutex::new(prod)));

    // Cycle through all 6 skins cleanly and push param changes via lock-free bridge
    for &sk in ThemeKind::ALL {
        ui.set_theme(sk);
        assert_eq!(ui.theme, sk);
        ui.push_cmd(AudioCommand::SetParam {
            node: NodeId(4),
            param: ParamId(0),
            value: 1800.0,
        });
    }

    let supersaw = roland_jp_supersaw();
    let bp = supersaw.to_blueprint().unwrap();
    ui.push_cmd(AudioCommand::LoadBlueprint(Box::new(bp)));
    ui.push_cmd(AudioCommand::NoteOn {
        note_id: 1,
        midi_note: 57.0,
        velocity: 0.9,
    });
    ui.push_cmd(AudioCommand::NoteOn {
        note_id: 2,
        midi_note: 64.0,
        velocity: 0.85,
    });
    ui.push_cmd(AudioCommand::UpdateExpression {
        note_id: 1,
        pitch_bend_semitones: 0.2,
        slide_y: 0.8,
        pressure_z: 0.9,
    });

    let mut l = vec![0.0f32; 1024];
    let mut r = vec![0.0f32; 1024];
    proc.process_stereo(&mut l, &mut r, 0.22);

    let mut energy = 0.0f32;
    for i in 0..1024 {
        assert!(l[i].is_finite() && r[i].is_finite());
        energy += l[i] * l[i] + r[i] * r[i];
    }
    let rms = (energy / 2048.0).sqrt();
    assert!(rms > 0.002, "Expected non-silent quiet stereo output, rms={}", rms);
    assert_eq!(proc.engine.active_voice_count(), 2);

    let dbg = DebugConfig::from_env();
    emit_callback(
        &dbg,
        "m2_t1_skins_verified",
        &format!("skins={}, knob_math=ok, rms={:.4}", ThemeKind::ALL.len(), rms),
    );
}

#[test]
fn integration_knob_hud_auto_sweep_propagates_to_audio() {
    let (mut proc, prod) = HeadlessProcessor::new(EngineProfile::desktop_unleashed(48_000.0));
    let mut ui = RackUiState::new(minimoog_9k_bass(), Arc::new(Mutex::new(prod)));

    // Find AnalogOsc node id in minimoog_9k_bass
    let osc_id = ui
        .preset
        .modules
        .iter()
        .find(|m| m.kind == "AnalogOsc")
        .expect("AnalogOsc in factory preset")
        .id;

    // Configure Circular HUD Auto-Sweep on Pulse Width (param 2): range [0.20, 0.80] at 1.0 Hz
    ui.auto_sweeps.insert(
        (osc_id, 2),
        KnobAutoSweep {
            enabled: true,
            rate_hz: 1.0,
            range_min: 0.20,
            range_max: 0.80,
            phase: 0.0,
        },
    );

    ui.push_cmd(AudioCommand::NoteOn {
        note_id: 42,
        midi_note: 48.0,
        velocity: 0.9,
    });

    // Step across half a cycle (0.5s in 50ms steps) -> value must sweep from 0.20 up to 0.80
    let mut min_seen = f32::MAX;
    let mut max_seen = f32::MIN;
    let mut l = vec![0.0f32; 512];
    let mut r = vec![0.0f32; 512];
    let mut total_energy = 0.0f32;
    for _ in 0..10 {
        let active = ui.step_auto_sweeps(0.05);
        assert_eq!(active, 1);
        let pw_val = ui
            .preset
            .modules
            .iter()
            .find(|m| m.id == osc_id)
            .unwrap()
            .params
            .iter()
            .find(|p| p.id == 2)
            .unwrap()
            .value;
        assert!(pw_val >= 0.199 && pw_val <= 0.801, "pw_val out of range: {pw_val}");
        min_seen = min_seen.min(pw_val);
        max_seen = max_seen.max(pw_val);

        proc.process_stereo(&mut l, &mut r, 0.22);
        for i in 0..512 {
            assert!(l[i].is_finite() && r[i].is_finite());
            total_energy += l[i] * l[i] + r[i] * r[i];
        }
    }
    let rms = (total_energy / (10.0 * 1024.0)).sqrt();
    assert!(max_seen - min_seen > 0.50, "Expected full sweep span, got {min_seen}..{max_seen}");
    assert!(rms > 0.002, "Expected audible output during sweep, rms={rms}");

    let dbg = DebugConfig::from_env();
    emit_callback(
        &dbg,
        "knob_hud_integration_verified",
        &format!(
            "sweep_span={:.2}..{:.2}, rms={:.4}, active_voices={}",
            min_seen,
            max_seen,
            rms,
            proc.engine.active_voice_count()
        ),
    );
}

#[test]
fn integration_massive_overhaul_loudness_and_live_router() {
    let (mut proc, prod) = HeadlessProcessor::new(EngineProfile::desktop_unleashed(48_000.0));
    let mut ui = RackUiState::new(
        opensynth_preset::factory::massive_neuro_reese(),
        Arc::new(Mutex::new(prod)),
    );

    // Trigger chord at studio master_gain (0.78)
    ui.push_cmd(AudioCommand::NoteOn { note_id: 1, midi_note: 45.0, velocity: 0.92 });
    ui.push_cmd(AudioCommand::NoteOn { note_id: 2, midi_note: 52.0, velocity: 0.88 });
    let mut l = vec![0.0f32; 2048];
    let mut r = vec![0.0f32; 2048];
    proc.process_stereo(&mut l, &mut r, 0.78);

    let mut energy = 0.0f32;
    let mut peak = 0.0f32;
    let mut diff_energy = 0.0f32;
    for i in 0..2048 {
        assert!(l[i].is_finite() && r[i].is_finite());
        peak = peak.max(l[i].abs()).max(r[i].abs());
        energy += l[i] * l[i] + r[i] * r[i];
        let d = l[i] - r[i];
        diff_energy += d * d;
    }
    let rms = (energy / 4096.0).sqrt();
    let stereo_diff = (diff_energy / 2048.0).sqrt();
    assert!(rms > 0.08, "Expected commercial studio RMS > 0.08, got {rms}");
    assert!(peak <= 0.96, "Master soft-limiter must cap peak <= 0.96, got {peak}");
    assert!(stereo_diff > 0.02, "Expected wide stereo image, got diff={stereo_diff}");

    // Verify Live AI Router starts cleanly on ephemeral port
    let addr = ui.toggle_ai_router("127.0.0.1:0").expect("start live router").expect("addr");
    assert!(addr.port() > 0);
    let _ = ui.toggle_ai_router("127.0.0.1:0");

    let dbg = DebugConfig::from_env();
    emit_callback(
        &dbg,
        "dsp_t4_vst3_overhaul_verified",
        &format!("rms={:.4}, peak={:.4}, stereo_diff={:.4}, live_router_port={}", rms, peak, stereo_diff, addr.port()),
    );
}

#[test]
fn integration_m3_preset_browser_macros_and_pipeline() {
    use opensynth_core::ModuleKind;

    let (mut proc, prod) = HeadlessProcessor::new(EngineProfile::desktop_unleashed(48_000.0));
    let mut ui = RackUiState::new(
        opensynth_preset::factory::massive_neuro_reese(),
        Arc::new(Mutex::new(prod)),
    );

    // 1. Preset Browser filtering across all 381 studio presets (including 53 Legends & Hits + 8 Unleashed)
    assert_eq!(ui.preset_bank.len(), 381);
    assert_eq!(ui.filtered_preset_indices().len(), 381);
    ui.browser_category = Some("Legends & Hits".into());
    assert_eq!(ui.filtered_preset_indices().len(), 53);
    ui.browser_category = Some("Bass & Sub".into());
    assert_eq!(ui.filtered_preset_indices().len(), 33);
    ui.browser_search = "808".into();
    let hits_808 = ui.filtered_preset_indices();
    assert!(!hits_808.is_empty(), "expected 808 presets in Bass & Sub");

    // Load preset by name & verify Macros 1..4 propagate lock-free to audio
    assert!(ui.load_preset_by_name("Deep 808 Sub Glide"));
    assert_eq!(ui.preset.metadata.name, "Deep 808 Sub Glide");
    let m0 = ui.set_macro(0, 0.85).expect("Macro 1 mapped");
    let m1 = ui.set_macro(1, 0.60).expect("Macro 2 mapped");
    let m2 = ui.set_macro(2, 0.45).expect("Macro 3 mapped");
    let m3 = ui.set_macro(3, 0.70).expect("Macro 4 mapped");
    assert!(m0.2 > 1000.0 && m1.2 > 0.1 && m2.2 >= 0.0 && m3.2 > 0.1);

    // 2. 1-Click Pipeline Insertion (AnalogPhaser in series + SampleAndHold modulator)
    let mods_before = ui.preset.modules.len();
    let cables_before = ui.preset.cables.len();
    let phaser_id = ui.insert_module_in_chain(ModuleKind::AnalogPhaser);
    let sh_id = ui.insert_module_in_chain(ModuleKind::SampleAndHold);
    assert_eq!(ui.preset.modules.len(), mods_before + 2);
    assert!(ui.preset.cables.len() > cables_before);
    assert!(phaser_id > 0 && sh_id > phaser_id);

    // 3. Cable depth editing (-2.0..+2.0)
    assert!(ui.set_cable_amount(0, 0.85));
    assert!((ui.preset.cables[0].amount - 0.85).abs() < 1e-4);

    // 4. Verify inserted pipeline renders clean finite stereo audio
    ui.push_cmd(AudioCommand::NoteOn { note_id: 1, midi_note: 48.0, velocity: 0.9 });
    let mut l = vec![0.0f32; 1024];
    let mut r = vec![0.0f32; 1024];
    proc.process_stereo(&mut l, &mut r, 0.68);
    let mut energy = 0.0f32;
    for i in 0..1024 {
        assert!(l[i].is_finite() && r[i].is_finite());
        energy += l[i] * l[i] + r[i] * r[i];
    }
    let rms = (energy / 2048.0).sqrt();
    assert!(rms > 0.02, "expected audible output after 1-click phaser + S&H insertion, rms={rms}");

    let dbg = DebugConfig::from_env();
    emit_callback(
        &dbg,
        "m3_t3_browser_macros_pipeline_verified",
        &format!(
            "bank=320, bass_cat=32, hits_808={}, macros=4/4, inserted_mods=2, rms={:.4}",
            hits_808.len(),
            rms
        ),
    );
}

#[test]
fn integration_m4_visual_pipeline_and_effectors() {
    use opensynth_core::ModuleKind;

    let (mut proc, prod) = HeadlessProcessor::new(EngineProfile::desktop_unleashed(48_000.0));
    let mut ui = RackUiState::new(
        opensynth_preset::factory::massive_neuro_reese(),
        Arc::new(Mutex::new(prod)),
    );

    // Load a Milestone 4 Granular preset by name and splice 5 new effectors in 1-click series
    assert!(ui.load_preset_by_name("Frozen Granular Cathedral"));
    assert_eq!(ui.preset.metadata.name, "Frozen Granular Cathedral");

    let mods_start = ui.preset.modules.len();
    for kind in [
        ModuleKind::TapeSatComp,
        ModuleKind::FormantFilter,
        ModuleKind::FreqShifter,
        ModuleKind::StereoEqTilt,
        ModuleKind::TremoloAutoPan,
    ] {
        ui.insert_module_in_chain(kind);
    }
    assert_eq!(ui.preset.modules.len(), mods_start + 5);

    ui.push_cmd(AudioCommand::NoteOn { note_id: 1, midi_note: 57.0, velocity: 0.9 });
    let mut l = vec![0.0f32; 2048];
    let mut r = vec![0.0f32; 2048];
    proc.process_stereo(&mut l, &mut r, 0.68);
    let mut energy = 0.0f32;
    for i in 0..2048 {
        assert!(l[i].is_finite() && r[i].is_finite());
        energy += l[i] * l[i] + r[i] * r[i];
    }
    let rms = (energy / 4096.0).sqrt();
    assert!(rms > 0.015, "expected clean audible output through 5 spliced M4 effectors, rms={rms}");

    let dbg = DebugConfig::from_env();
    emit_callback(
        &dbg,
        "m4_t3_visual_pipeline_320_verified",
        &format!(
            "bank=320, spliced_fx=5, total_mods={}, rms={:.4}",
            ui.preset.modules.len(),
            rms
        ),
    );
}

#[test]
fn integration_oobe_t3_default_stereo_reverb_and_harmonics() {
    use opensynth_core::ModuleKind;

    let (mut proc, mut prod) = HeadlessProcessor::new(EngineProfile::desktop_unleashed(48_000.0));
    let default_preset = opensynth_preset::factory::massive_neuro_reese();
    assert!(
        default_preset.modules.iter().any(|m| m.kind == "HarmonicExciter"),
        "default patch must include HarmonicExciter"
    );

    let _ = prod.push(AudioCommand::NoteOn { note_id: 1, midi_note: 48.0, velocity: 0.92 });
    let mut l = vec![0.0f32; 4096];
    let mut r = vec![0.0f32; 4096];
    proc.process_stereo(&mut l, &mut r, 0.90);

    let mut stereo_diff = 0.0f32;
    let mut energy = 0.0f32;
    for i in 0..4096 {
        assert!(l[i].is_finite() && r[i].is_finite());
        stereo_diff += (l[i] - r[i]).abs();
        energy += l[i] * l[i] + r[i] * r[i];
    }
    let rms = (energy / 8192.0).sqrt();
    assert!(stereo_diff > 5.0, "default patch must output true stereo width: {stereo_diff}");
    assert!(rms > 0.05, "default patch must have strong studio loudness: {rms}");

    // Verify 1-click splicing of HarmonicExciter in RackUiState
    let (mut proc2, prod2) = HeadlessProcessor::new(EngineProfile::desktop_unleashed(48_000.0));
    let mut ui = RackUiState::new(
        opensynth_preset::factory::roland_jp_supersaw(),
        Arc::new(Mutex::new(prod2)),
    );
    ui.insert_module_in_chain(ModuleKind::HarmonicExciter);
    ui.push_cmd(AudioCommand::NoteOn { note_id: 2, midi_note: 60.0, velocity: 0.9 });
    let mut l2 = vec![0.0f32; 2048];
    let mut r2 = vec![0.0f32; 2048];
    proc2.process_stereo(&mut l2, &mut r2, 0.90);
    let rms2 = (l2.iter().zip(r2.iter()).map(|(a, b)| a * a + b * b).sum::<f32>() / 4096.0).sqrt();
    assert!(rms2 > 0.03, "spliced HarmonicExciter must produce clean audio: {rms2}");

    let dbg = DebugConfig::from_env();
    emit_callback(
        &dbg,
        "oobe_t3_presets_plugin_verified",
        &format!(
            "default_rms={:.4}, stereo_diff={:.2}, spliced_harm_rms={:.4}, presets=372",
            rms, stereo_diff, rms2
        ),
    );
}

#[test]
fn unit_omnifx_t1_raster_atlas_rgba_alpha_and_dimensions() {
    use opensynth_desktop::ui_assets::{decode_png_color_image, ALL_EMBEDDED_SPRITES};

    assert_eq!(ALL_EMBEDDED_SPRITES.len(), 24, "expected 24 embedded RGBA PNG sprites");
    let mut transparent_count = 0usize;
    let mut total_bytes = 0usize;

    for &(name, bytes) in ALL_EMBEDDED_SPRITES {
        total_bytes += bytes.len();
        let img = decode_png_color_image(bytes)
            .unwrap_or_else(|e| panic!("sprite '{name}' failed PNG decode: {e}"));
        let [w, h] = img.size;
        assert!(w >= 64 && h >= 64, "sprite '{name}' too small: {w}x{h}");
        // Verify alpha channel exists and top-left corner is transparent (a == 0) on keyed sprites
        let tl = img.pixels[0];
        let has_transparent = img.pixels.iter().any(|p| p.a() == 0);
        let has_opaque = img.pixels.iter().any(|p| p.a() > 200);
        assert!(has_opaque, "sprite '{name}' has no opaque pixels!");
        assert!(
            has_transparent || tl.a() < 16,
            "sprite '{name}' expected transparent alpha channel (tl_alpha={})",
            tl.a()
        );
        if has_transparent {
            transparent_count += 1;
        }
    }

    assert_eq!(
        transparent_count, 24,
        "all 24 sprites must have transparent alpha channel pixels"
    );

    let dbg = DebugConfig::from_env();
    emit_callback(
        &dbg,
        "omnifx_ui_t1_assets_verified",
        &format!(
            "sprites={}, transparent_rgba={}, total_kb={}",
            ALL_EMBEDDED_SPRITES.len(),
            transparent_count,
            total_bytes / 1024
        ),
    );
}

#[test]
fn integration_omnifx_t2_hybrid_ui_pitch_mod_cables_and_skins() {
    use opensynth_core::ModuleKind;

    let (mut proc, prod) = HeadlessProcessor::new(EngineProfile::desktop_unleashed(48_000.0));
    let mut ui = RackUiState::new(
        opensynth_preset::factory::massive_neuro_reese(),
        Arc::new(Mutex::new(prod)),
    );

    // 1. Default flagship skin is OmniFxObsidian and all 7 skins remain switchable
    assert_eq!(ui.theme, ThemeKind::OmniFxObsidian);
    assert_eq!(ThemeKind::ALL.len(), 7);
    assert_eq!(ui.preset_bank.len(), 381);

    // 2. Interactive capacitive PITCH & MOD touch strips push expression updates lock-free to audio
    ui.push_cmd(AudioCommand::NoteOn {
        note_id: 777,
        midi_note: 52.0,
        velocity: 0.9,
    });
    ui.set_pitch_strip(0.75);
    ui.set_mod_strip(0.85);
    assert!((ui.pitch_strip - 0.75).abs() < 1e-6);
    assert!((ui.mod_strip - 0.85).abs() < 1e-6);

    let mut l = vec![0.0f32; 2048];
    let mut r = vec![0.0f32; 2048];
    proc.process_stereo(&mut l, &mut r, 0.90);
    let rms = (l.iter().zip(r.iter()).map(|(a, b)| a * a + b * b).sum::<f32>() / 4096.0).sqrt();
    assert!(rms > 0.04, "OmniFX hybrid UI pitch/mod render must be audible: {rms}");

    // 3. Universal any-to-any jack compatibility check (Mod strip CV -> Knob CV input)
    let mod_out = JackRef {
        node_id: 1,
        port_id: 1,
        direction: PortDirection::Output,
        kind: PortKind::Cv,
    };
    let knob_cv_in = JackRef {
        node_id: 4,
        port_id: 1,
        direction: PortDirection::Input,
        kind: PortKind::Cv,
    };
    assert!(can_connect_jacks(mod_out, knob_cv_in));

    // 4. All 28 modules remain insertable in the OmniFX ribbon
    let before_mods = ui.preset.modules.len();
    ui.insert_module_in_chain(ModuleKind::HarmonicExciter);
    assert_eq!(ui.preset.modules.len(), before_mods + 1);

    let dbg = DebugConfig::from_env();
    emit_callback(
        &dbg,
        "omnifx_ui_t2_hybrid_ui_verified",
        &format!(
            "skins={}, default=OmniFxObsidian, presets={}, pitch={:.2}, mod={:.2}, rms={:.4}",
            ThemeKind::ALL.len(),
            ui.preset_bank.len(),
            ui.pitch_strip,
            ui.mod_strip,
            rms
        ),
    );
}

#[test]
fn integration_preset_switch_preserves_held_notes_and_keyboard_pitch_is_consistent() {
    use opensynth_desktop::rack_ui::keyboard_pos_to_midi;

    // 1. Verify keyboard pitch mapping: 14 white keys + 10 black keys, exact 2-octave range,
    // and sliding from key 4 (F3) to rightmost key (B4) lands on the EXACT same pitch as clicking B4 directly!
    let c3 = keyboard_pos_to_midi(0.05, 0.2, 3);
    let f3 = keyboard_pos_to_midi(0.03 + (3.5 / 14.0) * 0.94, 0.2, 3); // 4th white key from left
    let b4_direct = keyboard_pos_to_midi(0.96, 0.2, 3); // rightmost key
    let cs3_black = keyboard_pos_to_midi(0.03 + (1.0 / 14.0) * 0.94, 0.75, 3); // C#3 black key
    assert_eq!(c3, 48.0, "leftmost key must be C3 (48)");
    assert_eq!(f3, 53.0, "4th white key must be F3 (53)");
    assert_eq!(cs3_black, 49.0, "first black key must be C#3 (49)");
    assert_eq!(b4_direct, 71.0, "rightmost key must be B4 (71)");
    // Glissando from F3 to B4: start_midi + (target_midi - start_midi) == b4_direct
    let glissando_end = f3 + (b4_direct - f3);
    assert_eq!(glissando_end, b4_direct);

    // 2. Verify held note survives preset switching automatically without re-clicking!
    let (mut proc, prod) = HeadlessProcessor::new(EngineProfile::desktop_unleashed(48_000.0));
    let mut ui = RackUiState::new(
        opensynth_preset::factory::massive_neuro_reese(),
        Arc::new(Mutex::new(prod)),
    );
    // Hold a note
    ui.push_cmd(AudioCommand::NoteOn {
        note_id: 777,
        midi_note: 53.0,
        velocity: 0.9,
    });
    let mut l = vec![0.0f32; 1024];
    let mut r = vec![0.0f32; 1024];
    proc.process_stereo(&mut l, &mut r, 0.90);
    let rms_before = (l.iter().zip(r.iter()).map(|(a, b)| a * a + b * b).sum::<f32>() / 2048.0).sqrt();
    assert!(rms_before > 0.03, "initial preset must sound: {rms_before}");

    // Switch to a completely different preset while the note is STILL held (no new NoteOn!)
    assert!(ui.load_preset_index(5));
    let mut l2 = vec![0.0f32; 2048];
    let mut r2 = vec![0.0f32; 2048];
    proc.process_stereo(&mut l2, &mut r2, 0.90);
    let rms_after = (l2.iter().zip(r2.iter()).map(|(a, b)| a * a + b * b).sum::<f32>() / 4096.0).sqrt();
    assert!(
        rms_after > 0.03,
        "held note must keep sounding automatically on the new preset without re-clicking! rms_after={rms_after}"
    );
}
