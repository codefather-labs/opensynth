//! Localhost HTTP/JSON Open AI Router + Env-Gated Debug Router server (zero heavy runtime deps).

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use opensynth_preset::Preset;
use serde::Deserialize;

use crate::command::{CommandProcessor, CommandResponse, GraphCommand};
use crate::debug_router::{DebugConfig, DebugGate};

#[derive(Debug, Clone)]
pub struct ServerConfig {
    /// Bind address (default `127.0.0.1:0` for ephemeral port or `127.0.0.1:9455`).
    pub bind_addr: String,
    /// Optional bearer token protecting `/api/v1/*` routes.
    pub api_token: Option<String>,
    /// Env-gated debug router configuration.
    pub debug: DebugConfig,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind_addr: "127.0.0.1:0".to_string(),
            api_token: None,
            debug: DebugConfig::from_env(),
        }
    }
}

pub struct ServerHandle {
    pub addr: SocketAddr,
    pub debug_gate: Arc<DebugGate>,
    shutdown: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl ServerHandle {
    pub fn base_url(&self) -> String {
        format!("http://{}", self.addr)
    }

    pub fn stop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr); // wake accept()
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn start_server(
    processor: Arc<Mutex<CommandProcessor>>,
    config: ServerConfig,
) -> std::io::Result<ServerHandle> {
    let listener = TcpListener::bind(&config.bind_addr)?;
    let addr = listener.local_addr()?;
    listener.set_nonblocking(true)?;

    let shutdown = Arc::new(AtomicBool::new(false));
    let shutdown_bg = Arc::clone(&shutdown);
    let debug_gate = Arc::new(DebugGate::new());
    let gate_bg = Arc::clone(&debug_gate);

    let join = thread::spawn(move || {
        while !shutdown_bg.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    handle_connection(stream, &processor, &config, &gate_bg);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });

    Ok(ServerHandle {
        addr,
        debug_gate,
        shutdown,
        join: Some(join),
    })
}

struct HttpRequest {
    method: String,
    path: String,
    auth_header: Option<String>,
    body: Vec<u8>,
}

fn parse_request(stream: &mut TcpStream) -> Option<HttpRequest> {
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).ok()? == 0 {
        return None;
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();

    let mut content_len: usize = 0;
    let mut auth_header = None;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).ok()?;
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().to_string();
            if key == "content-length" {
                content_len = val.parse().unwrap_or(0);
            } else if key == "authorization" {
                auth_header = Some(val);
            }
        }
    }

    let mut body = vec![0u8; content_len.min(4 * 1024 * 1024)];
    if content_len > 0 {
        reader.read_exact(&mut body).ok()?;
    }

    Some(HttpRequest {
        method,
        path,
        auth_header,
        body,
    })
}

fn write_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        status,
        content_type,
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
}

fn check_bearer(auth: Option<&str>, expected: &str) -> bool {
    match auth {
        Some(h) => h
            .strip_prefix("Bearer ")
            .map(|tok| tok == expected)
            .unwrap_or(false),
        None => false,
    }
}

#[derive(Deserialize)]
struct RenderQuery {
    #[serde(default = "default_note")]
    midi_note: f32,
    #[serde(default = "default_dur")]
    duration_secs: f32,
}

fn default_note() -> f32 {
    48.0
}
fn default_dur() -> f32 {
    0.25
}

