//! Live localhost HTTP AI-Router & UI Remote Control bridge for `opensynth-desktop`.
//! Allows external AI agents (or automated demo scripts) to inspect and configure literally ANY
//! preset, node (all 28 modules), knob (by ID or name), cable, macro, auto-sweep, MasterHallReverb,
//! skin, and MIDI note in the live Standalone/VST3 window.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use opensynth_preset::Preset;
use serde::{Deserialize, Serialize};

use crate::theme::ThemeKind;

#[derive(Debug, Clone, Serialize)]
pub struct LiveStateSnapshot {
    pub theme: String,
    pub oversampling: u8,
    pub master_reverb: [f32; 3],
    pub preset: Preset,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "action")]
pub enum LiveUiEvent {
    SetTheme {
        theme: String,
    },
    LoadFactoryPreset {
        index: usize,
    },
    LoadPresetByName {
        name: String,
    },
    LoadPreset {
        preset: Preset,
    },
    ClearGraph,
    AddModule {
        id: u16,
        kind: String,
        #[serde(default)]
        ui_pos: [f32; 2],
    },
    InsertModuleInChain {
        kind: String,
    },
    RemoveModule {
        id: u16,
    },
    AddCable {
        from_node: u16,
        from_port: u8,
        to_node: u16,
        to_port: u8,
        #[serde(default = "default_amount")]
        amount: f32,
    },
    DisconnectCable {
        from_node: u16,
        from_port: u8,
        to_node: u16,
        to_port: u8,
    },
    SetParam {
        node_id: u16,
        param_id: u8,
        value: f32,
    },
    SetParamByName {
        node_id: u16,
        param_name: String,
        value: f32,
    },
    SetMasterReverb {
        mix: f32,
        decay: f32,
        damping: f32,
    },
    SetOversampling {
        factor: u8,
    },
    SetMacro {
        index: usize,
        value: f32,
    },
    SetMacroMapping {
        macro_index: u8,
        label: String,
        target_node: u16,
        target_param: u8,
        min: f32,
        max: f32,
    },
    SetMetadata {
        name: Option<String>,
        category: Option<String>,
        author: Option<String>,
        tags: Option<Vec<String>>,
    },
    SetKnobAutoSweep {
        node_id: u16,
        param_id: u8,
        min: f32,
        max: f32,
        speed_hz: f32,
        enabled: bool,
    },
    NoteOn {
        note_id: u32,
        midi_note: f32,
        velocity: f32,
    },
    NoteOff {
        note_id: u32,
    },
    TouchDown {
        x: f32,
        y: f32,
        z: f32,
    },
    TouchMove {
        x: f32,
        y: f32,
        z: f32,
    },
    TouchUp,
    OpenKnobHud {
        node_id: u16,
        param_id: u8,
    },
    Batch {
        events: Vec<LiveUiEvent>,
    },
}

fn default_amount() -> f32 {
    1.0
}

pub fn parse_theme_name(name: &str) -> Option<ThemeKind> {
    match name {
        "OmniFxObsidian" | "OmniFX" | "omnifx" | "obsidian" | "0" => Some(ThemeKind::OmniFxObsidian),
        "LiquidGlass" | "1" => Some(ThemeKind::LiquidGlass),
        "Reason3dRack" | "2" => Some(ThemeKind::Reason3dRack),
        "VitalSerumPrecision" | "3" => Some(ThemeKind::VitalSerumPrecision),
        "SwissMinimalist" | "4" => Some(ThemeKind::SwissMinimalist),
        "CyberBioluminescent" | "5" => Some(ThemeKind::CyberBioluminescent),
        "BlackGoldAcrylic" | "6" => Some(ThemeKind::BlackGoldAcrylic),
        _ => None,
    }
}

