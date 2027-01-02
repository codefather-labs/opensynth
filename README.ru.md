<div align="center">

# OpenSynth

**Флагманский `#![no_std]` zero-alloc модульный полифонический синтезатор — Desktop VST3 / CLAP / Standalone, Android MPE и будущий DIY-железный синт**

[![Rust](https://img.shields.io/badge/Rust-no__std%20zero--alloc-orange?logo=rust)](https://www.rust-lang.org/)
[![Plugins](https://img.shields.io/badge/DAW-VST3%20%7C%20CLAP%20%7C%20Standalone-38BDF8)](crates/opensynth-desktop)
[![Android](https://img.shields.io/badge/Android-Oboe%20%2B%20MPE%20Touch-34D399)](android)
[![Modules](https://img.shields.io/badge/Модули-30%20узлов-F59E0B)](crates/opensynth-core)
[![Presets](https://img.shields.io/badge/Пресеты-381%20студийный%20патч-A78BFA)](crates/opensynth-preset)
[![Oversampling](https://img.shields.io/badge/Per--Voice%20DSP-8x%20384kHz%20HIIR-1FD1A5)](docs/architecture/UNLEASHED_STAGE_A.md)
[![License](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue)](LICENSE-MIT)

**[English](README.md)** · **[Русский](README.ru.md)** · **[Архитектура](docs/architecture.md)** · **[Unleashed Этап A](docs/architecture/UNLEASHED_STAGE_A.md)** · **[Участие](CONTRIBUTING.md)**

<br/>

<img src="docs/design/omnifx/live_screenshot.png" alt="OpenSynth OmniFX Obsidian Studio Live UI" width="100%"/>

*Живой скриншот OpenSynth Standalone / VST3 с гибридным растрово-векторным интерфейсом **OmniFX Obsidian Studio**.*

</div>

---

## Ключевые возможности

- **True-Stereo `#![no_std]` Zero-Alloc DSP-ядро (`opensynth-core`)**: компилируется без аллокаций в куче для Desktop (VST3/CLAP/Standalone), Android (ARM/Oboe) и будущего железа (STM32H7 / Daisy Seed). Настоящая стерео-фильтрация L+R (`MoogLadderFilter`, `SvfFilter`), 8-линейный FDN `MasterHallReverb`, 7-голосый Supersaw, 8-табличный Wavetable и 2× oversampled `HarmonicExciter`.
- **Поголосный 8× (384 kHz) HIIR-оверсемплинг и `TubeSaturator8x`**: каскадный 2× HIIR polyphase half-band оверсемплер (`#![no_std]` zero-alloc, подавление алиасинга >17 dB) *на каждый голос до суммирования*, живой переключатель **`[ 2x | 4x | 8x 384kHz ]`** в шапке UI и 4 аналоговые топологии (`TubeTriode`, `DiscreteTransistor`, `TapeBias`, `AnalogWavefold`).
- **Мультифизический `ModalResonator` (24 моды)**: `#![no_std]` банк комплексных резонаторов с **4 физическими телами** (**String**, **AirColumn**, **Membrane** с бесселевыми модами, **SolidBody** колокол/стекло/маримба), встроенным Exciter (удар/смычок/дыхание + внешний `audio_in`) и полной CV/MPE модуляцией.
- **30 модульных узлов и свободная коммутация проводами**: подключайте любой аудио-, CV- или Gate-выход в любой вход модуля или CV-джек любой ручки — включая `TubeSaturator8x`, `ModalResonator`, `Lfo`, `AdsrEnv`, `SampleAndHold`, `RingMod`, `FmOsc`, `CombFilter`, `FormantFilter`, `GranularCloud`, `ShimmerPitchDelay`, `TapeSatComp`, `LoFiCrusher`, `StereoEqTilt`, `HarmonicExciter` и сенсорные полосы `PITCH`/`MOD`.
- **Гибридный растрово-векторный UI OmniFX + 7 скинов**: 24 вшитых 32-bit RGBA PNG спрайта (`include_bytes!`, ноль обращений к диску в DAW) + 60 FPS векторные визуализаторы: живой стерео-осциллограф, кривая фильтра + FFT-спектр, 24-полосный спектр `ModalResonator`, S-кривая `TubeSaturator8x`, 8-полосный спектр гармоник, **круговой HUD авто-свипа ручек по ПКМ** и **2-октавная сенсорная PCB-клавиатура в стиле MicroFreak** с живыми X/Y/Z ореолами.
- **381 студийный пресет (`.osynth`)**: переносимые JSON-патчи в 11 категориях (включая 8 новых флагманов **Unleashed 384kHz & Modal Physics**), звучащие идентично на Desktop и Android.
- **100% управление через AI Router (`opensynth-api` + `live_router.rs`)**: встроенный HTTP/JSON API для управления всеми 30 модулями, переключением `SetOversampling`, всеми ручками (по ID и имени), кабелями, 4 макросами, реверберацией и рендером WAV.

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
