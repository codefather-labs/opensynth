//! Unit & mocked integration tests for Task 4 (journal#10): Open AI Router & Env-Gated Debug Router.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use opensynth_api::{
    emit_callback, start_server, CommandProcessor, DebugConfig, ServerConfig,
};
use opensynth_core::EngineProfile;
use opensynth_preset::Preset;

fn http_call(
    addr: SocketAddr,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Option<&str>,
) -> (u16, Vec<u8>) {
    let mut stream = TcpStream::connect(addr).expect("connect to local server");
    let body_bytes = body.map(|b| b.as_bytes()).unwrap_or(&[]);
    let auth_line = token
        .map(|t| format!("Authorization: Bearer {}\r\n", t))
        .unwrap_or_default();
    let req = format!(
        "{} {} HTTP/1.1\r\nHost: {}\r\n{}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        method,
        path,
        addr,
        auth_line,
        body_bytes.len()
    );
    stream.write_all(req.as_bytes()).unwrap();
    if !body_bytes.is_empty() {
        stream.write_all(body_bytes).unwrap();
    }
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).unwrap();
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("valid HTTP response");
    let header_str = String::from_utf8_lossy(&raw[..split]);
    let status: u16 = header_str
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    (status, raw[split + 4..].to_vec())
}

#[test]
fn unit_debug_routes_disabled_when_debug_mode_off_and_auth_enforced() {
    let proc = Arc::new(Mutex::new(CommandProcessor::new(
        EngineProfile::desktop_unleashed(48_000.0),
    )));
    // 1. Production mode: debug_mode = false -> /debug/* returns 404
    let mut srv_prod = start_server(
        Arc::clone(&proc),
        ServerConfig {
            bind_addr: "127.0.0.1:0".into(),
            api_token: Some("secret-api".into()),
            debug: DebugConfig::disabled(),
        },
    )
    .unwrap();

    let (st_dbg, _) = http_call(srv_prod.addr, "GET", "/debug/status", Some("anything"), None);
    assert_eq!(st_dbg, 404, "/debug/* must not be mounted in production");

    let (st_noauth, _) = http_call(srv_prod.addr, "GET", "/api/v1/catalog", None, None);
    assert_eq!(st_noauth, 401, "missing API bearer token must return 401");

    let (st_ok, body) = http_call(
        srv_prod.addr,
        "GET",
        "/api/v1/catalog",
        Some("secret-api"),
        None,
    );
    assert_eq!(st_ok, 200);
    let txt = String::from_utf8_lossy(&body);
    assert!(txt.contains("MoogLadderFilter") && txt.contains("AdsrEnv"));
    srv_prod.stop();
}

