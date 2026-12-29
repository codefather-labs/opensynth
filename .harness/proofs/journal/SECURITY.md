# Security Policy

## Supported Versions

Pocket Sampler is actively developed on the `main` branch. Security fixes are applied directly to `main`.

## Reporting a Vulnerability

If you discover a security issue — for example, related to Android audio capture permissions (`MediaProjection` / `RECORD_AUDIO`), native C++ memory safety in JNI/DSP code, or SQLite project file parsing — please **do not** open a public issue.

Instead, report it privately via **GitHub Security Advisories** (`Security` → `Advisories` → `Report a vulnerability` on [codefather-labs/pocket-sampler](https://github.com/codefather-labs/pocket-sampler/security/advisories)).

Please include:
- A clear description of the issue and affected component (`cpp/`, `audio/`, `model/`, `ui/`).
- Steps to reproduce or a minimal proof of concept.
- Android version and device model, if applicable.

We will acknowledge your report as promptly as possible and coordinate a fix before public disclosure.
