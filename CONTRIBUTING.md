# Contributing to OpenSynth

Thank you for your interest in contributing to **OpenSynth**!

## Core Engineering Invariants
1. **Zero-Alloc `#![no_std]` DSP Core**: `crates/opensynth-core` must remain strictly `#![no_std]` with zero heap allocations on the audio thread.
2. **Real-Time Safety**: Never lock mutexes, allocate memory, or perform disk/network I/O inside `process()` callbacks. Communicate via lock-free `rtrb` ring buffers.
3. **Cross-Platform Preset Portability**: Every `.osynth` preset must load and sound consistent across Desktop (VST3/CLAP/Standalone) and Android.
4. **Full Verification**: Run `cargo test --workspace` and `cargo check -p opensynth-core --no-default-features` before opening a Pull Request.

## Pull Request Flow
1. Fork the repository and create a feature branch from `main`.
2. Add unit and/or integration tests covering new DSP modules, UI widgets, or API endpoints.
3. Ensure `cargo test --workspace` passes with zero errors.
4. Submit a clear Pull Request describing the change and how it was verified.
