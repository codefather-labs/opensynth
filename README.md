<div align="center">

# OpenSynth

**Flagship `#![no_std]` Zero-Alloc Modular Polyphonic Synthesizer — Desktop VST3 / CLAP / Standalone, Android MPE & Future DIY Hardware**

[![Rust](https://img.shields.io/badge/Rust-no__std%20zero--alloc-orange?logo=rust)](https://www.rust-lang.org/)
[![Plugins](https://img.shields.io/badge/DAW-VST3%20%7C%20CLAP%20%7C%20Standalone-38BDF8)](crates/opensynth-desktop)
[![Android](https://img.shields.io/badge/Android-Oboe%20%2B%20MPE%20Touch-34D399)](android)
[![Modules](https://img.shields.io/badge/Modular%20Nodes-30%20Modules-F59E0B)](crates/opensynth-core)
[![Presets](https://img.shields.io/badge/Factory%20Presets-381%20Studio%20Patches-A78BFA)](crates/opensynth-preset)
[![Oversampling](https://img.shields.io/badge/Per--Voice%20DSP-8x%20384kHz%20HIIR-1FD1A5)](docs/architecture/UNLEASHED_STAGE_A.md)
[![License](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue)](LICENSE-MIT)

**[English](README.md)** · **[Русский](README.ru.md)** · **[Architecture](docs/architecture.md)** · **[Unleashed Stage A](docs/architecture/UNLEASHED_STAGE_A.md)** · **[Contributing](CONTRIBUTING.md)**

<br/>

<img src="docs/design/omnifx/live_screenshot.png" alt="OpenSynth OmniFX Obsidian Studio Live UI" width="100%"/>

*Live capture of OpenSynth Standalone / VST3 running the **OmniFX Obsidian Studio** Hybrid Raster+Vector UI.*

</div>

---

## Highlights

- **True-Stereo `#![no_std]` Zero-Alloc DSP Core (`opensynth-core`)**: Compiles with zero heap allocations for Desktop (VST3/CLAP/Standalone), Android (ARM/Oboe), and future STM32H7 / Daisy Seed hardware. Includes true stereo L+R `MoogLadderFilter` & `SvfFilter`, 8-line FDN `MasterHallReverb`, 7-voice supersaw & wavetable oscillators, and 2× oversampled `HarmonicExciter`.
- **Per-Voice 8× (384 kHz) HIIR Oversampling & `TubeSaturator8x`**: Cascaded 2× HIIR polyphase half-band oversampler (`#![no_std]` zero-alloc, `>17 dB` foldback aliasing suppression) running per voice *before* polyphonic summing, with live **`[ 2x | 4x | 8x 384kHz ]`** switching and 4 analog topologies (`TubeTriode`, `DiscreteTransistor`, `TapeBias`, `AnalogWavefold`).
- **24-Mode Multi-Physics `ModalResonator`**: `#![no_std]` coupled-form complex resonator bank modeling **4 real physical bodies** (**String**, **AirColumn**, **Membrane** with true Bessel zeros, **SolidBody** bell/glass/marimba) with built-in mallet/bow exciter, external audio excitation, and full CV/MPE modulation.
- **30 Freely Patchable Modular Nodes & Any-to-Any Routing**: Patch any audio, CV, or gate output into any module input or knob CV jack — including `TubeSaturator8x`, `ModalResonator`, `Lfo`, `AdsrEnv`, `SampleAndHold`, `RingMod`, `FmOsc`, `CombFilter`, `FormantFilter`, `GranularCloud`, `ShimmerPitchDelay`, `TapeSatComp`, `LoFiCrusher`, `StereoEqTilt`, `HarmonicExciter`, and expressive PITCH/MOD touch strips.
- **OmniFX Hybrid Raster+Vector UI + 7 Live Switchable Skins**: 24 embedded 32-bit RGBA PNG hardware sprites (`include_bytes!`, zero disk I/O in DAWs) paired with 60 FPS vector visualizers: live stereo waveform oscilloscope, interactive Filter + FFT spectrum, 24-bar Modal eigenfrequency spectrum, Analog Saturation S-Curve, 8-bar Harmonic Overtone Spectrum, right-click **Circular Knob Auto-Sweep HUD**, and a **2-octave MicroFreak-style gold-PCB capacitive touch keyboard** with X/Y/Z pressure halos.
- **381 Studio-Grade Factory Presets (`.osynth`)**: Portable JSON patches across 11 categories (including 8 flagship **Unleashed 384kHz & Modal Physics** presets and 53 Iconic Legends) that sound identical on Desktop and Android.
- **100% AI-Controllable Live Router (`opensynth-api` + `live_router.rs`)**: Built-in HTTP/JSON control API with full coverage of all 30 modules, live `SetOversampling`, every knob (by ID or name), cables, 4 macros, Master Hall Reverb, preset switching, live state snapshots, batch mutations, and offline WAV rendering.

---

## Architecture

```mermaid
flowchart LR
    UI["OmniFX Hybrid UI<br/>(VST3 / CLAP / Standalone / Android)"] -->|Lock-Free rtrb| CORE["opensynth-core<br/>(#![no_std] Zero-Alloc True Stereo DSP)"]
    AI["AI Router HTTP API<br/>(opensynth-api / live_router)"] -->|Live Patch & Knob Control| UI
    PRESET["opensynth-preset<br/>(373 Portable .osynth Patches)"] --> CORE
    CORE -->|Stereo Audio + Scope Ring| DAW["DAW / Audio Output"]
```

| Crate / Folder | Role |
| :--- | :--- |
| [`crates/opensynth-core`](crates/opensynth-core) | `#![no_std]` zero-alloc polyphonic modular DSP engine (28 modules, true-stereo filters, 8-line FDN reverb, MPE expression) |
| [`crates/opensynth-preset`](crates/opensynth-preset) | Portable `.osynth` preset schema, adaptive tier validation, and 373 categorized factory presets |
| [`crates/opensynth-desktop`](crates/opensynth-desktop) | `nih-plug` + `egui` Desktop Standalone, VST3 & CLAP plugin with 7 skins, 18 embedded RGBA sprites, Circular Auto-Sweep HUD & live AI router |
| [`crates/opensynth-api`](crates/opensynth-api) | Headless HTTP/JSON AI Router & offline WAV renderer for programmatic sound design |
| [`crates/opensynth-android`](crates/opensynth-android) & [`android/`](android) | Android JNI/Oboe bridge + Kotlin multi-touch MicroFreak X/Y/Z surface with synced OmniFX Studio skin |
| [`xtask`](xtask) | Cross-platform VST3 & CLAP plugin bundler |
| [`docs/design/omnifx`](docs/design/omnifx) | OmniFX UI concepts, 4 raster sprite sheets, exact `1280×720` (`px`/`mm`) CAD blueprint, and live captures |

---

## Design Blueprint & Visual Concepts

<table>
  <tr>
    <td width="50%">
      <img src="docs/design/omnifx/OpenSynth_OmniFX_CAD_Blueprint_XY.png" alt="OpenSynth CAD Blueprint X/Y px and mm"/>
      <p align="center"><sub>Exact 5-Zone X/Y CAD Layout Blueprint (<code>px</code> &amp; <code>mm</code> @ 96 DPI)</sub></p>
    </td>
    <td width="50%">
      <img src="docs/design/omnifx/OpenSynth_OmniFX_Full_Modular_B.jpg" alt="Harmonics and Saturation View Concept"/>
      <p align="center"><sub>Harmonics &amp; Saturation Focus View Concept (Before/After Wave + S-Curve + Overtones)</sub></p>
    </td>
  </tr>
</table>

---

## Quick Start

### Prerequisites
- Rust toolchain (`rustup`, stable 1.80+)
- On Windows/macOS/Linux: standard C/C++ build tools for audio/windowing crates

### Build, Test & Run

```bash
# 1. Run the full workspace test suite (including #![no_std] core, presets, API, Desktop & Android bridge)
cargo test --workspace

# 2. Launch the Desktop Standalone Synthesizer (Release)
cargo run --release -p opensynth-desktop --bin opensynth-standalone

# 3. Run headless audio & self-test diagnostics
./target/release/opensynth-standalone --self-test

# 4. Build VST3 & CLAP DAW plugin bundles (output: target/bundled/)
cargo run -p xtask -- bundle opensynth-desktop --release
```

### Live AI Router API

Toggle **AI Router: ON** in the top header bar (`127.0.0.1:9455`) to inspect or mutate the running synth from any script or AI agent:

```bash
# Inspect live patch, modules, knobs, and Master Hall Reverb
curl http://127.0.0.1:9455/api/state

# Load a factory preset live
curl -X POST http://127.0.0.1:9455/api/event \
  -H "Content-Type: application/json" \
  -d '{"type":"LoadPresetByName","name":"Rose Wine Hollow Bass"}'
```

---

## License

Dual-licensed under **[MIT](LICENSE-MIT)** or **Apache-2.0**, at your option.
