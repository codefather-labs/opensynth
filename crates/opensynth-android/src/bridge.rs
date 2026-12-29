//! Host-testable Android synth bridge wrapping `MobileSynthEngine` + `opensynth-preset` + `TouchMapper`.

use opensynth_core::voice::MobileSynthEngine;
use opensynth_core::{EngineProfile, NodeId, ParamId};
use opensynth_preset::factory::microfreak_expressive_pad;
use opensynth_preset::{validate_for_profile, Preset, TierValidationReport};

use crate::touch::{TouchCalibration, TouchMapper, TouchMpeState};

pub struct AndroidSynthBridge {
    engine: Box<MobileSynthEngine>,
    mapper: TouchMapper,
    scratch_l: [f32; 128],
    scratch_r: [f32; 128],
}

impl AndroidSynthBridge {
    pub fn new(sample_rate: f32) -> Self {
        let profile = EngineProfile::android_mobile(sample_rate);
        let mut engine = MobileSynthEngine::new_boxed(profile);
        let default_preset = microfreak_expressive_pad();
        if let Ok(bp) = default_preset.to_blueprint() {
            let _ = engine.load_patch(&bp);
        }
        Self {
            engine,
            mapper: TouchMapper::new(TouchCalibration::default()),
            scratch_l: [0.0; 128],
            scratch_r: [0.0; 128],
        }
    }

    pub fn load_preset_json(&mut self, json: &str) -> Result<TierValidationReport, String> {
        let preset = Preset::from_json(json).map_err(|e| e.to_string())?;
        let report = validate_for_profile(&preset, &self.engine.profile());
        let bp = preset.to_blueprint().map_err(|e| e.to_string())?;
        self.engine
            .load_patch(&bp)
            .map_err(|e| format!("{:?}", e))?;
        Ok(report)
    }

    pub fn note_touch_down(
        &mut self,
        pointer_id: u32,
        x_norm: f32,
        y_norm: f32,
        touch_major_px: f32,
        size_norm: f32,
        pressure_raw: f32,
    ) -> TouchMpeState {
        let st = self.mapper.touch_down(
            pointer_id,
            x_norm,
            y_norm,
            touch_major_px,
            size_norm,
            pressure_raw,
        );
        self.engine
            .note_on(pointer_id, st.base_note, st.pressure_z.max(0.25));
        self.engine
            .update_expression(pointer_id, st.pitch_bend_semitones, st.slide_y, st.pressure_z);
        st
    }

    pub fn note_touch_move(
        &mut self,
        pointer_id: u32,
        x_norm: f32,
        y_norm: f32,
        touch_major_px: f32,
        size_norm: f32,
        pressure_raw: f32,
    ) -> Option<TouchMpeState> {
        let st = self.mapper.touch_move(
            pointer_id,
            x_norm,
            y_norm,
            touch_major_px,
            size_norm,
            pressure_raw,
        )?;
        self.engine
            .update_expression(pointer_id, st.pitch_bend_semitones, st.slide_y, st.pressure_z);
        Some(st)
    }

    pub fn note_touch_up(&mut self, pointer_id: u32) {
        let _ = self.mapper.touch_up(pointer_id);
        self.engine.note_off(pointer_id);
    }

    pub fn set_param(&mut self, node_id: u16, param_id: u8, value: f32) {
        self.engine
            .set_param(NodeId(node_id), ParamId(param_id), value);
    }

    pub fn active_voices(&self) -> usize {
        self.engine.active_voice_count()
    }

    pub fn active_pointers(&self) -> usize {
        self.mapper.active_pointer_count()
    }

    /// Render stereo interleaved `f32` frames (called directly from Oboe's `on_audio_ready`).
    pub fn render_interleaved_f32(&mut self, interleaved: &mut [f32]) {
        let total_frames = interleaved.len() / 2;
        let mut offset = 0;
        while offset < total_frames {
            let chunk = (total_frames - offset).min(128);
            self.engine
                .render_stereo(&mut self.scratch_l[..chunk], &mut self.scratch_r[..chunk]);
            for i in 0..chunk {
                let idx = (offset + i) * 2;
                interleaved[idx] = self.scratch_l[i];
                interleaved[idx + 1] = self.scratch_r[i];
            }
            offset += chunk;
        }
    }
}
