//! Host-testable Android synth bridge wrapping `MobileSynthEngine` + `opensynth-preset`
//! + `TouchMapper`, exposing 100% of OpenSynth's 373 presets, 28 modules, universal cables,
//! 4 macros, MasterHallReverb, discrete MIDI/glissando, and 60 FPS oscilloscope telemetry.

use opensynth_core::voice::MobileSynthEngine;
use opensynth_core::{EngineProfile, ModuleKind, NodeId, ParamId, PortDirection, ALL_MODULE_KINDS};
use opensynth_preset::factory::factory_presets;
use opensynth_preset::{
    validate_for_profile, Preset, PresetCable, PresetModule, PresetParam, TierValidationReport,
};

use crate::touch::{TouchCalibration, TouchMapper, TouchMpeState};

pub struct AndroidSynthBridge {
    engine: Box<MobileSynthEngine>,
    mapper: TouchMapper,
    preset_bank: Vec<Preset>,
    current_index: usize,
    current_preset: Preset,
    macro_values: [f32; 4],
    master_reverb: [f32; 3],
    pitch_strip: f32,
    mod_strip: f32,
    scratch_l: [f32; 128],
    scratch_r: [f32; 128],
    scope_ring: [f32; 256],
    scope_write: usize,
    meter_l: f32,
    meter_r: f32,
}

impl AndroidSynthBridge {
    pub fn new(sample_rate: f32) -> Self {
        let profile = EngineProfile::android_mobile(sample_rate);
        let mut engine = MobileSynthEngine::new_boxed(profile);
        let master_reverb = [0.24_f32, 0.84, 0.34];
        engine.set_master_reverb(master_reverb[0], master_reverb[1], master_reverb[2]);

        let preset_bank = factory_presets();
        let current_preset = preset_bank
            .first()
            .cloned()
            .unwrap_or_else(opensynth_preset::factory::massive_neuro_reese);
        if let Ok(bp) = current_preset.to_blueprint() {
            let _ = engine.load_patch(&bp);
        }
        let macro_values = Self::compute_macro_values(&current_preset);

        Self {
            engine,
            mapper: TouchMapper::new(TouchCalibration::default()),
            preset_bank,
            current_index: 0,
            current_preset,
            macro_values,
            master_reverb,
            pitch_strip: 0.0,
            mod_strip: 0.25,
            scratch_l: [0.0; 128],
            scratch_r: [0.0; 128],
            scope_ring: [0.0; 256],
            scope_write: 0,
            meter_l: 0.0,
            meter_r: 0.0,
        }
    }

    fn compute_macro_values(preset: &Preset) -> [f32; 4] {
        let mut vals = [0.5f32; 4];
        for m in &preset.macros {
            let idx = m.macro_index as usize;
            if idx < 4 {
                if let Some(module) = preset.modules.iter().find(|n| n.id == m.target_node) {
                    if let Some(p) = module.params.iter().find(|p| p.id == m.target_param) {
                        let span = (m.max - m.min).abs().max(1e-6);
                        vals[idx] = ((p.value - m.min) / span).clamp(0.0, 1.0);
                    }
                }
            }
        }
        vals
    }

    fn reload_current_preset(&mut self) -> Result<(), String> {
        // First try compiling with ALL cables (including experimental Audio->CV, etc.).
        if let Ok(bp) = self.current_preset.to_blueprint() {
            if self.engine.load_patch(&bp).is_ok() {
                return Ok(());
            }
        }
        // If any physically-plugged cable is invalid (cycle, out->out, self-loop, port mismatch),
        // keep ALL cables physically in `current_preset.cables` (rendered red in UI),
        // and compile the DSP engine with the maximal valid subset so audio never breaks!
        let mut safe_preset = self.current_preset.clone();
        safe_preset.cables.clear();
        for c in &self.current_preset.cables {
            safe_preset.cables.push(c.clone());
            let ok = safe_preset
                .to_blueprint()
                .ok()
                .and_then(|bp| self.engine.load_patch(&bp).ok())
                .is_some();
            if !ok {
                safe_preset.cables.pop();
            }
        }
        if let Ok(bp) = safe_preset.to_blueprint() {
            let _ = self.engine.load_patch(&bp);
        }
        Ok(())
    }

