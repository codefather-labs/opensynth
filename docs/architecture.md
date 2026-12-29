# OpenSynth Architecture & Milestone 1 Reference

OpenSynth is a unified, license-free (MIT / Apache-2.0) modular synthesizer designed to run the **exact same sound engine and `.osynth` presets** across:
- **Desktop** (Standalone + VST3 + CLAP via `nih-plug` — Windows/macOS/Linux)
- **Android** (Standalone native `.so` via Google Oboe + JNI + MicroFreak-style capacitive multi-touch X/Y/Z)
- **Embedded Hardware** (STM32H7 / Electro-Smith Daisy Seed via `#![no_std]` zero-alloc core + optional `extern "C"` ABI)

---

## 1. Workspace Layout

| Crate / Folder | Purpose |
|---|---|
| `crates/opensynth-core` | `#![no_std]` zero-alloc Modular Patch Graph, `EngineProfile` tiers, MPE `VoiceExpression`, 14 flagship DSP modules, const-generic `SynthEngine<VOICES, NODES>` |
| `crates/opensynth-preset` | Versioned `.osynth` JSON schema (`schema_version = 1`), bidirectional `Preset <-> PatchBlueprint`, tier budget validator, 4 flagship factory presets |
| `crates/opensynth-api` | Unified `GraphCommand` bus, Open localhost HTTP/JSON **AI Router** (`/api/v1/*`), and env-gated **Debug Router** (`/debug/*`, `MULTITOOL_DEBUG_MODE=1`) |
| `crates/opensynth-desktop` | Desktop Standalone (`opensynth-standalone`) + **VST3** & **CLAP** plugin (`nih-plug`), lock-free SPSC ring buffer (`rtrb`), Reason-style `egui` patchable rack skeleton + 3 switchable themes |
| `crates/opensynth-android` | Android native bridge (`oboe` + `jni` + `TouchMapper` for `MotionEvent` X/Y/touchMajor/size/pressure -> MPE) |
| `android/` | Minimal standalone Gradle/Kotlin Android app (`OpenSynthNative.kt`, `MicroFreakTouchSurface.kt`, `MainActivity.kt`) |
| `xtask/` | `nih_plug_xtask` bundler producing `.vst3` and `.clap` plugin bundles in `target/bundled/` |

---

## 2. Universal Modular Patch Graph (`opensynth-core`)

Every module declares typed ports (`Audio`, `Cv`, `Gate`) and parameters (`ParamDescriptor`) where **every knob binds to a CV input port** (e.g., `AdsrEnv` exposes `attack_cv`, `decay_cv`, `sustain_cv`, `release_cv`).
- `GraphCompiler::compile(&GraphSpec, &EngineProfile)` validates tier budgets, port compatibility (`Audio -> Audio`, `Audio -> Cv`, `Cv -> Cv`, `Gate -> Gate/Cv`), detects cycles, and runs an iterative Kahn's topological sort with zero heap allocations.
- `GraphRunner::render_block` executes nodes in topological order and sums all incoming cables (with bipolar attenuverter `amount`) into each target port/knob CV buffer with **0 heap allocations**.

### Flagship DSP Catalog
- **Oscillators:** `AnalogOsc` (PolyBLEP Saw/Square/Tri + Sub + analog drift), `WavetableOsc` (4-frame morph + 3-voice stereo unison), `SupersawOsc` (7-saw Roland JP-8000 detune stack), `FmOsc` (Thru-Zero FM/PM + ext audio-rate FM).
- **Non-Linear ZDF/TPT Filters (Adaptive 1x/2x/4x Oversampling):** `MoogLadderFilter` (24 dB/oct with input differential-pair transistor drive), `SvfFilter` (LP/BP/HP/Notch, arbitrarily chainable).
- **Modulators & FX:** `AdsrEnv` (CV on A/D/S/R), `Lfo` (5 waves + Rate/Depth CV), `AttenuverterMix`, `ExpressiveInput` (MPE X/Y/Z/Vel/Gate), `BbdChorus`, `OverdriveWavefolder`, `StereoDelay`, `OutputSink`.

---

## 3. Adaptive Performance Tiers (`EngineProfile`)

| Tier | Max Voices | Oversampling | Max Nodes | Max Cables |
|---|---:|---:|---:|---:|
| `HardwareMcu` (STM32H7 / Daisy Seed) | 6 | 1x | 24 | 48 |
| `AndroidMobile` (ARM + Oboe) | 16 | 2x | 48 | 96 |
| `DesktopUnleashed` (Multi-core PC) | 64 | 4x | 64 | 128 |

Loading any `.osynth` preset on a smaller tier uses `validate_for_profile` to gracefully clamp polyphony/oversampling and report clear node/cable budget warnings.

---

## 4. Open AI Router HTTP/JSON API (`opensynth-api`)

Binds to `127.0.0.1:<port>` (opt-in Bearer token):
- `GET /api/v1/catalog` — full module, port, and knob/CV descriptor schema for AI agent discovery
- `GET /api/v1/graph` / `GET /api/v1/preset` — export current `.osynth` JSON preset
- `POST /api/v1/preset` — load a `.osynth` JSON preset
- `POST /api/v1/command` — execute any `GraphCommand` (`AddModule`, `RemoveModule`, `ConnectCable`, `DisconnectCable`, `SetParam`, `TriggerNote`, `UpdateExpression`, `RenderPreviewWav`, `ClearGraph`)
- `POST /api/v1/render` — render stereo 16-bit PCM `audio/wav` preview directly from the compiled engine

### Env-Gated Debug Router
Mounted **only** when `MULTITOOL_DEBUG_MODE=1` (returns `404` in production), protected by `MULTITOOL_DEBUG_TOKEN` Bearer auth:
- `GET /debug/status`
- `POST /debug/approve`
- `POST /debug/step-back`

---

## 5. Build & Handoff Commands

### Desktop VST3 / CLAP / Standalone
```powershell
# Run full workspace tests & #![no_std] check
cargo check -p opensynth-core --no-default-features
cargo test --workspace

# Build VST3 & CLAP bundles -> target/bundled/opensynth-desktop.{vst3,clap}
cargo run -p xtask -- bundle opensynth-desktop --release

# Run standalone executable
cargo run -p opensynth-desktop --bin opensynth-standalone --release
```

### Android Native `.so` (Once NDK is installed)
```powershell
rustup target add aarch64-linux-android
cargo install cargo-ndk
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build -p opensynth-android --release
```

### Future Milestones
- **Visual GUI Exploration:** Generate UI & hardware enclosure concepts via Nano Banana before finalizing skin styling on Desktop & Android.
- **DAW Automation Testing:** Validate VST3/CLAP via `pluginval` / `vst3validator` / `clap-validator` and optional open-source FL Studio MCP servers (`rosasynthesiz/flstudio-mcp`, `MadBlast0/Fl-Studio-MCP`) using Image-Line's official Scripting API.
- **Hardware Prototype (Daisy Seed / STM32H7):** Link `opensynth-core` (`--no-default-features`, `McuSynthEngine`) with `embassy-stm32` / `libDaisy` (`extern "C"`) and a capacitive PCB keybed feeding `VoiceExpression`.
