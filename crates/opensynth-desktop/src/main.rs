//! Standalone OpenSynth desktop executable.
//! - Automatically enables Live AI Router on `127.0.0.1:9455` unless `OPENSYNTH_AI_ROUTER=off`
//!   (or custom address via `OPENSYNTH_AI_ROUTER=127.0.0.1:<port>`).
//! - Supports `--self-test` for automated init/shutdown checks.

use opensynth_core::EngineProfile;
use opensynth_desktop::{HeadlessProcessor, OpenSynthPlugin};

fn main() {
    if std::env::args().any(|a| a == "--self-test") {
        let (mut proc, mut prod) =
            HeadlessProcessor::new(EngineProfile::desktop_unleashed(48_000.0));
        let _ = prod.push(opensynth_desktop::bridge::AudioCommand::NoteOn {
            note_id: 1,
            midi_note: 48.0,
            velocity: 0.9,
        });
        let mut l = [0.0f32; 256];
        let mut r = [0.0f32; 256];
        proc.process_stereo(&mut l, &mut r, 0.22);
        println!(
            "opensynth-standalone self-test OK (frames=256, active_voices={})",
            proc.engine.active_voice_count()
        );
        return;
    }

    // Default-on Live AI Router in Standalone mode so agents & tools can control it out of the box.
    if std::env::var("OPENSYNTH_AI_ROUTER").is_err() {
        std::env::set_var("OPENSYNTH_AI_ROUTER", "127.0.0.1:9455");
    }

    // Windows WASAPI shared-mode drivers frequently deliver 1056-sample buffers (22ms @ 48kHz),
    // which panics nih-plug's default 512-sample cpal buffer. Default to 2048 unless overridden.
    let mut args: Vec<String> = std::env::args().collect();
    let has_period = args
        .iter()
        .any(|a| a == "-p" || a == "--period-size" || a.starts_with("--period-size="));
    let has_help = args.iter().any(|a| a == "-h" || a == "--help");
    if cfg!(target_os = "windows") && !has_period && !has_help {
        args.push("--period-size".to_string());
        args.push("2048".to_string());
    }

    nih_plug::prelude::nih_export_standalone_with_args::<OpenSynthPlugin, _>(args);
}
