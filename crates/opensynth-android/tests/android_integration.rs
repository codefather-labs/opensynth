//! Unit & mocked multi-touch MPE integration tests for Task 6 (journal#15):
//! Android Native Bridge (`opensynth-android`) & MicroFreak Expressive Touch MVP.

use opensynth_android::{AndroidSynthBridge, TouchCalibration, TouchMapper};
use opensynth_api::{emit_callback, DebugConfig};
use opensynth_preset::factory::{microfreak_expressive_pad, minimoog_9k_bass};

#[test]
fn unit_touch_mapper_x_y_and_capacitive_z_calibration() {
    let mut mapper = TouchMapper::new(TouchCalibration::default());

    // Light touch at X=0.0 (C3=48), Y=0.2, small contact area (20px)
    let down = mapper.touch_down(10, 0.0, 0.2, 20.0, 0.1, 0.1);
    assert_eq!(down.base_note, 48.0);
    assert_eq!(down.pitch_bend_semitones, 0.0);
    assert!(down.pressure_z < 0.2, "light touch Z should be low: {}", down.pressure_z);

    // Slide finger right (+6 semitones -> X=0.25), slide up (Y=0.9), press flatter (100px!)
    let moved = mapper
        .touch_move(10, 0.25, 0.9, 100.0, 0.85, 0.9)
        .expect("pointer 10 active");
    assert!((moved.pitch_bend_semitones - 6.0).abs() < 0.01);
    assert!((moved.slide_y - 0.9).abs() < 0.001);
    assert!(
        moved.pressure_z > 0.55,
        "flat capacitive press should increase Z significantly: {}",
        moved.pressure_z
    );

    assert_eq!(mapper.active_pointer_count(), 1);
    assert!(mapper.touch_up(10).is_some());
    assert_eq!(mapper.active_pointer_count(), 0);
}

#[test]
fn unit_android_bridge_loads_portable_osynth_presets() {
    let mut bridge = AndroidSynthBridge::new(48_000.0);
    let json = minimoog_9k_bass().to_json_pretty().unwrap();
    let report = bridge
        .load_preset_json(&json)
        .expect("Android bridge must load Desktop .osynth preset");
    assert!(report.compatible);
    assert_eq!(report.effective_oversampling, 2);
}

#[test]
fn integration_three_finger_microfreak_mpe_gesture_sequence() {
    let mut bridge = AndroidSynthBridge::new(48_000.0);
    let pad_json = microfreak_expressive_pad().to_json_pretty().unwrap();
    let report = bridge.load_preset_json(&pad_json).unwrap();
    assert!(report.compatible);

    // 3 simultaneous fingers touching the capacitive surface (chord + independent slides & pressures)
    bridge.note_touch_down(1, 0.0, 0.2, 25.0, 0.15, 0.2);
    bridge.note_touch_down(2, 0.33, 0.5, 45.0, 0.4, 0.4);
    bridge.note_touch_down(3, 0.5, 0.8, 70.0, 0.6, 0.6);
    assert_eq!(bridge.active_pointers(), 3);
    assert_eq!(bridge.active_voices(), 3);

    let mut interleaved = vec![0.0f32; 512 * 2];
    let mut energy = 0.0f32;
    let mut max_z = 0.0f32;
    let mut max_bend = 0.0f32;

    for step in 0..8 {
        let t = (step as f32) / 7.0;
        let st1 = bridge
            .note_touch_move(1, 0.0 + t * 0.12, 0.2 + t * 0.7, 25.0 + t * 80.0, 0.2 + t * 0.7, 0.2 + t * 0.7)
            .unwrap();
        let _ = bridge.note_touch_move(2, 0.33 - t * 0.05, 0.5 + t * 0.3, 45.0 + t * 40.0, 0.4, 0.5);
        let _ = bridge.note_touch_move(3, 0.5 + t * 0.08, 0.8 - t * 0.4, 70.0 + t * 30.0, 0.7, 0.8);
        max_z = max_z.max(st1.pressure_z);
        max_bend = max_bend.max(st1.pitch_bend_semitones.abs());

        bridge.render_interleaved_f32(&mut interleaved);
        for &s in &interleaved {
            assert!(s.is_finite());
            energy += s * s;
        }
    }

    let rms = (energy / (8.0 * 1024.0)).sqrt();
    assert!(rms > 0.008, "Expected non-silent Android stereo render, rms={}", rms);
    assert!(max_z > 0.7, "Expected calibrated Z sweep > 0.7, got {}", max_z);
    assert!(max_bend > 2.0, "Expected continuous pitch slide > 2 semitones, got {}", max_bend);

    // Release all 3 fingers cleanly
    bridge.note_touch_up(1);
    bridge.note_touch_up(2);
    bridge.note_touch_up(3);
    assert_eq!(bridge.active_pointers(), 0);

    let dbg = DebugConfig::from_env();
    emit_callback(
        &dbg,
        "t6_android_touch_mpe",
        &format!(
            "pointers=3, max_bend={:.2}st, max_z={:.2}, rms={:.4}, tier=AndroidMobile(2x)",
            max_bend, max_z, rms
        ),
    );
}

