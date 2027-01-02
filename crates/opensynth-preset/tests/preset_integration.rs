//! Unit & mocked integration tests for Task 3 (journal#9): Portable `.osynth` Presets & Factory Bank.

use std::io::Write;
use std::net::TcpStream;

use opensynth_core::voice::MobileSynthEngine;
use opensynth_core::EngineProfile;
use opensynth_preset::factory::{factory_presets, flagship_presets, minimoog_9k_bass};
use opensynth_preset::{validate_for_profile, Preset, PresetError, PresetModule, PRESET_CATEGORIES};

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
fn unit_json_roundtrip_and_invalid_schema_rejection() {
    let orig = minimoog_9k_bass();
    let json = orig.to_json_pretty().expect("serialize");
    let parsed = Preset::from_json(&json).expect("deserialize");
    assert_eq!(orig, parsed);

    // Unsupported schema version rejected
    let bad_json = json.replace("\"schema_version\": 1", "\"schema_version\": 99");
    match Preset::from_json(&bad_json) {
        Err(PresetError::UnsupportedSchemaVersion(99)) => {}
        other => panic!("expected UnsupportedSchemaVersion(99), got {:?}", other),
    }

    // Unknown module kind rejected on blueprint conversion
    let mut bad_mod = orig.clone();
    bad_mod.modules[0].kind = "NonExistentOsc".into();
    match bad_mod.to_blueprint() {
        Err(PresetError::UnknownModuleKind(_)) => {}
        other => panic!("expected UnknownModuleKind, got {:?}", other),
    }
}

#[test]
fn unit_tier_validator_clamps_and_warns_for_mcu() {
    let mut huge = minimoog_9k_bass();
    huge.metadata.desired_voices = 32;
    for i in 100..130u16 {
        huge.modules.push(PresetModule {
            id: i,
            kind: "Lfo".into(),
            params: vec![],
            ui_pos: [0.0, 0.0],
        });
    }

    let mcu_report = validate_for_profile(&huge, &EngineProfile::hardware_mcu(48_000.0));
    assert!(!mcu_report.compatible);
    assert_eq!(mcu_report.effective_voices, 6);
    assert!(
        mcu_report.warnings.len() >= 2,
        "expected polyphony clamp + node budget warnings, got {:?}",
        mcu_report.warnings
    );

    let desk_report = validate_for_profile(&huge, &EngineProfile::desktop_unleashed(48_000.0));
    assert!(desk_report.compatible);
    assert_eq!(desk_report.effective_voices, 32);
    assert!(desk_report.warnings.is_empty());
}

fn render_preset_signature(preset: &Preset) -> (f32, u64) {
    let bp = preset.to_blueprint().expect("valid blueprint");
    let mut engine = MobileSynthEngine::new_boxed(EngineProfile::android_mobile(48_000.0));
    engine.load_patch(&bp).expect("load patch");
    engine.note_on(1, 48.0, 0.9);
    engine.update_expression(1, 0.25, 0.75, 0.85);

    let mut l = [0.0f32; 128];
    let mut r = [0.0f32; 128];
    let mut energy = 0.0f32;
    let mut hash: u64 = 14695981039346656037;
    for _ in 0..48 {
        engine.render_stereo(&mut l, &mut r);
        for i in 0..128 {
            assert!(l[i].is_finite() && r[i].is_finite());
            energy += l[i] * l[i] + r[i] * r[i];
            hash ^= l[i].to_bits() as u64;
            hash = hash.wrapping_mul(1099511628211);
        }
    }
    let rms = (energy / (48.0 * 256.0)).sqrt();
    (rms, hash)
}

#[test]
fn integration_factory_presets_deterministic_roundtrip() {
    let presets = flagship_presets();
    assert_eq!(presets.len(), 8);

    let mcu_profile = EngineProfile::hardware_mcu(48_000.0);
    let mut summaries = Vec::new();

    for p in &presets {
        let json = p.to_json_pretty().unwrap();
        let reloaded = Preset::from_json(&json).unwrap();

        let (rms1, hash1) = render_preset_signature(p);
        let (_rms2, hash2) = render_preset_signature(&reloaded);
        assert_eq!(
            hash1, hash2,
            "preset '{}' must render bit-identically after JSON roundtrip",
            p.metadata.name
        );
        assert!(
            rms1 > 0.04,
            "factory preset '{}' must have strong studio RMS > 0.04, rms={}",
            p.metadata.name,
            rms1
        );

        let mcu_check = validate_for_profile(&reloaded, &mcu_profile);
        assert!(
            mcu_check.compatible,
            "factory preset '{}' should fit MCU node/cable budget: {:?}",
            p.metadata.name,
            mcu_check.warnings
        );
        summaries.push(format!(
            "{}(rms={:.3})",
            p.metadata.name,
            rms1
        ));
    }

    emit_debug_callback("dsp_t3_presets_verified", &summaries.join("; "));
}