    pub fn preset_count(&self) -> usize {
        self.preset_bank.len()
    }

    pub fn current_preset_index(&self) -> usize {
        self.current_index
    }

    pub fn preset_name(&self, index: usize) -> &str {
        self.preset_bank
            .get(index)
            .map(|p| p.metadata.name.as_str())
            .unwrap_or("")
    }

    pub fn preset_category(&self, index: usize) -> &str {
        self.preset_bank
            .get(index)
            .map(|p| p.metadata.category.as_str())
            .unwrap_or("")
    }

    pub fn load_preset_index(&mut self, index: usize) -> Result<TierValidationReport, String> {
        let preset = self
            .preset_bank
            .get(index)
            .cloned()
            .ok_or_else(|| format!("preset index out of bounds: {index}"))?;
        let report = validate_for_profile(&preset, &self.engine.profile());
        let bp = preset.to_blueprint().map_err(|e| e.to_string())?;
        self.engine
            .load_patch(&bp)
            .map_err(|e| format!("{:?}", e))?;
        self.current_index = index;
        self.macro_values = Self::compute_macro_values(&preset);
        self.current_preset = preset;
        Ok(report)
    }

    pub fn load_preset_json(&mut self, json: &str) -> Result<TierValidationReport, String> {
        let preset = Preset::from_json(json).map_err(|e| e.to_string())?;
        let report = validate_for_profile(&preset, &self.engine.profile());
        let bp = preset.to_blueprint().map_err(|e| e.to_string())?;
        self.engine
            .load_patch(&bp)
            .map_err(|e| format!("{:?}", e))?;
        self.macro_values = Self::compute_macro_values(&preset);
        self.current_preset = preset;
        Ok(report)
    }

    pub fn current_preset_json(&self) -> String {
        self.current_preset
            .to_json_pretty()
            .unwrap_or_else(|_| "{}".to_string())
    }