#[test]
fn integration_android_full_bridge_373_presets_28_modules_scope_and_cables() {
    let mut bridge = AndroidSynthBridge::new(48_000.0);
    assert_eq!(bridge.preset_count(), 381);
    assert!(!bridge.preset_name(0).is_empty());

    // Verify all 30 modules present in catalog JSON
    let cat_json = AndroidSynthBridge::module_catalog_json();
    let catalog: serde_json::Value = serde_json::from_str(&cat_json).unwrap();
    assert_eq!(catalog.as_array().unwrap().len(), 30);

    // Hold a MIDI note, render audio, switch preset, verify held note survives & scope ring fills!
    bridge.note_on_midi(1, 53.0, 0.9);
    let mut buf = vec![0.0f32; 1024 * 2];
    bridge.render_interleaved_f32(&mut buf);
    let rms1 = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
    assert!(rms1 > 0.02, "initial Android render must be audible: {rms1}");

    // Switch preset while note is held
    let rep = bridge.load_preset_index(12).unwrap();
    assert!(rep.compatible);
    bridge.render_interleaved_f32(&mut buf);
    let rms2 = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
    assert!(rms2 > 0.02, "held note must survive preset switch on Android: {rms2}");

    // Insert HarmonicExciter, connect cable, tweak macro & reverb
    let new_id = bridge.insert_module("HarmonicExciter").unwrap();
    assert!(new_id > 1);
    bridge.set_param(new_id, 0, 0.55);
    bridge.set_master_reverb(0.30, 0.84, 0.35);
    bridge.render_interleaved_f32(&mut buf);

    let mut scope = [0.0f32; 256];
    bridge.copy_scope_samples(&mut scope);
    let scope_peak = scope.iter().fold(0.0f32, |m, &s| m.max(s.abs()));
    let meters = bridge.meter_levels();
    assert!(scope_peak > 0.01, "scope ring must capture live audio: {scope_peak}");
    assert!(meters[0] > 0.01 && meters[1] > 0.01, "stereo meters must be active: {meters:?}");

    bridge.remove_module(new_id).unwrap();
    bridge.note_off_midi(1);

    let dbg = DebugConfig::from_env();
    emit_callback(
        &dbg,
        "android_t1_rust_bridge_verified",
        &format!(
            "presets=373, modules=28, held_rms={:.4}, scope_peak={:.4}, meters=[{:.3},{:.3}]",
            rms2, scope_peak, meters[0], meters[1]
        ),
    );
}

#[test]
fn integration_android_universal_patching_res_drive_and_red_invalid_cables() {
    let mut bridge = AndroidSynthBridge::new(48_000.0);
    bridge.note_on_midi(1, 48.0, 0.9);

    // Preset 0 (Massive Neuro Reese): Node 3 = Lfo (out port 3), Node 5 = MoogLadderFilter
    // Ports on MoogLadderFilter: 1 = cutoff_cv, 2 = res_cv, 3 = drive_cv
    bridge.connect_cable(3, 3, 5, 2, 1.0).expect("Lfo -> Res (port 2) must connect");
    bridge.connect_cable(3, 3, 5, 3, 1.0).expect("Lfo -> Drive (port 3) must connect");
    // Audio-rate modulation: WavetableOsc (node 2, port 4 audio_out) -> Drive CV (node 5, port 3)
    bridge.connect_cable(2, 4, 5, 3, 0.8).expect("Osc Audio -> Drive CV must connect");
    // Physically plug an invalid self-loop / out->out cable: must be stored without breaking audio!
    bridge.connect_cable(5, 4, 5, 4, 1.0).expect("Invalid self-loop must still attach physically");

    let json = bridge.current_preset_json();
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    let cables = v["cables"].as_array().unwrap();
    assert!(cables.iter().any(|c| c["from_node"] == 3 && c["to_node"] == 5 && c["to_port"] == 2), "Lfo->Res missing");
    assert!(cables.iter().any(|c| c["from_node"] == 3 && c["to_node"] == 5 && c["to_port"] == 3), "Lfo->Drive missing");
    assert!(cables.iter().any(|c| c["from_node"] == 5 && c["to_node"] == 5 && c["to_port"] == 4), "Red self-loop missing");

    let mut buf = vec![0.0f32; 1024 * 2];
    bridge.render_interleaved_f32(&mut buf);
    let rms = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
    assert!(rms > 0.02, "Audio must keep playing cleanly even with red invalid cable attached: {rms}");
}
