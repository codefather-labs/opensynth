# OpenSynth Unleashed — Stage A Architecture (CPU Beast Mode + Nano Banana UI)

Stage A unlocks multi-core desktop CPUs (e.g., AMD Ryzen 9 5950X) while keeping `crates/opensynth-core` strictly **`#![no_std]` and zero-allocation**, preserving 100% compatibility with Android (Oboe/JNI) and future MCU targets (STM32H7 / Daisy Seed).

---

## 1. Per-Voice Extreme Oversampling (1× / 2× / 4× / 8× — up to 384 kHz)

- **File:** `crates/opensynth-core/src/dsp/oversample.rs`
- **Algorithm:** Cascaded 2× **HIIR Polyphase All-Pass Half-Band** upsampling and decimation (`HalfBand2x` × 3 stages → 1×, 2×, 4×, 8×) using 4th-order parallel all-pass branches (`>75 dB` stopband attenuation).
- **Per-Voice Placement:** Nonlinearities are processed individually **inside each polyphonic voice before voice summing**, eliminating inter-voice intermodulation mud and high-frequency foldback aliasing (`17.11 dB` measured foldback suppression at 8× vs 1× on high-register wavefolding).
- **Adaptive Tiering (`crates/opensynth-core/src/profile.rs`):**
  - `HardwareMcu`: `1×` (48 kHz)
  - `AndroidMobile`: `2×` (96 kHz)
  - `DesktopUnleashed`: `4×` (192 kHz) or `8×` (`desktop_unleashed_8x`, **384 kHz**) switchable live via `EngineProfile::with_oversampling(os)`
- **Upgraded Filters & Shapers:** `MoogLadderFilter`, `SvfFilter`, and `OverdriveWavefolder` now honor `ctx.oversampling` up to `8×`.

### Module #28 — `TubeSaturator8x`
| Param ID | Name | Range | Default | CV Input Port | Description |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `0` | `drive` | `1.0 .. 16.0` | `3.2` | `1` (`drive_cv`) | Per-voice nonlinear input drive |
| `1` | `bias` | `0.0 .. 1.0` | `0.35` | `2` (`bias_cv`) | Asymmetric 2nd-harmonic bias (DC-compensated) |
| `2` | `topology` | `0.0 .. 3.0` | `0.0` | `2` (`bias_cv`) | `0=TubeTriode`, `1=DiscreteTransistor`, `2=TapeBias`, `3=AnalogWavefold` |
| `3` | `tone` | `0.0 .. 1.0` | `0.68` | `3` (`tone_cv`) | Post-saturation analog presence tilt/LP |
| `4` | `mix` | `0.0 .. 1.0` | `1.0` | `3` (`tone_cv`) | Dry/wet blend |

Ports: `0=audio_in`, `1=drive_cv`, `2=bias_cv`, `3=tone_cv`, `4=audio_out`, `5=audio_in_r`, `6=audio_out_r`.

---

## 2. Multi-Physics `ModalResonator` (Module #29)

- **File:** `crates/opensynth-core/src/dsp/modal.rs`
- **Engine:** Parallel bank of up to **24 damped 2-pole coupled-form complex resonators** (`z_k[n] = r_k e^{jω_k} z_k[n-1] + g_k u[n]`, $|r_k| \le 0.99985$), guaranteed blow-up-free under rapid LFO/MPE CV modulation.
- **Adaptive Mode Budget:** `8` modes on MCU (`1×`), `16` modes on Android (`2×`), `24` modes on Desktop Unleashed (`4×/8×`).
- **4 Physical Acoustic Bodies (`body_type`):**
  1. `0 = String`: Coupled-mass stiff string ($f_k = f_0 k \sqrt{1 + B k^2}$) with strike-point nodal comb nulls.
  2. `1 = AirColumn`: Acoustic wind/brass standing-wave bore morphing between closed-cylinder odd harmonics and conical open-pipe harmonics with resonant formant weighting.
  3. `2 = Membrane`: Circular drum membrane / Chladni plate using true inharmonic Bessel zeros ($j_{m,n}/j_{0,1} = 1.000, 1.593, 2.136, 2.295, 2.653, \dots$).
  4. `3 = SolidBody`: Smooth morph between Euler-Bernoulli free-free bar (marimba / crystal glass: `1.000, 2.756, 5.404, 8.933, ...`) and bronze church bell eigenfrequencies (`0.500, 1.000, 1.183, 1.506, 2.000, ...`).
