//! Launches the OpenSynth Rust DSP Engine + AI Router + Liquid Glass WebView UI on http://127.0.0.1:9455.

use std::sync::{Arc, Mutex};

use opensynth_api::{start_server, CommandProcessor, DebugConfig, ServerConfig};
use opensynth_core::EngineProfile;

fn main() {
    let bind = std::env::var("OPENSYNTH_BIND").unwrap_or_else(|_| "127.0.0.1:9455".to_string());
    let proc = Arc::new(Mutex::new(CommandProcessor::new(
        EngineProfile::desktop_unleashed(48_000.0),
    )));
    let handle = start_server(
        proc,
        ServerConfig {
            bind_addr: bind,
            api_token: None,
            debug: DebugConfig::from_env(),
        },
    )
    .expect("start opensynth ui server");
    println!("OPENSYNTH_UI_READY http://{}", handle.addr);
    loop {
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
}