    /// Return a compact JSON catalog of all 28 `ModuleKind`s with their params & ports.
    pub fn module_catalog_json() -> String {
        let mut list = Vec::with_capacity(ALL_MODULE_KINDS.len());
        for &k in ALL_MODULE_KINDS {
            let params: Vec<serde_json::Value> = k
                .params()
                .iter()
                .map(|p| {
                    serde_json::json!({
                        "id": p.id.0,
                        "name": p.name,
                        "min": p.min,
                        "max": p.max,
                        "default": p.default,
                        "cv_port": p.cv_input_port.0,
                    })
                })
                .collect();
            let ports: Vec<serde_json::Value> = k
                .ports()
                .iter()
                .map(|p| {
                    serde_json::json!({
                        "id": p.id.0,
                        "name": p.name,
                        "dir": if p.direction == PortDirection::Output { "out" } else { "in" },
                        "kind": format!("{:?}", p.kind),
                    })
                })
                .collect();
            list.push(serde_json::json!({
                "kind": k.name(),
                "params": params,
                "ports": ports,
            }));
        }
        serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_string())
    }

    pub fn insert_module(&mut self, kind_name: &str) -> Result<u16, String> {
        let kind = ModuleKind::from_name(kind_name)
            .ok_or_else(|| format!("unknown module kind: {kind_name}"))?;
        let next_id = self
            .current_preset
            .modules
            .iter()
            .map(|m| m.id)
            .max()
            .unwrap_or(1)
            + 1;
        let params = kind
            .params()
            .iter()
            .map(|p| PresetParam {
                id: p.id.0,
                value: p.default,
            })
            .collect();
        self.current_preset.modules.push(PresetModule {
            id: next_id,
            kind: kind.name().to_string(),
            params,
            ui_pos: [0.0, 0.0],
        });

        // Auto-splice audio processors directly before OutputSink if it has audio in/out
        let ports = kind.ports();
        let has_audio_in = ports
            .iter()
            .any(|p| p.direction == PortDirection::Input && p.kind == opensynth_core::PortKind::Audio);
        let has_audio_out = ports
            .iter()
            .any(|p| p.direction == PortDirection::Output && p.kind == opensynth_core::PortKind::Audio);
        if has_audio_in && has_audio_out {
            if let Some(out_mod) = self
                .current_preset
                .modules
                .iter()
                .find(|m| m.kind == "OutputSink")
            {
                let out_id = out_mod.id;
                let in_p = ports
                    .iter()
                    .find(|p| p.direction == PortDirection::Input && p.kind == opensynth_core::PortKind::Audio)
                    .map(|p| p.id.0)
                    .unwrap_or(0);
                let out_p = ports
                    .iter()
                    .find(|p| p.direction == PortDirection::Output && p.kind == opensynth_core::PortKind::Audio)
                    .map(|p| p.id.0)
                    .unwrap_or(1);
                let mut rewired = false;
                for c in &mut self.current_preset.cables {
                    if c.to_node == out_id && c.to_port == 0 && !rewired {
                        c.to_node = next_id;
                        c.to_port = in_p;
                        rewired = true;
                    }
                }
                if rewired {
                    self.current_preset.cables.push(PresetCable {
                        from_node: next_id,
                        from_port: out_p,
                        to_node: out_id,
                        to_port: 0,
                        amount: 1.0,
                    });
                }
            }
        }
        self.reload_current_preset()?;
        Ok(next_id)
    }

    pub fn remove_module(&mut self, node_id: u16) -> Result<(), String> {
        self.current_preset.modules.retain(|m| m.id != node_id);
        self.current_preset
            .cables
            .retain(|c| c.from_node != node_id && c.to_node != node_id);
        self.reload_current_preset()
    }

    pub fn connect_cable(
        &mut self,
        from_node: u16,
        from_port: u8,
        to_node: u16,
        to_port: u8,
        amount: f32,
    ) -> Result<(), String> {
        self.current_preset.cables.push(PresetCable {
            from_node,
            from_port,
            to_node,
            to_port,
            amount,
        });
        self.reload_current_preset()
    }

    pub fn disconnect_cable(
        &mut self,
        from_node: u16,
        from_port: u8,
        to_node: u16,
        to_port: u8,
    ) -> Result<(), String> {
        self.current_preset.cables.retain(|c| {
            !(c.from_node == from_node
                && c.from_port == from_port
                && c.to_node == to_node
                && c.to_port == to_port)
        });
        self.reload_current_preset()
    }

    pub fn set_macro(&mut self, macro_idx: usize, normalized: f32) -> bool {
        if macro_idx >= 4 {
            return false;
        }
        let norm = normalized.clamp(0.0, 1.0);
        self.macro_values[macro_idx] = norm;
        if let Some(mapping) = self
            .current_preset
            .macros
            .iter()
            .find(|m| m.macro_index as usize == macro_idx)
            .cloned()
        {
            let val = mapping.min + norm * (mapping.max - mapping.min);
            self.set_param(mapping.target_node, mapping.target_param, val);
            true
        } else {
            false
        }
    }

    pub fn set_master_reverb(&mut self, mix: f32, decay: f32, damping: f32) {
        self.master_reverb = [
            mix.clamp(0.0, 0.85),
            decay.clamp(0.1, 0.98),
            damping.clamp(0.05, 0.95),
        ];
        self.engine
            .set_master_reverb(self.master_reverb[0], self.master_reverb[1], self.master_reverb[2]);
    }

    pub fn note_on_midi(&mut self, note_id: u32, midi_note: f32, velocity: f32) {
        self.engine.note_on(note_id, midi_note, velocity.clamp(0.05, 1.0));
        self.engine
            .update_expression(note_id, self.pitch_strip * 2.0, self.mod_strip, velocity);
    }

    pub fn update_note_expression(
        &mut self,
        note_id: u32,
        pitch_bend_semi: f32,
        slide_y: f32,
        pressure_z: f32,
    ) {
        self.engine.update_expression(
            note_id,
            self.pitch_strip * 2.0 + pitch_bend_semi,
            slide_y.max(self.mod_strip),
            pressure_z,
        );
    }

    pub fn note_off_midi(&mut self, note_id: u32) {
        self.engine.note_off(note_id);
    }

    pub fn set_pitch_strip(&mut self, val: f32) {
        self.pitch_strip = val.clamp(-1.0, 1.0);
    }

    pub fn set_mod_strip(&mut self, val: f32) {
        self.mod_strip = val.clamp(0.0, 1.0);
    }

    pub fn panic_all_notes_off(&mut self) {
        for id in 0..32u32 {
            self.engine.note_off(id);
        }
        let _ = self.reload_current_preset();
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
        if let Some(m) = self.current_preset.modules.iter_mut().find(|m| m.id == node_id) {
            if let Some(p) = m.params.iter_mut().find(|p| p.id == param_id) {
                p.value = value;
            } else {
                m.params.push(PresetParam {
                    id: param_id,
                    value,
                });
            }
        }
        self.engine
            .set_param(NodeId(node_id), ParamId(param_id), value);
    }

    pub fn active_voices(&self) -> usize {
        self.engine.active_voice_count()
    }

    pub fn active_pointers(&self) -> usize {
        self.mapper.active_pointer_count()
    }

    /// Copy the latest 256 mono oscilloscope samples in chronological order (oldest -> newest).
    pub fn copy_scope_samples(&self, dst: &mut [f32]) {
        let n = dst.len().min(self.scope_ring.len());
        let start = (self.scope_write + self.scope_ring.len() - n) % self.scope_ring.len();
        for i in 0..n {
            dst[i] = self.scope_ring[(start + i) % self.scope_ring.len()];
        }
    }

    /// Return smoothed stereo RMS meter levels `[L, R]` in `0.0..=1.2`.
    pub fn meter_levels(&self) -> [f32; 2] {
        [self.meter_l, self.meter_r]
    }

    /// Render stereo interleaved `f32` frames (called directly from Oboe's `on_audio_ready`).
    pub fn render_interleaved_f32(&mut self, interleaved: &mut [f32]) {
        let total_frames = interleaved.len() / 2;
        let mut offset = 0;
        let mut acc_l = 0.0_f32;
        let mut acc_r = 0.0_f32;
        while offset < total_frames {
            let chunk = (total_frames - offset).min(128);
            self.engine
                .render_stereo(&mut self.scratch_l[..chunk], &mut self.scratch_r[..chunk]);
            for i in 0..chunk {
                let l = self.scratch_l[i];
                let r = self.scratch_r[i];
                let idx = (offset + i) * 2;
                interleaved[idx] = l;
                interleaved[idx + 1] = r;
                acc_l += l * l;
                acc_r += r * r;
                // Decimate 1:4 into 256-sample UI scope ring (zero-alloc)
                if (offset + i) & 3 == 0 {
                    self.scope_ring[self.scope_write] = 0.5 * (l + r);
                    self.scope_write = (self.scope_write + 1) & 255;
                }
            }
            offset += chunk;
        }
        if total_frames > 0 {
            let inv = 1.0 / total_frames as f32;
            let rms_l = (acc_l * inv).sqrt() * 2.2;
            let rms_r = (acc_r * inv).sqrt() * 2.2;
            self.meter_l = (self.meter_l * 0.65 + rms_l * 0.35).clamp(0.0, 1.2);
            self.meter_r = (self.meter_r * 0.65 + rms_r * 0.35).clamp(0.0, 1.2);
        }
    }
}