#[test]
fn integration_ai_router_builds_patch_and_debug_router_approves_breakpoint() {
    let mut dbg_cfg = DebugConfig::from_env();
    dbg_cfg.debug_mode = true;
    dbg_cfg.step_debug = true;
    dbg_cfg.bearer_token = "test-debug-token".into();

    let proc = Arc::new(Mutex::new(CommandProcessor::new(
        EngineProfile::desktop_unleashed(48_000.0),
    )));
    let mut srv = start_server(
        Arc::clone(&proc),
        ServerConfig {
            bind_addr: "127.0.0.1:0".into(),
            api_token: None,
            debug: dbg_cfg.clone(),
        },
    )
    .unwrap();

    // Unauthorized debug call rejected
    let (st_unauth, _) = http_call(srv.addr, "GET", "/debug/status", Some("wrong"), None);
    assert_eq!(st_unauth, 401);

    // AI Agent workflow over HTTP: Clear -> Add modules -> Connect LFO->ADSR Attack -> Render WAV -> Export .osynth
    let cmds = [
        r#"{"cmd":"ClearGraph"}"#,
        r#"{"cmd":"AddModule","id":1,"kind":"ExpressiveInput","ui_pos":[10,10]}"#,
        r#"{"cmd":"AddModule","id":2,"kind":"AnalogOsc","ui_pos":[100,10]}"#,
        r#"{"cmd":"AddModule","id":3,"kind":"Lfo","ui_pos":[100,120]}"#,
        r#"{"cmd":"AddModule","id":4,"kind":"AdsrEnv","ui_pos":[220,120]}"#,
        r#"{"cmd":"AddModule","id":5,"kind":"MoogLadderFilter","ui_pos":[220,10]}"#,
        r#"{"cmd":"AddModule","id":6,"kind":"AttenuverterMix","ui_pos":[340,10]}"#,
        r#"{"cmd":"AddModule","id":7,"kind":"OutputSink","ui_pos":[460,10]}"#,
        // Gate -> ADSR, LFO -> ADSR Attack knob!
        r#"{"cmd":"ConnectCable","from_node":1,"from_port":4,"to_node":4,"to_port":0,"amount":1.0}"#,
        r#"{"cmd":"ConnectCable","from_node":3,"from_port":2,"to_node":4,"to_port":1,"amount":0.1}"#,
        // Audio: Osc -> MoogLadder -> VCA -> Output
        r#"{"cmd":"ConnectCable","from_node":2,"from_port":4,"to_node":5,"to_port":0,"amount":1.0}"#,
        r#"{"cmd":"ConnectCable","from_node":5,"from_port":4,"to_node":6,"to_port":0,"amount":1.0}"#,
        r#"{"cmd":"ConnectCable","from_node":4,"from_port":5,"to_node":6,"to_port":2,"amount":1.0}"#,
        r#"{"cmd":"ConnectCable","from_node":6,"from_port":3,"to_node":7,"to_port":0,"amount":1.0}"#,
        r#"{"cmd":"SetParam","node_id":5,"param_id":0,"value":1600.0}"#,
    ];

    for c in &cmds {
        let (st, resp) = http_call(srv.addr, "POST", "/api/v1/command", None, Some(c));
        assert_eq!(st, 200, "cmd failed: {} -> {}", c, String::from_utf8_lossy(&resp));
        assert!(
            String::from_utf8_lossy(&resp).contains("\"status\":\"Ok\""),
            "expected Ok for {}, got {}",
            c,
            String::from_utf8_lossy(&resp)
        );
    }

    // Export preset via GET /api/v1/preset
    let (st_preset, preset_bytes) = http_call(srv.addr, "GET", "/api/v1/preset", None, None);
    assert_eq!(st_preset, 200);
    let exported = Preset::from_json(&String::from_utf8_lossy(&preset_bytes)).unwrap();
    assert_eq!(exported.modules.len(), 7);
    assert_eq!(exported.cables.len(), 6);

    // Render WAV preview via POST /api/v1/render
    let (st_wav, wav_bytes) = http_call(
        srv.addr,
        "POST",
        "/api/v1/render",
        None,
        Some(r#"{"midi_note":48.0,"duration_secs":0.2}"#),
    );
    assert_eq!(st_wav, 200);
    assert_eq!(&wav_bytes[0..4], b"RIFF");
    assert_eq!(&wav_bytes[8..12], b"WAVE");
    assert!(wav_bytes.len() > 10_000);

    emit_callback(
        &dbg_cfg,
        "t4_ai_router_patch",
        &format!(
            "commands={}, preset_bytes={}, wav_bytes={}",
            cmds.len(),
            preset_bytes.len(),
            wav_bytes.len()
        ),
    );

    // Verify anti-flood debug breakpoint pause -> /debug/status -> /debug/approve -> resume
    let gate_clone = Arc::clone(&srv.debug_gate);
    let cfg_clone = dbg_cfg.clone();
    let waiter = thread::spawn(move || {
        gate_clone.pause_until_approved(&cfg_clone, "ai_patch_compiled", Duration::from_secs(5))
    });

    // Wait briefly for waiter thread to enter paused state
    thread::sleep(Duration::from_millis(40));
    let (st_status, status_body) = http_call(
        srv.addr,
        "GET",
        "/debug/status",
        Some("test-debug-token"),
        None,
    );
    assert_eq!(st_status, 200);
    let status_txt = String::from_utf8_lossy(&status_body);
    assert!(
        status_txt.contains("\"paused\":true") && status_txt.contains("ai_patch_compiled"),
        "expected paused breakpoint, got {}",
        status_txt
    );

    let (st_app, app_body) = http_call(
        srv.addr,
        "POST",
        "/debug/approve",
        Some("test-debug-token"),
        None,
    );
    assert_eq!(st_app, 200);
    assert!(String::from_utf8_lossy(&app_body).contains("\"approved\":true"));

    let resumed = waiter.join().unwrap();
    assert!(resumed, "breakpoint should resume after /debug/approve");

    emit_callback(
        &dbg_cfg,
        "t4_debug_approve",
        "breakpoint=ai_patch_compiled paused->approved->resumed",
    );

    srv.stop();
}

#[test]
fn integration_ai_router_t1_full_28_module_coverage_and_batch() {
    let proc = Arc::new(Mutex::new(CommandProcessor::new(
        EngineProfile::desktop_unleashed(48_000.0),
    )));
    let mut srv = start_server(
        Arc::clone(&proc),
        ServerConfig {
            bind_addr: "127.0.0.1:0".into(),
            api_token: None,
            debug: DebugConfig::disabled(),
        },
    )
    .unwrap();

    // 1. Verify /api/v1/catalog exposes ALL 28 modules including HarmonicExciter + master_params
    let (st_cat, cat_bytes) = http_call(srv.addr, "GET", "/api/v1/catalog", None, None);
    assert_eq!(st_cat, 200);
    let cat_txt = String::from_utf8_lossy(&cat_bytes);
    assert!(cat_txt.contains("HarmonicExciter"));
    assert!(cat_txt.contains("TubeSaturator8x"));
    assert!(cat_txt.contains("ModalResonator"));
    assert!(cat_txt.contains("master_reverb_mix"));
    assert!(cat_txt.contains("\"oversampling\""));
    let cat_val: serde_json::Value = serde_json::from_slice(&cat_bytes).unwrap();
    let mod_count = cat_val["modules"].as_array().unwrap().len();
    assert_eq!(mod_count, opensynth_core::ALL_MODULE_KINDS.len());
    assert_eq!(mod_count, 30);

    // 1b. Verify live oversampling switch to 8x (384 kHz) via AI Router
    let (st_os, os_bytes) = http_call(
        srv.addr,
        "POST",
        "/api/v1/command",
        None,
        Some(r#"{"cmd":"SetOversampling","factor":8}"#),
    );
    assert_eq!(st_os, 200);
    assert!(String::from_utf8_lossy(&os_bytes).contains("384000 Hz"));

    // 2. Verify /api/v1/presets returns all 381 factory presets
    let (st_pre, pre_bytes) = http_call(srv.addr, "GET", "/api/v1/presets", None, None);
    assert_eq!(st_pre, 200);
    let pre_val: serde_json::Value = serde_json::from_slice(&pre_bytes).unwrap();
    assert!(pre_val["presets"].as_array().unwrap().len() >= 381);

    // 3. Build a custom true-stereo patch with HarmonicExciter + MasterHallReverb via single Batch + SetParamByName!
    let batch_json = r#"{
      "cmd": "Batch",
      "commands": [
        {"cmd":"ClearGraph"},
        {"cmd":"SetMetadata","name":"AI Router Custom Stereo Harmonics","category":"Leads & Solos","author":"AI"},
        {"cmd":"AddModule","id":1,"kind":"ExpressiveInput"},
        {"cmd":"AddModule","id":2,"kind":"SupersawOsc"},
        {"cmd":"AddModule","id":3,"kind":"AdsrEnv"},
        {"cmd":"AddModule","id":4,"kind":"SvfFilter"},
        {"cmd":"AddModule","id":5,"kind":"AttenuverterMix"},
        {"cmd":"AddModule","id":6,"kind":"HarmonicExciter"},
        {"cmd":"AddModule","id":7,"kind":"OutputSink"},
        {"cmd":"ConnectCable","from_node":1,"from_port":4,"to_node":3,"to_port":0,"amount":1.0},
        {"cmd":"ConnectCable","from_node":2,"from_port":3,"to_node":4,"to_port":0,"amount":1.0},
        {"cmd":"ConnectCable","from_node":2,"from_port":4,"to_node":4,"to_port":5,"amount":1.0},
        {"cmd":"ConnectCable","from_node":4,"from_port":4,"to_node":5,"to_port":0,"amount":1.0},
        {"cmd":"ConnectCable","from_node":4,"from_port":6,"to_node":5,"to_port":4,"amount":1.0},
        {"cmd":"ConnectCable","from_node":3,"from_port":5,"to_node":5,"to_port":2,"amount":1.0},
        {"cmd":"ConnectCable","from_node":5,"from_port":3,"to_node":6,"to_port":0,"amount":1.0},
        {"cmd":"ConnectCable","from_node":5,"from_port":5,"to_node":6,"to_port":1,"amount":1.0},
        {"cmd":"ConnectCable","from_node":6,"from_port":5,"to_node":7,"to_port":0,"amount":1.0},
        {"cmd":"ConnectCable","from_node":6,"from_port":6,"to_node":7,"to_port":1,"amount":1.0},
        {"cmd":"SetParamByName","node_id":4,"param_name":"cutoff_hz","value":3600.0},
        {"cmd":"SetParamByName","node_id":6,"param_name":"even","value":0.65},
        {"cmd":"SetParamByName","node_id":6,"param_name":"air","value":0.55},
        {"cmd":"SetMacroMapping","macro_index":0,"label":"Harmonics Air","target_node":6,"target_param":2,"min":0.0,"max":1.0},
        {"cmd":"SetMasterReverb","mix":0.32,"decay":0.86,"damping":0.30}
      ]
    }"#;
    let (st_b, b_bytes) = http_call(srv.addr, "POST", "/api/v1/command", None, Some(batch_json));
    assert_eq!(st_b, 200);
    let b_txt = String::from_utf8_lossy(&b_bytes);
    assert!(!b_txt.contains("\"status\":\"Error\""), "Batch had errors: {b_txt}");

    // 4. Render WAV preview from the AI-configured preset
    let (st_wav, wav_bytes) = http_call(
        srv.addr,
        "POST",
        "/api/v1/render",
        None,
        Some(r#"{"midi_note":60.0,"duration_secs":0.25}"#),
    );
    assert_eq!(st_wav, 200);
    assert_eq!(&wav_bytes[0..4], b"RIFF");
    assert!(wav_bytes.len() > 20_000);

    let dbg = DebugConfig::from_env();
    emit_callback(
        &dbg,
        "ai_router_t1_api_full_verified",
        &format!(
            "modules={}, presets={}, batch_ok=true, wav_bytes={}",
            mod_count,
            pre_val["presets"].as_array().unwrap().len(),
            wav_bytes.len()
        ),
    );
    srv.stop();
}
