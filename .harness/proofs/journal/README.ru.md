<div align="center">

<img src="docs/assets/hero-banner.png" alt="Pocket Sampler — Тактильный карманный сэмплер для Android" width="100%" />

# POCKET SAMPLER

**Тактильный карманный сэмплер-грувбокс для Android в духе Teenage Engineering EP-133 K.O. II.**

*Поймай любой звук — из Spotify, YouTube, микрофона или файла — прямо в пэд. Обрежь, нарежь, замедли, пропусти через вокодер, поскретчь и собери целый бит с задержкой ~15 мс.*

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-FF4D1A?style=for-the-badge)](LICENSE)
[![Platform: Android 10+](https://img.shields.io/badge/Android-10%2B-1E1E1E?style=for-the-badge&logo=android&logoColor=3DDC84)](android/)
[![Kotlin + Compose](https://img.shields.io/badge/Kotlin-Jetpack%20Compose-1E1E1E?style=for-the-badge&logo=kotlin&logoColor=7F52FF)](android/app/src/main/java/dev/pocketsampler/)
[![C++20 + Oboe](https://img.shields.io/badge/Engine-C%2B%2B20%20%2F%20Oboe-1E1E1E?style=for-the-badge&logo=cplusplus&logoColor=00599C)](android/app/src/main/cpp/)
[![Latency ~15ms](https://img.shields.io/badge/Latency-~15ms%20AAudio-FF4D1A?style=for-the-badge)](docs/STATUS.md)

[English](README.md) · **Русский** · [Руководство](docs/MANUAL.md) · [Статус и план](docs/STATUS.md) · [Спецификация](docs/SPEC.md)

</div>

---

## О проекте

Большинство мобильных сэмплеров выглядят как тесные урезанные DAW. **Pocket Sampler** спроектирован как настоящий карманный железный инструмент — матовый каменно-серый корпус, тактильная сетка 4×4, контрастный OLED-дисплей и мгновенный цикл **«поймал звук → нарезал → сыграл бит»** на базе нативного аудиодвижка C++20 / Oboe.

<div align="center">
  <img src="docs/assets/feature-showcase.png" alt="Галерея режимов Pocket Sampler — 64-Pad Sampler, FX Rack & Vocoder, Track & Vinyl Scratch" width="100%" />
</div>

---

## Возможности

### Тактильный сэмплер на 64 пэда
- **4 банка × 16 мультитач-пэдов** (64 слота + отдельный слот предпрослушки) с живыми индикаторами состояния (пустой / загружен / выбран / звучит / вооружён / запись).
- **Аудиодвижок C++20 / Oboe (AAudio) с задержкой ~15 мс**: атака 2 мс и релиз 10 мс без щелчков, деклик при повторном ударе, режимы `GATE / ONESHOT`, 4 choke-группы.
- **Захват системного звука (`SYSTEM`) и микрофона (`MIC`)** — запись из любых приложений (YouTube, Spotify и др.) прямо на пэд, автообрезка тишины и мгновенный выбор `KEEP / EDIT / UNDO`.
- **Varispeed и независимый Time-Stretch** — виниловая связка `SPEED + PITCH` (0.25×–4×) или раздельное изменение скорости и высоты на базе **Signalsmith Stretch** + пресеты `SLOWED / NORMAL / NIGHTCORE`.

### Полноценная студия битмейкинга и лайва
| Модуль | Что умеет |
| :--- | :--- |
| **Редактор волны** | Зум и сдвиг двумя пальцами, мини-карта, стерео-дорожки, `TRIM`, `CUT`, `DELETE`, `SILENCE`, `COPY/PASTE`, `FADE IN/OUT`, `NORMALIZE`, `REVERSE`, `GAIN`, прослушивание петли, `SHIFT + перетащить` выделение прямо на пэд |
| **Секвенсор (`SEQ`)** | 99 паттернов на группу (1/2/4 такта), сцены с точной сменой (`NOW / BAR / PATTERN`), шаговая сетка + микросдвиг и длина нот, живая запись с квантизацией (`REC`), `SWING`, `GROOVE` |
| **Аранжировщик (`TRACK`)** | Свободные дорожки для клипов паттернов и аудиоклипов пэдов, перетаскиваемый `LOOP`, `SHIFT + пэд → аудиоклип`, специальный ландшафтный режим с рядом пэдов |
| **Вариативность и глитч** | **MUTATE** (7 трансформаций паттерна + пила громкости + `SAVE AS PATTERN`) и **CHAOS** (ломка микса в ритм, аккорды в тональности звуков и визуальные помехи на всех OLED-дисплеях) |
| **Лаборатория `SLICER`** | 4 слота нарезки, режимы `TRANSIENT` (по атакам) и `EQUAL`, изменение числа срезов на лету, ручные `START/END`, двусторонняя связь `SPREAD TO PADS` |
| **`SCRATCH` и винил** | Отдельная вертушка **SCRATCH** для любого пэда + мастер-пластинка на **MIX** (`33/45 RPM`, инерция мотора, `PITCH ±8/16/50%`, скретч вперёд/назад, `CUT`, `KEY LOCK`) |
| **`KEYS + ARP` и `TUNE`** | Хроматическая и ладовая клавиатура (7 ладов, `POLY/MONO`, ADSR, арпеджиатор, отправка нот в вокодер) + анализатор ноты/тональности/аккорда и автотюн `SCALE / FIX KEY` |

### Стойка эффектов, вокодер и голосовой процессор
- **Свой канал и цепочка эффектов у каждого пэда (до 8 слотов)** + **4 шины групп A–D** + **MASTER-шина** с микшером `VOL / PAN / M / S`, индикаторами клиппинга и CPU.
- **Набор DSP-эффектов**: `DELAY`, `REVERB`, `DISTORTION`, `CHORUS`, `FILTER`, `COMPRESSOR`, `LIMITER`, `HARMONIZER`, `LO-FI`, `VINYL`, `RETRO` и параметрический **EQ** в стиле Pro-Q (с `SOLO` дельты выделенной полосы).
- **VOCODER / TALK BOX** — два движка (`VOWEL / TUBE`, `DRY / GRIT / METAL / DOUBLE`), режимы нот `FOLLOW / CHORD / NOTE`, живая игра с пэдов `KEYS` и **21 встроенный пресет** (Daft Punk ×6, Tube Talk, The Prodigy и др.).
- **VOICE** — голосовой процессор из 7 блоков (`PITCH / FORMANT / HARMONY / DOUBLE / WAH / CHAR / SPACE`) с 10 пресетами.
- **MACROS** — 12 эффектов на удержание + до **64 пользовательских макро-пэдов** в банках A–D.
- **Неубиваемая история на 200 шагов** — каждое действие сохраняется в SQLite и переживает перезапуск приложения.

---

## Галерея экранов

| Главный сэмплер (64 пэда) | Шаговый секвенсор | Вокодер / Talk Box |
| :---: | :---: | :---: |
| <img src="docs/design/CURRENT-reference.png" alt="Главный экран сэмплера" width="240" /> | <img src="docs/design/output/11a-seq-steps.png" alt="Секвенсор" width="240" /> | <img src="docs/design/output/20j-fx-vocoder.png" alt="Вокодер и Talk Box" width="240" /> |

| Лаборатория SLICER | Вертушка SCRATCH | Аранжировщик TRACK |
| :---: | :---: | :---: |
| <img src="docs/design/output/29a-slicer.png" alt="Slicer" width="240" /> | <img src="docs/design/output/30a-scratch.png" alt="Scratch" width="240" /> | <img src="docs/design/output/32d-track-final.png" alt="Track" width="240" /> |

---

## Архитектура и аудио-пайплайн

<div align="center">
  <img src="docs/assets/architecture-banner.png" alt="Архитектура аудиодвижка Pocket Sampler" width="100%" />
</div>

```mermaid
flowchart LR
    A["CaptureService<br/>Звук системы / Микрофон"] --> B["Движок C++20 / Oboe<br/>64 слота · Signalsmith Stretch"]
    B --> C["Цепочки FX на пэд<br/>EQ · Vocoder · Voice · Macros"]
    C --> D["Шины групп A–D<br/>Mix · Виниловая дека"]
    D --> E["Мастер-лимитер<br/>Выход AAudio (~15 мс)"]
    F["UI Jetpack Compose<br/>SQLite · 200 шагов Undo"] <-->|JNI Lock-Free Bridge| B
```

### Стек технологий
| Слой | Технологии |
| :--- | :--- |
| **UI и взаимодействие** | Kotlin, Jetpack Compose, кастомные промышленные компоненты и OLED-графика |
| **Аудиодвижок** | C++20, Google **Oboe** (AAudio / OpenSL ES), кастомные DSP-эффекты и вокодер |
| **Time-Stretch / Pitch** | **Signalsmith Stretch** и **Signalsmith Linear** (MIT, в репозитории) |
| **Хранение состояния** | SQLite с транзакционной историей Undo/Redo на 200 шагов |
| **Ориентир** | Android 10+ (API 29+), эталонное устройство Galaxy S26 Ultra |

---

## Сборка из исходников

### Требования
- **Android SDK** (`compileSdk 37`)
- **Android NDK** `30.0.16248370`
- **CMake** `4.1.2`
- **JDK 17+** (подойдёт встроенный JBR из Android Studio)
- Путь к SDK указать в `android/local.properties` (`sdk.dir=...`)

### Сборка и установка (Debug APK)

```bash
cd android
JAVA_HOME="/c/Program Files/Android/Android Studio/jbr" ./gradlew assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

### Быстрый запуск нужного экрана (для отладки и скриншотов)

```bash
adb shell am start -n dev.pocketsampler/.MainActivity --ei tab 1                      # 0=SAMPLE, 1=SEQ, 2=FX, 3=MIX
adb shell am start -n dev.pocketsampler/.MainActivity --es mode Keys                  # Keys, Chop, Punch
adb shell am start -n dev.pocketsampler/.MainActivity --es screen Settings            # Projects, Library, Settings, Gallery
adb shell am start -n dev.pocketsampler/.MainActivity --ei editSlot 0 --ei editTab 3  # Редактор волны
```

---

## Структура репозитория

```text
pocket-sampler/
├── android/
│   └── app/src/main/
│       ├── cpp/                  # Нативный движок C++20 / Oboe, JNI, Signalsmith Stretch/Linear
│       └── java/dev/pocketsampler/
│           ├── audio/            # Engine (JNI), CaptureService, Renderer, VinylDeck, KeysPlayer, TuneAnalyzer
│           ├── model/            # Audio, Project (состояние + история), Track, Mix, Slicer, Mutate, Store (SQLite)
│           └── ui/               # Экраны + components/ (пэды, ручки, фейдеры, OLED LCD, XY-панель)
├── design-assets/                # Иконки (SVG + Android VectorDrawable)
├── docs/
│   ├── assets/                   # Баннеры и визуалы для оформления репозитория
│   ├── design/                   # Дизайн-система, токены и макеты всех экранов
│   ├── plans/                    # Планы и спецификации фич
│   ├── MANUAL.md                 # Подробное руководство по всем кнопкам и жестам
│   ├── SPEC.md                   # Требования с приоритетами и принятыми решениями
│   ├── STATUS.md                 # Текущий статус, заглушки и техдолг
│   └── CHECKPOINT.md             # Актуальный чекпоинт разработки
└── tools/                        # Офлайн-тесты C++ DSP (`dsptest/`), генерация текстур и иконок
```

---

## Документация

| Файл | Что внутри |
| :--- | :--- |
| [docs/MANUAL.md](docs/MANUAL.md) | Полное руководство: каждый экран, кнопка, жест и `SHIFT`-комбинации |
| [docs/STATUS.md](docs/STATUS.md) | Сводка: что работает, карта заглушек, техдолг и план — **начинать отсюда** |
| [docs/SPEC.md](docs/SPEC.md) | Все требования с приоритетами и принятыми архитектурными решениями |
| [docs/CHECKPOINT.md](docs/CHECKPOINT.md) | Последний чекпоинт и ближайшие шаги |
| [docs/design/design-tokens.md](docs/design/design-tokens.md) | Цвета, размеры, шрифты и токены интерфейса |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Инструкция для контрибьюторов, сборка и офлайн-проверка DSP |

---

## Лицензия и благодарности

- **Лицензия:** [GNU General Public License v3.0](LICENSE)
- **DSP и аудио:** [Google Oboe](https://github.com/google/oboe), [Signalsmith Stretch / Linear](android/app/src/main/cpp/third_party/VERSIONS.txt) (MIT)
- **Шрифты:** IBM Plex Mono, Share Tech Mono, Press Start 2P, DSEG7 — см. [docs/licenses/](docs/licenses/)

<div align="center">
  <sub>Сделано с любовью к тактильному железу и карманному битмейкингу.</sub>
</div>
