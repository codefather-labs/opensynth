# Contributing to Pocket Sampler

Thank you for your interest in contributing to **Pocket Sampler**! Whether you are fixing an audio glitch, refining a Jetpack Compose hardware component, adding a new DSP effect, or improving documentation, your help is welcome.

## Getting Started

### Prerequisites
- **Android SDK** (`compileSdk 37`)
- **Android NDK** `30.0.16248370`
- **CMake** `4.1.2`
- **JDK 17+** (Android Studio's bundled JBR works out of the box)

### Building Locally
1. Fork and clone the repository:
   ```bash
   git clone https://github.com/codefather-labs/pocket-sampler.git
   cd pocket-sampler
   ```
2. Configure `android/local.properties` with your Android SDK path (`sdk.dir=...`).
3. Build and install the debug APK:
   ```bash
   cd android
   JAVA_HOME="/c/Program Files/Android/Android Studio/jbr" ./gradlew assembleDebug
   adb install -r app/build/outputs/apk/debug/app-debug.apk
   ```

## Engineering Guidelines

### Real-Time Audio Safety (C++20 / Oboe)
- **Zero heap allocations, zero locks, and zero blocking I/O** on the Oboe audio callback thread (`android/app/src/main/cpp/`).
- Validate new DSP algorithms offline first using the C++ test harness in `tools/dsptest/` before wiring them into the live engine.
- Check for clicks, DC offset, NaN/Inf, and level drops across sample rates and buffer sizes.

### UI & Design Fidelity (Kotlin / Jetpack Compose)
- Follow the industrial design tokens in [`docs/design/design-tokens.md`](docs/design/design-tokens.md) and screen references in [`docs/design/output/`](docs/design/output/).
- Keep interactive controls responsive under multi-touch and verify both portrait and `TRACK` landscape layouts.
- Preserve SQLite 200-step undo/redo compatibility for all project state mutations.

### Documentation & Specs
- Read [`docs/STATUS.md`](docs/STATUS.md) and [`docs/SPEC.md`](docs/SPEC.md) before starting a larger feature so your work aligns with existing design decisions.
- Update `docs/MANUAL.md` if you add or change user-facing buttons, gestures, or `SHIFT` combos.

## Submitting a Pull Request
1. Create a focused feature or fix branch from `main`.
2. Keep commits clean and descriptive (e.g. `feat(dsp): ...`, `fix(ui): ...`, `docs: ...`).
3. Open a Pull Request using the PR template and include screenshots or audio recordings for UI/DSP changes.

By contributing, you agree that your contributions will be licensed under the **GNU General Public License v3.0** (`LICENSE`).
