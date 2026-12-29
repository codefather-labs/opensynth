<div align="center">

# OpenSynth

**Флагманский `#![no_std]` zero-alloc модульный полифонический синтезатор — Desktop VST3 / CLAP / Standalone, Android MPE и будущий DIY-железный синт**

[![Rust](https://img.shields.io/badge/Rust-no__std%20zero--alloc-orange?logo=rust)](https://www.rust-lang.org/)
[![Plugins](https://img.shields.io/badge/DAW-VST3%20%7C%20CLAP%20%7C%20Standalone-38BDF8)](crates/opensynth-desktop)
[![Android](https://img.shields.io/badge/Android-Oboe%20%2B%20MPE%20Touch-34D399)](android)
[![Modules](https://img.shields.io/badge/Модули-28%20узлов-F59E0B)](crates/opensynth-core)
[![Presets](https://img.shields.io/badge/Пресеты-373%20студийных%20патча-A78BFA)](crates/opensynth-preset)
[![License](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue)](LICENSE-MIT)

**[English](README.md)** · **[Русский](README.ru.md)** · **[Архитектура](docs/architecture.md)** · **[Участие](CONTRIBUTING.md)**

<br/>

<img src="docs/design/omnifx/live_screenshot.png" alt="OpenSynth OmniFX Obsidian Studio Live UI" width="100%"/>

*Живой скриншот OpenSynth Standalone / VST3 с гибридным растрово-векторным интерфейсом **OmniFX Obsidian Studio**.*

</div>

---

## Ключевые возможности

- **True-Stereo `#![no_std]` Zero-Alloc DSP-ядро (`opensynth-core`)**: компилируется без аллокаций в куче для Desktop (VST3/CLAP/Standalone), Android (ARM/Oboe) и будущего железа (STM32H7 / Daisy Seed). Настоящая стерео-фильтрация L+R (`MoogLadderFilter`, `SvfFilter`), 8-линейный FDN `MasterHallReverb`, 7-голосый Supersaw, 8-табличный Wavetable и 2× oversampled `HarmonicExciter`.
- **28 модульных узлов и свободная коммутация проводами**: подключайте любой аудио-, CV- или Gate-выход в любой вход модуля или CV-джек любой ручки — включая `Lfo`, `AdsrEnv`, `SampleAndHold`, `RingMod`, `FmOsc`, `CombFilter`, `FormantFilter`, `GranularCloud`, `ShimmerPitchDelay`, `TapeSatComp`, `LoFiCrusher`, `StereoEqTilt`, `HarmonicExciter` и сенсорные полосы `PITCH`/`MOD`.
- **Гибридный растрово-векторный UI OmniFX + 7 скинов**: 18 вшитых 32-bit RGBA PNG спрайтов (`include_bytes!`, ноль обращений к диску в DAW) + 60 FPS векторные визуализаторы: живой стерео-осциллограф, кривая фильтра + FFT-спектр, S-кривая аналоговой сатурации, 8-полосный спектр гармоник, **круговой HUD авто-свипа ручек по ПКМ** и **2-октавная сенсорная PCB-клавиатура в стиле MicroFreak** с живыми X/Y/Z ореолами.
- **373 студийных пресета (`.osynth`)**: переносимые JSON-патчи в 11 категориях, звучащие идентично на Desktop и Android.
- **100% управление через AI Router (`opensynth-api` + `live_router.rs`)**: встроенный HTTP/JSON API для управления всеми 28 модулями, всеми ручками (по ID и имени), кабелями, 4 макросами, реверберацией и рендера WAV.

---

## Быстрый старт

```bash
# 1. Полный прогон тестов всего workspace
cargo test --workspace

# 2. Запуск Desktop Standalone синтезатора (Release)
cargo run --release -p opensynth-desktop --bin opensynth-standalone

# 3. Самодиагностика аудио-движка
./target/release/opensynth-standalone --self-test

# 4. Сборка VST3 и CLAP плагинов для DAW (результат в target/bundled/)
cargo run -p xtask -- bundle opensynth-desktop --release
```

---

## Лицензия

Двойная лицензия **[MIT](LICENSE-MIT)** или **Apache-2.0** на ваш выбор.