pub struct LiveRouterHandle {
    pub addr: SocketAddr,
    shutdown: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl LiveRouterHandle {
    pub fn stop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

impl Drop for LiveRouterHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Start a lightweight localhost HTTP router that pushes `LiveUiEvent`s directly into the live GUI+Audio queue
/// and exposes `/api/v1/health`, `/api/v1/catalog`, `/api/v1/presets`, `/api/v1/state`, `/api/v1/preset`, `/api/v1/ui`.
pub fn start_live_ui_router(
    bind_addr: &str,
    queue: Arc<Mutex<Vec<LiveUiEvent>>>,
    state: Arc<Mutex<LiveStateSnapshot>>,
) -> std::io::Result<LiveRouterHandle> {
    let listener = TcpListener::bind(bind_addr)?;
    let addr = listener.local_addr()?;
    listener.set_nonblocking(true)?;

    let shutdown = Arc::new(AtomicBool::new(false));
    let shutdown_bg = Arc::clone(&shutdown);

    let join = thread::spawn(move || {
        while !shutdown_bg.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    handle_conn(&mut stream, &queue, &state);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });

    Ok(LiveRouterHandle {
        addr,
        shutdown,
        join: Some(join),
    })
}

fn handle_conn(
    stream: &mut TcpStream,
    queue: &Arc<Mutex<Vec<LiveUiEvent>>>,
    state: &Arc<Mutex<LiveStateSnapshot>>,
) {
    let Ok(cloned) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(cloned);
    let mut req_line = String::new();
    if reader.read_line(&mut req_line).unwrap_or(0) == 0 {
        return;
    }
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");

    let mut content_len = 0usize;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).unwrap_or(0);
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse().unwrap_or(0);
            }
        }
    }

    let mut body = vec![0u8; content_len.min(2 * 1024 * 1024)];
    if content_len > 0 {
        let _ = reader.read_exact(&mut body);
    }

    let (status, resp_body) = match (method, path) {
        ("GET", "/api/v1/health") => (
            "200 OK",
            r#"{"status":"ok","mode":"standalone_live_router","modules":28}"#.to_string(),
        ),
        ("GET", "/api/v1/catalog") => {
            let payload = serde_json::json!({
                "modules": opensynth_api::CommandProcessor::catalog(),
                "master_params": opensynth_api::CommandProcessor::master_params_catalog(),
            });
            ("200 OK", payload.to_string())
        }
        ("GET", "/api/v1/presets") => {
            let payload = serde_json::json!({
                "presets": opensynth_api::CommandProcessor::preset_summaries(),
            });
            ("200 OK", payload.to_string())
        }
        ("GET", "/api/v1/state") => match state.lock() {
            Ok(s) => (
                "200 OK",
                serde_json::to_string(&*s).unwrap_or_else(|_| "{}".into()),
            ),
            Err(_) => ("500 Internal Server Error", r#"{"error":"state lock"}"#.into()),
        },
        ("GET", "/api/v1/preset") => match state.lock() {
            Ok(s) => (
                "200 OK",
                serde_json::to_string_pretty(&s.preset).unwrap_or_else(|_| "{}".into()),
            ),
            Err(_) => ("500 Internal Server Error", r#"{"error":"state lock"}"#.into()),
        },
        ("POST", "/api/v1/preset") => match serde_json::from_slice::<Preset>(&body) {
            Ok(preset) => {
                if let Ok(mut q) = queue.lock() {
                    q.push(LiveUiEvent::LoadPreset { preset });
                }
                ("200 OK", r#"{"status":"queued"}"#.to_string())
            }
            Err(e) => ("400 Bad Request", format!(r#"{{"error":"{}"}}"#, e)),
        },
        ("POST", "/api/v1/ui") | ("POST", "/api/v1/command") => {
            match serde_json::from_slice::<LiveUiEvent>(&body) {
                Ok(ev) => {
                    if let Ok(mut q) = queue.lock() {
                        q.push(ev);
                    }
                    ("200 OK", r#"{"status":"queued"}"#.to_string())
                }
                Err(e) => ("400 Bad Request", format!(r#"{{"error":"{}"}}"#, e)),
            }
        }
        _ => ("404 Not Found", r#"{"error":"not found"}"#.to_string()),
    };

    let header = format!(
        "HTTP/1.1 {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        status,
        resp_body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(resp_body.as_bytes());
}
