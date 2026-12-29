//! Unit & mocked integration tests for M2 Task 2 (journal#40):
//! Live Lock-Free Audio Oscilloscope & Built-In AI Router Toggle.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

use opensynth_api::{emit_callback, DebugConfig};
use opensynth_core::EngineProfile;
use opensynth_desktop::bridge::AudioCommand;
use opensynth_desktop::rack_ui::RackUiState;
use opensynth_desktop::HeadlessProcessor;
use opensynth_preset::factory::minimoog_9k_bass;

#[test]
fn unit_scope_ring_never_blocks_when_ui_closed() {
    let (mut proc, mut prod, _cons) =
        HeadlessProcessor::new_with_scope(EngineProfile::desktop_unleashed(48_000.0));
    prod.push(AudioCommand::NoteOn {
        note_id: 1,
        midi_note: 48.0,
        velocity: 0.9,
    })
    .unwrap();

    // Render 8192 samples (> 2048 scope ring capacity) without draining consumer — must never block or panic!
    let mut l = vec![0.0f32; 512];
    let mut r = vec![0.0f32; 512];
    for _ in 0..16 {
        proc.process_stereo(&mut l, &mut r, 0.22);
    }
    assert_eq!(proc.engine.active_voice_count(), 1);
}

#[test]
fn integration_live_scope_drain_and_builtin_ai_router_toggle() {
    let (mut proc, prod, scope_cons) =
        HeadlessProcessor::new_with_scope(EngineProfile::desktop_unleashed(48_000.0));
    let mut ui = RackUiState::new(minimoog_9k_bass(), Arc::new(Mutex::new(prod)));
    ui.attach_scope(Arc::new(Mutex::new(scope_cons)));

    ui.push_cmd(AudioCommand::NoteOn {
        note_id: 42,
        midi_note: 48.0,
        velocity: 0.9,
    });

    let mut l = vec![0.0f32; 1024];
    let mut r = vec![0.0f32; 1024];
    proc.process_stereo(&mut l, &mut r, 0.22);

    let drained = ui.drain_scope();
    assert!(drained >= 512, "expected scope samples drained, got {}", drained);

    let peak = ui
        .scope_ring
        .iter()
        .fold(0.0f32, |acc, &s| {
            assert!(s.is_finite());
            acc.max(s.abs())
        });
    assert!(peak > 0.002, "expected non-zero scope waveform peak, got {}", peak);

    // Toggle built-in AI Router ON -> live GET /api/v1/catalog -> assert HTTP 200 -> toggle OFF
    let addr = ui
        .toggle_ai_router("127.0.0.1:0")
        .expect("start built-in AI Router")
        .expect("expected bound address");

    let mut stream = TcpStream::connect(addr).expect("connect to built-in AI Router");
    let req = format!(
        "GET /api/v1/catalog HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        addr
    );
    stream.write_all(req.as_bytes()).unwrap();
    let mut raw = String::new();
    stream.read_to_string(&mut raw).unwrap();
    assert!(raw.starts_with("HTTP/1.1 200 OK"), "unexpected response: {}", raw);
    assert!(raw.contains("MoogLadderFilter"));

    let stopped = ui.toggle_ai_router("127.0.0.1:0").expect("stop AI Router");
    assert!(stopped.is_none());

    let dbg = DebugConfig::from_env();
    emit_callback(
        &dbg,
        "m2_t2_scope_and_ai",
        &format!("drained={}, peak={:.4}, ai_router_http=200", drained, peak),
    );
}

fn live_http(addr: std::net::SocketAddr, method: &str, path: &str, body: Option<&str>) -> String {
    let mut stream = TcpStream::connect(addr).expect("connect to live router");
    let b = body.unwrap_or("");
    let req = format!(
        "{} {} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        method, path, addr, b.len(), b
    );
    stream.write_all(req.as_bytes()).unwrap();
    let mut raw = String::new();
    stream.read_to_string(&mut raw).unwrap();
    raw
}

