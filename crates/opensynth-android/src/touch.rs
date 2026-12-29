//! Calibrated MicroFreak-style multi-touch MPE mapper for Android `MotionEvent` axes:
//! - X (`0.0..=1.0`): initial MIDI note + continuous pitch bend slide in semitones
//! - Y (`0.0..=1.0`): continuous timbre / wavetable / filter slide modulation
//! - Z (`touch_major_px`, `size_norm`, `pressure_raw`): calibrated capacitive contact-area polyphonic aftertouch

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TouchCalibration {
    /// Lowest MIDI note at X = 0.0 (default C3 = 48.0).
    pub base_midi_note: f32,
    /// Total semitone span across the touch surface width (default 24.0 = 2 octaves, like MicroFreak).
    pub semitone_span: f32,
    /// Minimum expected `MotionEvent.getTouchMajor()` in pixels for light touch.
    pub min_touch_major_px: f32,
    /// Maximum expected `MotionEvent.getTouchMajor()` in pixels for flat/heavy finger press.
    pub max_touch_major_px: f32,
}

impl Default for TouchCalibration {
    fn default() -> Self {
        Self {
            base_midi_note: 48.0,
            semitone_span: 24.0,
            min_touch_major_px: 18.0,
            max_touch_major_px: 110.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TouchMpeState {
    pub pointer_id: u32,
    pub base_note: f32,
    pub pitch_bend_semitones: f32,
    pub slide_y: f32,
    pub pressure_z: f32,
}

pub struct TouchMapper {
    pub cal: TouchCalibration,
    active: HashMap<u32, TouchMpeState>,
}

impl Default for TouchMapper {
    fn default() -> Self {
        Self::new(TouchCalibration::default())
    }
}

impl TouchMapper {
    pub fn new(cal: TouchCalibration) -> Self {
        Self {
            cal,
            active: HashMap::new(),
        }
    }

    /// Compute calibrated capacitive aftertouch Z in `[0.0, 1.0]` from Android `MotionEvent` axes.
    pub fn compute_pressure_z(&self, touch_major_px: f32, size_norm: f32, pressure_raw: f32) -> f32 {
        let major_span = (self.cal.max_touch_major_px - self.cal.min_touch_major_px).max(1.0);
        let from_major = ((touch_major_px - self.cal.min_touch_major_px) / major_span).clamp(0.0, 1.0);
        let from_size = size_norm.clamp(0.0, 1.0);
        let from_press = pressure_raw.clamp(0.0, 1.0);

        if touch_major_px > 0.0 {
            // Capacitive area (touchMajor) is primary on Android, blended with size & raw pressure.
            (from_major * 0.65 + from_size * 0.20 + from_press * 0.15).clamp(0.0, 1.0)
        } else if size_norm > 0.0 {
            (from_size * 0.6 + from_press * 0.4).clamp(0.0, 1.0)
        } else {
            from_press
        }
    }

    pub fn touch_down(
        &mut self,
        pointer_id: u32,
        x_norm: f32,
        y_norm: f32,
        touch_major_px: f32,
        size_norm: f32,
        pressure_raw: f32,
    ) -> TouchMpeState {
        let x = x_norm.clamp(0.0, 1.0);
        let y = y_norm.clamp(0.0, 1.0);
        let base_note = self.cal.base_midi_note + (x * self.cal.semitone_span).round();
        let z = self.compute_pressure_z(touch_major_px, size_norm, pressure_raw);
        let st = TouchMpeState {
            pointer_id,
            base_note,
            pitch_bend_semitones: 0.0,
            slide_y: y,
            pressure_z: z,
        };
        self.active.insert(pointer_id, st);
        st
    }

    pub fn touch_move(
        &mut self,
        pointer_id: u32,
        x_norm: f32,
        y_norm: f32,
        touch_major_px: f32,
        size_norm: f32,
        pressure_raw: f32,
    ) -> Option<TouchMpeState> {
        let x = x_norm.clamp(0.0, 1.0);
        let y = y_norm.clamp(0.0, 1.0);
        let z = self.compute_pressure_z(touch_major_px, size_norm, pressure_raw);
        let entry = self.active.get_mut(&pointer_id)?;
        let target_note = self.cal.base_midi_note + x * self.cal.semitone_span;
        entry.pitch_bend_semitones = target_note - entry.base_note;
        entry.slide_y = y;
        // Light exponential smoothing on capacitive area jitter
        entry.pressure_z = entry.pressure_z * 0.35 + z * 0.65;
        Some(*entry)
    }

    pub fn touch_up(&mut self, pointer_id: u32) -> Option<TouchMpeState> {
        self.active.remove(&pointer_id)
    }

    pub fn active_pointer_count(&self) -> usize {
        self.active.len()
    }
}
