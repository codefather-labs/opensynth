<div align="center">

<img src="docs/assets/hero-banner.png" alt="Pocket Sampler — Tactile Android Groovebox" width="100%" />

# POCKET SAMPLER

**A tactile, hardware-inspired Android sampler & groovebox built in the spirit of the Teenage Engineering EP-133 K.O. II.**

*Capture any sound — from Spotify, YouTube, microphone, or audio files — straight into a pad. Chop, stretch, flip, vocode, scratch, and perform a full beat with ~15 ms latency.*

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-FF4D1A?style=for-the-badge)](LICENSE)
[![Platform: Android 10+](https://img.shields.io/badge/Android-10%2B-1E1E1E?style=for-the-badge&logo=android&logoColor=3DDC84)](android/)
[![Kotlin + Compose](https://img.shields.io/badge/Kotlin-Jetpack%20Compose-1E1E1E?style=for-the-badge&logo=kotlin&logoColor=7F52FF)](android/app/src/main/java/dev/pocketsampler/)
[![C++20 + Oboe](https://img.shields.io/badge/Engine-C%2B%2B20%20%2F%20Oboe-1E1E1E?style=for-the-badge&logo=cplusplus&logoColor=00599C)](android/app/src/main/cpp/)
[![Latency ~15ms](https://img.shields.io/badge/Latency-~15ms%20AAudio-FF4D1A?style=for-the-badge)](docs/STATUS.md)

**English** · [Русский](README.ru.md) · [User Manual](docs/MANUAL.md) · [Status & Roadmap](docs/STATUS.md) · [Specification](docs/SPEC.md)

</div>

---

## Why Pocket Sampler?

Most mobile samplers feel like cramped miniature DAWs. **Pocket Sampler** is designed like a physical pocket instrument — matte stone-grey hardware ergonomics, tactile 4×4 mechanical pads, a high-contrast OLED display, and an instant **capture → chop → perform** workflow powered by a zero-compromise native C++20 / Oboe audio engine.

<div align="center">
  <img src="docs/assets/feature-showcase.png" alt="Pocket Sampler Feature Showcase — 64-Pad Sampler, FX Rack & Vocoder, Track & Vinyl Scratch" width="100%" />
</div>

---

## Key Features

### Tactile 64-Pad Sampling Engine
- **4 Banks × 16 Multi-Touch Pads** (64 slots + dedicated preview slot) with live pad state indicators (empty, loaded, selected, playing, armed, recording).
- **Real-Time Low-Latency Engine (`~15 ms`)** written in C++20 on Google **Oboe / AAudio** with 2 ms anti-click attack, 10 ms release, voice retrigger de-clicking, gate / one-shot modes, and 4 choke groups.
- **Direct System & Mic Capture** — record audio straight from other Android apps (YouTube, Spotify, etc.) or microphone directly onto a pad with automatic silence trimming and instant `KEEP / EDIT / UNDO`.
- **Varispeed & Pitch-Independent Time-Stretch** — vinyl-style linked `SPEED + PITCH` (0.25×–4×) or decoupled time-stretch via **Signalsmith Stretch** with `SLOWED / NORMAL / NIGHTCORE` presets.

### Full Beat-Making & Performance Suite
| Module | Capabilities |
| :--- | :--- |
| **Waveform Editor** | Two-finger zoom/pan, minimap, stereo lanes, `TRIM`, `CUT`, `DELETE`, `SILENCE`, `COPY/PASTE`, `FADE IN/OUT`, `NORMALIZE`, `REVERSE`, `GAIN`, loop audition, `SHIFT + drag` selection straight onto any pad |
| **Step Sequencer (`SEQ`)** | 99 patterns per group (1/2/4 bars), scenes with synced switching (`NOW / BAR / PATTERN`), step grid + per-note micro-nudge & length, live quantized overdub (`REC`), `SWING`, `GROOVE` |
| **Song Arranger (`TRACK`)** | Multi-lane timeline for pattern clips & pad audio clips, draggable loop bar, `SHIFT + pad` clip drop, dedicated landscape mode with compact pad strip |
| **Variation & Glitch** | **MUTATE** (7 musical pattern transforms + volume saw + `SAVE AS PATTERN`) and **CHAOS** (beat-synced stutter, pitch, reverse, tape brake, granular glitch + live OLED interference) |
| **SLICER Lab** | 4-slot slicing lab with `TRANSIENT` & `EQUAL` auto-slice, live slice count adjustment, manual `START/END`, bidirectional `SPREAD TO PADS` |
| **SCRATCH & Vinyl Deck** | Dedicated per-pad **SCRATCH** turntable + master **MIX** vinyl deck (`33/45 RPM`, motor inertia, pitch `±8/16/50%`, forward/back scratch, `CUT`, `KEY LOCK`) |
| **KEYS + ARP & TUNE** | Chromatic & 7-scale pad keyboard (`POLY/MONO`, ADSR, arpeggiator, MIDI routing into Vocoder) + **TUNE** pitch/key/chord analyzer & `SCALE / FIX KEY` autotune |

### Studio FX Rack, Vocoder & Vocal Processor
- **Per-Pad Insert Chains (up to 8 slots)** + **4 Group Buses (A–D)** + **Master Bus** with mixer `VOL / PAN / MUTE / SOLO` and real-time CPU/clip metering.
- **Built-in DSP Suite**: `DELAY`, `REVERB`, `DISTORTION`, `CHORUS`, `FILTER`, `COMPRESSOR`, `LIMITER`, `HARMONIZER`, `LO-FI`, `VINYL`, `RETRO`, and a Pro-Q-style **Parametric EQ** (with delta-band `SOLO`).
- **VOCODER / TALK BOX** — dual vocoder & talk-box engines (`VOWEL / TUBE`, `DRY / GRIT / METAL / DOUBLE`), `FOLLOW / CHORD / NOTE` pitch modes, playable live via `KEYS`, and **21 built-in presets** (Daft Punk ×6, Tube Talk, Prodigy, etc.).
- **VOICE Rack** — 7-block vocal processor (`PITCH / FORMANT / HARMONY / DOUBLE / WAH / CHAR / SPACE`) with 10 presets.
- **MACROS** — 12 live hold-to-engage punch-in FX plus up to **64 custom macro pads** across banks A–D.
- **Persistent 200-Step Undo/Redo** — every action is persisted in SQLite and survives full app restarts.

---

## Screen Gallery

| 64-Pad Sampler | Step Sequencer | Vocoder / Talk Box |
| :---: | :---: | :---: |
| <img src="docs/design/CURRENT-reference.png" alt="Main 64-Pad Sampler" width="240" /> | <img src="docs/design/output/11a-seq-steps.png" alt="Step Sequencer" width="240" /> | <img src="docs/design/output/20j-fx-vocoder.png" alt="Vocoder and Talk Box" width="240" /> |

| SLICER Lab | SCRATCH Turntable | TRACK Arranger |
| :---: | :---: | :---: |
| <img src="docs/design/output/29a-slicer.png" alt="Slicer Lab" width="240" /> | <img src="docs/design/output/30a-scratch.png" alt="Scratch Turntable" width="240" /> | <img src="docs/design/output/32d-track-final.png" alt="Track Arranger" width="240" /> |

---

## Architecture & Audio Pipeline

<div align="center">
  <img src="docs/assets/architecture-banner.png" alt="Pocket Sampler Real-Time Audio Architecture" width="100%" />
</div>

```mermaid
flowchart LR
    A["CaptureService<br/>System Audio / Mic"] --> B["C++20 Oboe Engine<br/>64 Slots · Signalsmith Stretch"]
    B --> C["Per-Pad FX Chains<br/>EQ · Vocoder · Voice · Macros"]
    C --> D["Group Buses A–D<br/>Mix · Vinyl Scratch Deck"]
    D --> E["Master Limiter<br/>AAudio Out (~15 ms)"]
    F["Jetpack Compose UI<br/>SQLite 200-Step History"] <-->|JNI Lock-Free Bridge| B
```

### Tech Stack
| Layer | Technology |
| :--- | :--- |
| **UI & Interaction** | Kotlin, Jetpack Compose, custom industrial vector components & OLED shaders |
| **Audio Engine** | C++20, Google **Oboe** (AAudio / OpenSL ES), custom DSP effects & vocoder |
| **Time-Stretch / Pitch** | **Signalsmith Stretch** & **Signalsmith Linear** (MIT, vendored) |
| **Persistence** | SQLite transactional state + 200-step persistent undo/redo history |
| **Target Device** | Android 10+ (API 29+), reference device Galaxy S26 Ultra |

---

## Building from Source

### Prerequisites
- **Android SDK** (`compileSdk 37`)
- **Android NDK** `30.0.16248370`
- **CMake** `4.1.2`
- **JDK 17+** (Android Studio bundled JBR works out of the box)
- Point `android/local.properties` to your local Android SDK (`sdk.dir=...`)

### Build & Install (Debug APK)

```bash
cd android
JAVA_HOME="/c/Program Files/Android/Android Studio/jbr" ./gradlew assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

### Quick Screen Deep-Links (for QA & Development)

```bash
adb shell am start -n dev.pocketsampler/.MainActivity --ei tab 1                      # 0=SAMPLE, 1=SEQ, 2=FX, 3=MIX
adb shell am start -n dev.pocketsampler/.MainActivity --es mode Keys                  # Keys, Chop, Punch
adb shell am start -n dev.pocketsampler/.MainActivity --es screen Settings            # Projects, Library, Settings, Gallery
adb shell am start -n dev.pocketsampler/.MainActivity --ei editSlot 0 --ei editTab 3  # Waveform Editor
```

---

## Project Structure

```text
pocket-sampler/
├── android/
│   └── app/src/main/
│       ├── cpp/                  # Native C++20 Oboe engine, JNI bridge, Signalsmith Stretch/Linear
│       └── java/dev/pocketsampler/
│           ├── audio/            # Engine (JNI), CaptureService, Renderer, VinylDeck, KeysPlayer, TuneAnalyzer
│           ├── model/            # Audio, Project (state + undo history), Track, Mix, Slicer, Mutate, Store (SQLite)
│           └── ui/               # Screens + components/ (pads, rotary knobs, faders, OLED LCD, XY pad)
├── design-assets/                # Custom SVG & Android VectorDrawable icons
├── docs/
│   ├── assets/                   # Repository banners & visual showcase artwork
│   ├── design/                   # Full design system, tokens & screen mockups
│   ├── plans/                    # Feature design & implementation plans
│   ├── MANUAL.md                 # Complete button-by-button user manual
│   ├── SPEC.md                   # Functional requirements & technical decisions
│   ├── STATUS.md                 # Current implementation status & backlog
│   └── CHECKPOINT.md             # Latest engineering checkpoint
└── tools/                        # Offline C++ DSP test harness (`dsptest/`), texture & icon scripts
```

---

## Documentation

| Document | Description |
| :--- | :--- |
| [docs/MANUAL.md](docs/MANUAL.md) | Complete user manual — every screen, button, gesture, and `SHIFT` combo |
| [docs/STATUS.md](docs/STATUS.md) | Live status matrix: what works today, stubs, tech debt, and roadmap |
| [docs/SPEC.md](docs/SPEC.md) | Full product specification with priorities and architecture decisions |
| [docs/CHECKPOINT.md](docs/CHECKPOINT.md) | Latest milestone checkpoint and next engineering steps |
| [docs/design/design-tokens.md](docs/design/design-tokens.md) | Industrial color palette, typography, and spacing tokens |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to build, test DSP offline, and submit pull requests |

---

## License & Credits

- **License:** [GNU General Public License v3.0](LICENSE)
- **DSP & Audio:** [Google Oboe](https://github.com/google/oboe), [Signalsmith Stretch / Linear](android/app/src/main/cpp/third_party/VERSIONS.txt) (MIT)
- **Typography:** IBM Plex Mono, Share Tech Mono, Press Start 2P, DSEG7 — see [docs/licenses/](docs/licenses/)

<div align="center">
  <sub>Made with obsession for tactile hardware & portable beat-making.</sub>
</div>