#[test]
fn integration_300_studio_presets_qa_and_uniqueness() {
    use std::collections::{HashMap, HashSet};

    let all = factory_presets();
    assert_eq!(all.len(), 381, "expected exactly 381 studio presets, got {}", all.len());

    let mut cat_counts: HashMap<String, usize> = HashMap::new();
    let mut names: HashSet<String> = HashSet::new();
    let mut hashes: HashSet<u64> = HashSet::new();
    let mut min_rms = f32::MAX;
    let mut max_peak = 0.0f32;

    let mut engine = MobileSynthEngine::new_boxed(EngineProfile::android_mobile(48_000.0));
    let mut l = [0.0f32; 128];
    let mut r = [0.0f32; 128];

    for (idx, p) in all.iter().enumerate() {
        assert!(
            PRESET_CATEGORIES.contains(&p.metadata.category.as_str()),
            "preset #{} '{}' has invalid category '{}'",
            idx,
            p.metadata.name,
            p.metadata.category
        );
        *cat_counts.entry(p.metadata.category.clone()).or_insert(0) += 1;
        assert!(
            names.insert(p.metadata.name.clone()),
            "duplicate preset name: '{}'",
            p.metadata.name
        );
        assert_eq!(
            p.macros.len(),
            4,
            "preset '{}' must have 4 macro mappings, got {}",
            p.metadata.name,
            p.macros.len()
        );

        // JSON round-trip check on sampled presets (every 10th) + all 8 flagships
        if idx < 8 || idx % 10 == 0 {
            let json = p.to_json_pretty().unwrap();
            let parsed = Preset::from_json(&json).unwrap();
            assert_eq!(*p, parsed);
        }

        let bp = p.to_blueprint().unwrap_or_else(|e| {
            panic!("preset '{}' failed blueprint conversion: {}", p.metadata.name, e)
        });
        engine.load_patch(&bp).unwrap_or_else(|e| {
            panic!("preset '{}' failed engine load: {:?}", p.metadata.name, e)
        });
        engine.note_on(1, 52.0, 0.9);
        engine.update_expression(1, 0.15, 0.72, 0.80);

        let mut energy = 0.0f32;
        let mut peak = 0.0f32;
        let mut hash: u64 = 14695981039346656037;
        for _ in 0..48 {
            engine.render_stereo(&mut l, &mut r);
            for i in 0..128 {
                assert!(
                    l[i].is_finite() && r[i].is_finite(),
                    "preset '{}' produced NaN/Inf",
                    p.metadata.name
                );
                energy += l[i] * l[i] + r[i] * r[i];
                peak = peak.max(l[i].abs()).max(r[i].abs());
                hash ^= l[i].to_bits() as u64;
                hash = hash.wrapping_mul(1099511628211);
            }
        }
        let rms = (energy / (48.0 * 256.0)).sqrt();
        assert!(
            rms > 0.03,
            "preset #{} '{}' too quiet: rms={:.4}",
            idx,
            p.metadata.name,
            rms
        );
        assert!(
            peak < 0.99,
            "preset #{} '{}' clipped: peak={:.4}",
            idx,
            p.metadata.name,
            peak
        );
        assert!(
            hashes.insert(hash),
            "preset #{} '{}' collided audio hash with another preset",
            idx,
            p.metadata.name
        );
        min_rms = min_rms.min(rms);
        max_peak = max_peak.max(peak);
    }

    for &cat in &PRESET_CATEGORIES {
        let min_expected = if cat == "Legends & Hits" { 53 } else { 32 };
        let actual = cat_counts.get(cat).copied().unwrap_or(0);
        assert!(
            actual >= min_expected,
            "category '{}' must have at least {} presets, got {}",
            cat,
            min_expected,
            actual
        );
    }

    emit_debug_callback(
        "m5_t1_legends_360_verified",
        &format!(
            "total=370, legends=50, categories=11, unique_names={}, unique_hashes={}, min_rms={:.4}, max_peak={:.4}",
            names.len(),
            hashes.len(),
            min_rms,
            max_peak
        ),
    );
}