fn handle_connection(
    mut stream: TcpStream,
    processor: &Arc<Mutex<CommandProcessor>>,
    config: &ServerConfig,
    gate: &Arc<DebugGate>,
) {
    let Some(req) = parse_request(&mut stream) else {
        return;
    };

    // --- Env-gated Debug Router (`/debug/*`) ---
    if req.path.starts_with("/debug/") {
        if !config.debug.debug_mode {
            // --- Embedded Studio WebView UI (`ui/index.html`, `styles.css`, `app.js`) ---
    if req.method == "GET" {
        let ui_file = match req.path.as_str() {
            "/" | "/index.html" => Some(("ui/index.html", "text/html; charset=utf-8")),
            "/styles.css" => Some(("ui/styles.css", "text/css; charset=utf-8")),
            "/app.js" => Some(("ui/app.js", "application/javascript; charset=utf-8")),
            _ => None,
        };
        if let Some((path, mime)) = ui_file {
            if let Ok(bytes) = std::fs::read(path) {
                write_response(&mut stream, "200 OK", mime, &bytes);
                return;
            }
        }
    }

    write_response(&mut stream, "404 Not Found", "application/json", br#"{"error":"not found"}"#);
            return;
        }
        if !check_bearer(req.auth_header.as_deref(), &config.debug.bearer_token) {
            write_response(
                &mut stream,
                "401 Unauthorized",
                "application/json",
                br#"{"error":"unauthorized"}"#,
            );
            return;
        }
        match (req.method.as_str(), req.path.as_str()) {
            ("GET", "/debug/status") => {
                let hlen = processor.lock().unwrap().history_len();
                let st = gate.status(&config.debug, hlen);
                let json = serde_json::to_vec(&st).unwrap();
                write_response(&mut stream, "200 OK", "application/json", &json);
            }
            ("POST", "/debug/approve") => {
                let step = gate.approve();
                let body = format!("{{\"approved\":true,\"step_index\":{}}}", step);
                write_response(&mut stream, "200 OK", "application/json", body.as_bytes());
            }
            ("POST", "/debug/step-back") => {
                let mut proc = processor.lock().unwrap();
                match proc.step_back() {
                    Ok(()) => write_response(
                        &mut stream,
                        "200 OK",
                        "application/json",
                        br#"{"stepped_back":true}"#,
                    ),
                    Err(e) => {
                        let body = format!("{{\"error\":\"{}\"}}", e);
                        write_response(&mut stream, "400 Bad Request", "application/json", body.as_bytes());
                    }
                }
            }
            _ => write_response(&mut stream, "404 Not Found", "application/json", br#"{"error":"unknown debug route"}"#),
        }
        return;
    }

    // --- Open AI Router (`/api/v1/*`) ---
    if req.path.starts_with("/api/v1/") {
        if let Some(tok) = config.api_token.as_deref() {
            if !check_bearer(req.auth_header.as_deref(), tok) {
                write_response(
                    &mut stream,
                    "401 Unauthorized",
                    "application/json",
                    br#"{"error":"unauthorized"}"#,
                );
                return;
            }
        }
        match (req.method.as_str(), req.path.as_str()) {
            ("GET", "/api/v1/catalog") => {
                let resp = CommandResponse::Catalog {
                    modules: CommandProcessor::catalog(),
                    master_params: CommandProcessor::master_params_catalog(),
                };
                let json = serde_json::to_vec(&resp).unwrap();
                write_response(&mut stream, "200 OK", "application/json", &json);
            }
            ("GET", "/api/v1/presets") => {
                let resp = CommandResponse::Presets {
                    presets: CommandProcessor::preset_summaries(),
                };
                let json = serde_json::to_vec(&resp).unwrap();
                write_response(&mut stream, "200 OK", "application/json", &json);
            }
            ("GET", "/api/v1/factory") => {
                let presets = opensynth_preset::factory::factory_presets();
                let json = serde_json::to_vec(&presets).unwrap();
                write_response(&mut stream, "200 OK", "application/json", &json);
            }
            ("GET", "/api/v1/graph") | ("GET", "/api/v1/preset") => {
                let preset = processor.lock().unwrap().preset().clone();
                let json = serde_json::to_vec_pretty(&preset).unwrap();
                write_response(&mut stream, "200 OK", "application/json", &json);
            }
            ("POST", "/api/v1/preset") => match serde_json::from_slice::<Preset>(&req.body) {
                Ok(preset) => {
                    let resp = processor
                        .lock()
                        .unwrap()
                        .execute(GraphCommand::LoadPreset { preset });
                    let json = serde_json::to_vec(&resp).unwrap();
                    write_response(&mut stream, "200 OK", "application/json", &json);
                }
                Err(e) => {
                    let body = format!("{{\"error\":\"invalid preset json: {}\"}}", e);
                    write_response(&mut stream, "400 Bad Request", "application/json", body.as_bytes());
                }
            },
            ("POST", "/api/v1/command") => match serde_json::from_slice::<GraphCommand>(&req.body) {
                Ok(cmd) => {
                    let resp = processor.lock().unwrap().execute(cmd);
                    let json = serde_json::to_vec(&resp).unwrap();
                    write_response(&mut stream, "200 OK", "application/json", &json);
                }
                Err(e) => {
                    let body = format!("{{\"error\":\"invalid command json: {}\"}}", e);
                    write_response(&mut stream, "400 Bad Request", "application/json", body.as_bytes());
                }
            },
            ("POST", "/api/v1/render") => {
                let q: RenderQuery = serde_json::from_slice(&req.body).unwrap_or(RenderQuery {
                    midi_note: 48.0,
                    duration_secs: 0.25,
                });
                let (wav, _stats) = processor
                    .lock()
                    .unwrap()
                    .render_preview_wav(q.midi_note, q.duration_secs);
                write_response(&mut stream, "200 OK", "audio/wav", &wav);
            }
            _ => write_response(&mut stream, "404 Not Found", "application/json", br#"{"error":"not found"}"#),
        }
        return;
    }

    // --- Embedded Studio WebView UI (`ui/index.html`, `styles.css`, `app.js`) ---
    if req.method == "GET" {
        let ui_file = match req.path.as_str() {
            "/" | "/index.html" => Some(("ui/index.html", "text/html; charset=utf-8")),
            "/styles.css" => Some(("ui/styles.css", "text/css; charset=utf-8")),
            "/app.js" => Some(("ui/app.js", "application/javascript; charset=utf-8")),
            _ => None,
        };
        if let Some((path, mime)) = ui_file {
            if let Ok(bytes) = std::fs::read(path) {
                write_response(&mut stream, "200 OK", mime, &bytes);
                return;
            }
        }
    }

    write_response(&mut stream, "404 Not Found", "application/json", br#"{"error":"not found"}"#);
}