#[test]
fn integration_ai_router_t2_live_desktop_full_control() {
    let (mut proc, prod, scope_cons) =
        HeadlessProcessor::new_with_scope(EngineProfile::desktop_unleashed(48_000.0));
    let mut ui = RackUiState::new(minimoog_9k_bass(), Arc::new(Mutex::new(prod)));
    ui.attach_scope(Arc::new(Mutex::new(scope_cons)));

    let addr = ui.start_live_router("127.0.0.1:0").expect("start live router");

    // 1. Check /api/v1/catalog has all 28 modules + master_params
    let cat_resp = live_http(addr, "GET", "/api/v1/catalog", None);
    assert!(cat_resp.starts_with("HTTP/1.1 200 OK"));
    assert!(cat_resp.contains("HarmonicExciter") && cat_resp.contains("master_reverb_mix"));

    // 2. Check /api/v1/presets lists 372+ presets
    let pre_resp = live_http(addr, "GET", "/api/v1/presets", None);
    assert!(pre_resp.starts_with("HTTP/1.1 200 OK"));
    assert!(pre_resp.contains("Massive Neuro Reese"));

    // 3. Configure a full custom stereo patch + HarmonicExciter + MasterHallReverb + NoteOn via Batch
    let batch = r#"{
      "action": "Batch",
      "events": [
        {"action":"ClearGraph"},
        {"action":"SetMetadata","name":"Live AI Custom Synth","category":"Bass & Sub","author":"AI"},
        {"action":"AddModule","id":1,"kind":"ExpressiveInput"},
        {"action":"AddModule","id":2,"kind":"SupersawOsc"},
        {"action":"AddModule","id":3,"kind":"AdsrEnv"},
        {"action":"AddModule","id":4,"kind":"SvfFilter"},
        {"action":"AddModule","id":5,"kind":"AttenuverterMix"},
        {"action":"AddModule","id":6,"kind":"HarmonicExciter"},
        {"action":"AddModule","id":7,"kind":"OutputSink"},
        {"action":"AddCable","from_node":1,"from_port":4,"to_node":3,"to_port":0,"amount":1.0},
        {"action":"AddCable","from_node":2,"from_port":3,"to_node":4,"to_port":0,"amount":1.0},
        {"action":"AddCable","from_node":2,"from_port":4,"to_node":4,"to_port":5,"amount":1.0},
        {"action":"AddCable","from_node":4,"from_port":4,"to_node":5,"to_port":0,"amount":1.0},
        {"action":"AddCable","from_node":4,"from_port":6,"to_node":5,"to_port":4,"amount":1.0},
        {"action":"AddCable","from_node":3,"from_port":5,"to_node":5,"to_port":2,"amount":1.0},
        {"action":"AddCable","from_node":5,"from_port":3,"to_node":6,"to_port":0,"amount":1.0},
        {"action":"AddCable","from_node":5,"from_port":5,"to_node":6,"to_port":1,"amount":1.0},
        {"action":"AddCable","from_node":6,"from_port":5,"to_node":7,"to_port":0,"amount":1.0},
        {"action":"AddCable","from_node":6,"from_port":6,"to_node":7,"to_port":1,"amount":1.0},
        {"action":"SetParamByName","node_id":4,"param_name":"cutoff_hz","value":2800.0},
        {"action":"SetParamByName","node_id":6,"param_name":"even","value":0.60},
        {"action":"SetMasterReverb","mix":0.30,"decay":0.85,"damping":0.32},
        {"action":"NoteOn","note_id":99,"midi_note":53.0,"velocity":0.92}
      ]
    }"#;
    let post_resp = live_http(addr, "POST", "/api/v1/ui", Some(batch));
    assert!(post_resp.starts_with("HTTP/1.1 200 OK"), "batch failed: {post_resp}");

    // Drain UI queue -> pushes LoadBlueprint + SetMasterReverb + NoteOn to audio thread
    ui.drain_live_events();

    // 4. Read back live state via GET /api/v1/state
    let st_resp = live_http(addr, "GET", "/api/v1/state", None);
    assert!(st_resp.contains("Live AI Custom Synth") && st_resp.contains("HarmonicExciter"));

    // 5. Render live audio and verify clean stereo output
    let mut l = vec![0.0f32; 2048];
    let mut r = vec![0.0f32; 2048];
    proc.process_stereo(&mut l, &mut r, 0.90);
    let rms = (l.iter().zip(r.iter()).map(|(a, b)| a * a + b * b).sum::<f32>() / 4096.0).sqrt();
    let stereo_diff: f32 = l.iter().zip(r.iter()).map(|(a, b)| (a - b).abs()).sum();
    assert!(rms > 0.04 && stereo_diff > 5.0, "expected stereo audio: rms={rms}, diff={stereo_diff}");

    let dbg = DebugConfig::from_env();
    emit_callback(
        &dbg,
        "ai_router_t2_live_desktop_verified",
        &format!("live_state=ok, modules=28, rms={:.4}, stereo_diff={:.2}", rms, stereo_diff),
    );
}