- **Exciter:** Built-in velocity mallet strike impulse + continuous bow-friction / breath air-jet noise (`exciter`) + external `audio_in` (`PortId(0)`) so any oscillator can excite the resonator.
- **Zero-Duplication UI Export:** `modal_mode_spectrum(body_type, material, brightness, position)` is called directly by `opensynth-desktop` to render the live 24-bar modal spectrum.

| Param ID | Name | Range | Default | CV Input Port | Description |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `0` | `body_type` | `0.0 .. 3.0` | `0.0` | `2` (`material_cv`) | `0=String`, `1=AirColumn`, `2=Membrane`, `3=SolidBody` |
| `1` | `material` | `0.0 .. 1.0` | `0.35` | `2` (`material_cv`) | Stiffness / bore morph / skin tension / bar-to-bell |
| `2` | `damping` | `0.0 .. 1.0` | `0.42` | `3` (`damping_cv`) | Overall modal decay rate (`T60`) |
| `3` | `brightness` | `0.0 .. 1.0` | `0.65` | `3` (`damping_cv`) | High-frequency mode retention & mallet hardness |
| `4` | `exciter` | `0.0 .. 1.0` | `0.35` | `1` (`pitch_cv`) | Percussive mallet (`0`) to sustained bow/breath (`1`) |
| `5` | `position` | `0.05 .. 0.95` | `0.27` | `2` (`material_cv`) | Strike / bow position along body |
| `6` | `stereo_spread` | `0.0 .. 1.0` | `0.55` | `3` (`damping_cv`) | Alternating odd/even mode stereo panning |
| `7` | `mix` | `0.0 .. 1.0` | `1.0` | `3` (`damping_cv`) | Dry/wet blend |

Ports: `0=audio_in`, `1=pitch_cv`, `2=material_cv`, `3=damping_cv`, `4=audio_out`, `5=audio_out_r`.

---

## 3. 100% AI Router Coverage (30 Modules + Oversampling)

- **Headless API (`opensynth-api`):**
  - `GET /api/v1/catalog` dynamically lists all **30 modules** (including `TubeSaturator8x` and `ModalResonator`), every port, every parameter, and global `oversampling` (`1..8`).
  - `POST /api/v1/command` supports `{"cmd":"SetOversampling","factor":8}` alongside `AddModule`, `SetParam`, `SetParamByName`, `ConnectCable`, `Batch`, `LoadFactoryPresetByName`, and `RenderWav`.
- **Live Desktop Router (`crates/opensynth-desktop/src/live_router.rs`):**
  - `GET /api/v1/state` returns live `theme`, `oversampling`, `master_reverb`, and `preset`.
  - `POST /api/v1/ui` supports `{"action":"SetOversampling","factor":8}`, `LoadPresetByName`, `AddModule`, `SetParam`, `SetParamByName`, `Batch`, etc.

---

## 4. Nano Banana UI Assets, CAD Blueprint & 8 Unleashed Presets

- **Design Archive:** `docs/design/unleashed/`
  - `OpenSynth_Unleashed_FullConsole_Concept.jpg` — 2D orthographic OmniFX Unleashed 384 kHz concept
  - `OpenSynth_Unleashed_Sprites_Sheet.jpg` — 3×2 icon sprite sheet
  - `OpenSynth_Unleashed_StageA_CAD_XY.png` — Exact 1280×720 (`px`/`mm`) CAD layout blueprint
  - `live_unleashed_stage_a.png` — Live Standalone capture showing `[ 2x | 4x | 8x 384kHz ]`
- **Embedded 32-bit RGBA Sprites (18 → 24):** `icon_modal.png`, `icon_tube8x.png`, `body_string.png`, `body_wind.png`, `body_membrane.png`, `body_solid.png` in `crates/opensynth-desktop/assets/ui_omnifx/`.
- **8 New Factory Presets (`crates/opensynth-preset/src/unleashed.rs`, 373 → 381 total):**
  1. `Unleashed 384kHz Tube Bass`
  2. `Unleashed 8x Analog Brass`
  3. `Unleashed 8x West-Coast Fold`
  4. `Modal Bowed Cello String`
  5. `Modal Bamboo Wind Column`
  6. `Modal Tribal Tabla Membrane`
  7. `Modal Cathedral Bronze Bell`
  8. `Unleashed Hybrid Modal+8x Lead`
- **Reproducible Audio Demo Generator:** `cargo run --release -p opensynth-preset --example render_unleashed_demos`
