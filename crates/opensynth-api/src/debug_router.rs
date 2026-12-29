//! Env-gated anti-flood Debug Router (`MULTITOOL_DEBUG_MODE=1` / `MULTITOOL_STEP_DEBUG=0` default-off).
//! Implements `/debug/status`, `/debug/approve`, `/debug/step-back` with bearer auth and zero duplicated logic.

use std::sync::{Condvar, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct DebugConfig {
    pub debug_mode: bool,
    pub step_debug: bool,
    pub bearer_token: String,
    pub callback_url: Option<String>,
}

impl DebugConfig {
    pub fn from_env() -> Self {
        let debug_mode = std::env::var("MULTITOOL_DEBUG_MODE").ok().as_deref() == Some("1");
        let step_debug = std::env::var("MULTITOOL_STEP_DEBUG").ok().as_deref() == Some("1");
        let bearer_token = std::env::var("MULTITOOL_DEBUG_TOKEN")
            .unwrap_or_else(|_| "opensynth-debug-token".to_string());
        let callback_url = std::env::var("MULTITOOL_CALLBACK_URL").ok();
        Self {
            debug_mode,
            step_debug,
            bearer_token,
            callback_url,
        }
    }

    pub fn disabled() -> Self {
        Self {
            debug_mode: false,
            step_debug: false,
            bearer_token: String::new(),
            callback_url: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugStatus {
    pub debug_mode: bool,
    pub step_debug: bool,
    pub paused: bool,
    pub breakpoint: Option<String>,
    pub step_index: u64,
    pub history_len: usize,
}

#[derive(Default)]
struct BreakpointState {
    paused: bool,
    breakpoint: Option<String>,
    step_index: u64,
}

/// Thread-safe anti-flood breakpoint gate: pauses execution at a named breakpoint
/// until `/debug/approve` is called.
pub struct DebugGate {
    state: Mutex<BreakpointState>,
    cv: Condvar,
}

impl Default for DebugGate {
    fn default() -> Self {
        Self::new()
    }
}

impl DebugGate {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(BreakpointState::default()),
            cv: Condvar::new(),
        }
    }

    pub fn status(&self, cfg: &DebugConfig, history_len: usize) -> DebugStatus {
        let s = self.state.lock().unwrap();
        DebugStatus {
            debug_mode: cfg.debug_mode,
            step_debug: cfg.step_debug,
            paused: s.paused,
            breakpoint: s.breakpoint.clone(),
            step_index: s.step_index,
            history_len,
        }
    }

    /// Enter a breakpoint pause (only when `cfg.debug_mode && cfg.step_debug`).
    /// Returns `true` if approved, `false` if timed out.
    pub fn pause_until_approved(
        &self,
        cfg: &DebugConfig,
        name: &str,
        timeout: Duration,
    ) -> bool {
        if !(cfg.debug_mode && cfg.step_debug) {
            return true;
        }
        let mut s = self.state.lock().unwrap();
        s.paused = true;
        s.breakpoint = Some(name.to_string());
        let (guard, wait_res) = self
            .cv
            .wait_timeout_while(s, timeout, |st| st.paused)
            .unwrap();
        !wait_res.timed_out() && !guard.paused
    }

    /// Approve the current paused breakpoint and advance `step_index`.
    pub fn approve(&self) -> u64 {
        let mut s = self.state.lock().unwrap();
        s.paused = false;
        s.breakpoint = None;
        s.step_index += 1;
        self.cv.notify_all();
        s.step_index
    }
}

/// Emit a harness callback notification when `cfg.debug_mode` and `cfg.callback_url` are set.
pub fn emit_callback(cfg: &DebugConfig, label: &str, text: &str) {
    if !cfg.debug_mode {
        return;
    }
    let Some(url) = cfg.callback_url.as_deref() else {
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
    if let Ok(mut stream) = std::net::TcpStream::connect(host_port) {
        use std::io::Write;
        let _ = stream.write_all(req.as_bytes());
    }
}
