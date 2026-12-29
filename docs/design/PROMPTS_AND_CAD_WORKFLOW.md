# OpenSynth Hybrid Raster+Vector UI & CAD Blueprint Workflow

This document preserves the exact prompt templates, sprite-slicing rules, and programmatic X/Y CAD blueprint methodology used to design **OpenSynth** across Desktop (VST3 / CLAP / Standalone) and Android (Adaptive Landscape + Portrait).

---

## 1. Stage 1 — Full-Screen Flat UI Reference Prompts (Nano Banana)

### Core Prompt Rules
- Always enforce **flat 2D orthographic front-facing UI screenshot**: NO 3D perspective tilt, NO studio desk or hand background, NO marketing banner text outside the interface.
- Lock the **OmniFX Obsidian Studio** design tokens:
  - Canvas background: `#15171C` (pure matte obsidian, no noisy grid)
  - Module / Deck cards: `#1C1E24` / `#212328` with `1px` `#2E3138` hairline borders
  - Typography: clean geometric sans-serif (Inter / SF Pro) + crisp monospace readouts
  - Module accents: `Osc` `#38BDF8`, `Filter` `#22A2F2`, `Harmonics` `#F59E0B`, `Saturation` `#FB7185`, `Chorus` `#818CF8`, `Delay` `#34D399`, `Reverb` `#A78BFA`

### Desktop Reference Prompt Template
> Generate a crisp, ultra-clean, front-facing 16:9 flat 2D VST3 UI screenshot for "OpenSynth" in matte obsidian (`#15171C` / `#212328`, `1px` `#2E3138` borders):
> - **Z1 Top Header:** Dot-matrix "OpenSynth" logo left, centered `< Preset Name >` pill, `CPU % · RAM MB` telemetry, `AI Router`, `M/S`.
> - **Z2 Top Signal Chain Ribbon:** Vertical `In`/`Out` stereo LED meters flanking 7 color-coded module tiles (`Osc`, `Filter`, `Harmonics`, `Saturation`, `Chorus`, `Delay`, `Reverb`, `+`) with 3.5mm jacks.
> - **Z3 Hero Visualizer Stage:** Left 68% lush translucent emerald-teal stereo waveform ribbon + cerulean interactive Filter curve & translucent FFT spectrum (`+24..-24 dB`, `50..20k Hz`, `24 dB/oct` pill); Right 32% glowing amber-coral Analog Saturation S-Curve above 8-bar gradient Harmonic Overtone Spectrum (`2nd..7th, Air, Sub`).
> - **Z4 Modular Knob & CV Deck:** `LFO`/`Env` CV outputs + machined obsidian/titanium rotary knobs with thin 270° luminous arcs and 3.5mm CV-in jacks + sleek translucent curved any-to-any patch cables.
> - **Z5 Expressive Touch Deck:** Capacitive `PITCH` (cyan) & `MOD` (amber) touch strips with CV-out jacks beside a 2-octave MicroFreak gold-PCB capacitive touch keyboard with glowing X/Y/Z pressure halos.

### Android Reference Prompt Templates (Adaptive Landscape + Portrait)
- **Horizontal Landscape (16:9):** Compact top bar (`OpenSynth`, `< Preset >`, `CPU % · RAM MB`, `AI`, `Cables`), swipeable module ribbon with 3.5mm jacks & glowing cables, 55/45 split middle stage (waveform+filter/FFT left; 2×2 touch knobs + `Sat Curve / Harmonics` tab right), and thumb-ergonomic `PITCH`/`MOD` + full-width MicroFreak gold-PCB keyboard along the bottom.
- **Vertical Portrait (9:16):** Top bar (`OpenSynth`, `< Preset >`, `CPU/RAM`, `AI`), 5-tile swipeable module ribbon, hero waveform/filter/FFT + side-by-side `Analog Saturation` & `8-Bar Harmonics`, `LFO/Env` + 2×3 CV-patched knob grid, horizontal `PITCH`/`MOD` touch ribbons with CV jacks, and bottom scrollable MicroFreak gold-PCB keyboard.

---

## 2. Stage 2 — Unlit Reusable Raster Sprite Sheets (Nano Banana)

Generate 4 orthographic flat sheets on uniform solid `#141519` background with **NO baked active glow/finger lights** so 60 FPS animations are drawn cleanly in code:

1. **Sheet 1 (`OpenSynth_Sprite_1_Knobs_Jacks.jpg`, 3×2):** Matte & Titanium rotary knob caps (no outer colored ring), unplugged & active 3.5mm Eurorack hex jacks, unlit stereo LED meter housing, dot-matrix logo mark.
2. **Sheet 2 (`OpenSynth_Sprite_2_Module_Icons.jpg`, 5×2):** 10 luminous module icons (`Osc, Filter, Harmonics, Saturation, Chorus, Delay, Reverb, LFO, Env, +`) with NO text labels.
3. **Sheet 3 (`OpenSynth_Sprite_3_MicroFreak_Keyboard.jpg`, 16:9):** Unlit 2-octave MicroFreak gold-PCB keyboard (`14` white + `10` black `2-3-2-3`) with NO finger glow halos baked in.
4. **Sheet 4 (`OpenSynth_Sprite_4_Pitch_Mod_Panel.jpg`):** Unlit `PITCH` & `MOD` capacitive touch strip panel with tick rulers & 3.5mm CV jacks, NO active slider thumbs baked in.

### Strict 1:1 RGBA PNG Slicing Rules
- Every sliced sprite must be **32-bit RGBA PNG** with transparent exterior (`corner_alpha == 0`).
- **Always preserve exact 1:1 natural tight-box aspect ratio**:
  - Circular knobs & hex jacks: crop an exact top-anchored square (`w × w`) to exclude bottom drop shadows, then apply a circular AA mask (knobs) or BFS flood-fill alpha mask (jacks). Erase any static 12-o'clock tick on knobs so only the dynamic rotating needle renders.
  - Rectangular hardware bezels (`microfreak_keyboard.png` `1064×320` `AR=3.325`, `pitch_mod_panel.png` `212×320` `AR=0.662`, `meter_housing.png` `97×192` `AR=0.505`): crop exact tight bezel bounds and clip with a smooth anti-aliased rounded-rectangle alpha mask.

---

## 3. Stage 3 — Exact Programmatic X/Y CAD Layout Blueprints (`px`/`dp` + `mm`)

Render CAD layout skeletons programmatically (e.g., C# `System.Drawing` via PowerShell) rather than via generative AI text so every coordinate, margin, gap, and millimeter value is mathematically exact:
- **Desktop (`1280×720 px` = `338.7×190.5 mm` @ 96 DPI):** `docs/design/omnifx/OpenSynth_OmniFX_CAD_Blueprint_XY.png`
- **Android Landscape (`880×408 dp` = `148.0×68.6 mm` @ 6.5" phone):** `docs/design/android/OpenSynth_Android_Landscape_CAD_XY.png`
- **Android Portrait (`408×880 dp` = `68.6×148.0 mm` @ 6.5" phone):** `docs/design/android/OpenSynth_Android_Portrait_CAD_XY.png`
- Include top X and left Y rulers with both `px`/`dp` and `mm`, translucent color-coded zone rectangles, exact `(x, y, w, h)` callouts, knob/jack diameters, and locked 1:1 raster aspect ratios.
