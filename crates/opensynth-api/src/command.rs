//! Unified `GraphCommand` bus & `CommandProcessor` shared by UI, DAW, AI Router, and Debug Router.

use opensynth_core::voice::DesktopSynthEngine;
use opensynth_core::{
    EngineProfile, ModuleKind, NodeId, ParamId, PortDirection, PortKind, ALL_MODULE_KINDS,
};
use opensynth_preset::factory::{factory_presets, minimoog_9k_bass};
use opensynth_preset::{
    validate_for_profile, MacroMapping, Preset, PresetCable, PresetModule, PresetParam,
    TierValidationReport,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogPort {
    pub id: u8,
    pub name: String,
    pub kind: String,
    pub direction: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogParam {
    pub id: u8,
    pub name: String,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub cv_input_port: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogModule {
    pub kind: String,
    pub ports: Vec<CatalogPort>,
    pub params: Vec<CatalogParam>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd")]
pub enum GraphCommand {
    ListCatalog,
    GetGraph,
    ClearGraph,
    AddModule {
        id: u16,
        kind: String,
        #[serde(default)]
        ui_pos: [f32; 2],
    },
    RemoveModule {
        id: u16,
    },
    ConnectCable {
        from_node: u16,
        from_port: u8,
        to_node: u16,
        to_port: u8,
        #[serde(default = "default_amount")]
        amount: f32,
    },
    DisconnectCable {
        from_node: u16,
        from_port: u8,
        to_node: u16,
        to_port: u8,
    },
    SetParam {
        node_id: u16,
        param_id: u8,
        value: f32,
    },
    SetParamByName {
        node_id: u16,
        param_name: String,
        value: f32,
    },
    SetMasterReverb {
        mix: f32,
        decay: f32,
        damping: f32,
    },
    SetOversampling {
        factor: u8,
    },
    SetMetadata {
        name: Option<String>,
        category: Option<String>,
        author: Option<String>,
        tags: Option<Vec<String>>,
    },
    SetMacroMapping {
        macro_index: u8,
        label: String,
        target_node: u16,
        target_param: u8,
        min: f32,
        max: f32,
    },
    ClearMacros,
    ListFactoryPresets,
    LoadFactoryPresetByName {
        name: String,
    },
    Batch {
        commands: Vec<GraphCommand>,
    },
    LoadPreset {
        preset: Preset,
    },
    ExportPreset,
    TriggerNote {
        note_id: u32,
        midi_note: f32,
        velocity: f32,
        gate: bool,
    },
    UpdateExpression {
        note_id: u32,
        pitch_bend_semitones: f32,
        slide_y: f32,
        pressure_z: f32,
    },
    RenderPreviewWav {
        midi_note: f32,
        duration_secs: f32,
    },
}

fn default_amount() -> f32 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderStats {
    pub sample_rate: u32,
    pub frames: usize,
    pub rms: f32,
    pub peak: f32,
    pub wav_bytes_len: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetSummary {
    pub index: usize,
    pub name: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum CommandResponse {
    Ok {
        message: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        validation: Option<TierValidationReport>,
    },
    Catalog {
        modules: Vec<CatalogModule>,
        master_params: Vec<CatalogParam>,
    },
    Presets {
        presets: Vec<PresetSummary>,
    },
    BatchResult {
        results: Vec<CommandResponse>,
    },
    Graph {
        preset: Preset,
    },
    Render {
        stats: RenderStats,
    },
    Error {
        error: String,
    },
}

/// Single source of truth mutating the live `Preset` and compiled `DesktopSynthEngine`.
pub struct CommandProcessor {
    profile: EngineProfile,
    preset: Preset,
    engine: Box<DesktopSynthEngine>,
    master_reverb: (f32, f32, f32),
    history: Vec<Preset>,
}

impl CommandProcessor {
    pub fn new(profile: EngineProfile) -> Self {
        let preset = minimoog_9k_bass();
        let mut engine = DesktopSynthEngine::new_boxed(profile);
        engine.set_master_reverb(0.24, 0.84, 0.34);
        if let Ok(bp) = preset.to_blueprint() {
            let _ = engine.load_patch(&bp);
        }
        Self {
            profile,
            preset,
            engine,
            master_reverb: (0.24, 0.84, 0.34),
            history: Vec::new(),
        }
    }

    pub fn master_reverb(&self) -> (f32, f32, f32) {
        self.master_reverb
    }

    pub fn master_params_catalog() -> Vec<CatalogParam> {
        vec![
            CatalogParam { id: 0, name: "master_gain".into(), min: 0.0, max: 1.4, default: 0.90, cv_input_port: 0 },
            CatalogParam { id: 1, name: "master_reverb_mix".into(), min: 0.0, max: 0.85, default: 0.24, cv_input_port: 0 },
            CatalogParam { id: 2, name: "master_reverb_decay".into(), min: 0.0, max: 0.96, default: 0.84, cv_input_port: 0 },
            CatalogParam { id: 3, name: "master_reverb_damping".into(), min: 0.0, max: 0.95, default: 0.34, cv_input_port: 0 },
            CatalogParam { id: 4, name: "oversampling".into(), min: 1.0, max: 8.0, default: 8.0, cv_input_port: 0 },
        ]
    }

    pub fn preset_summaries() -> Vec<PresetSummary> {
        factory_presets()
            .into_iter()
            .enumerate()
            .map(|(index, p)| PresetSummary {
                index,
                name: p.metadata.name,
                category: p.metadata.category,
            })
            .collect()
    }

    pub fn preset(&self) -> &Preset {
        &self.preset
    }

    pub fn profile(&self) -> EngineProfile {
        self.profile
    }

    pub fn history_len(&self) -> usize {
        self.history.len()
    }

    pub fn catalog() -> Vec<CatalogModule> {
        ALL_MODULE_KINDS
            .iter()
            .map(|&kind| {
                let ports = kind
                    .ports()
                    .iter()
                    .map(|p| CatalogPort {
                        id: p.id.0,
                        name: p.name.to_string(),
                        kind: match p.kind {
                            PortKind::Audio => "Audio",
                            PortKind::Cv => "Cv",
                            PortKind::Gate => "Gate",
                        }
                        .to_string(),
                        direction: match p.direction {
                            PortDirection::Input => "Input",
                            PortDirection::Output => "Output",
                        }
                        .to_string(),
                    })
                    .collect();
                let params = kind
                    .params()
                    .iter()
                    .map(|p| CatalogParam {
                        id: p.id.0,
                        name: p.name.to_string(),
                        min: p.min,
                        max: p.max,
                        default: p.default,
                        cv_input_port: p.cv_input_port.0,
                    })
                    .collect();
                CatalogModule {
                    kind: kind.name().to_string(),
                    ports,
                    params,
                }
            })
            .collect()
    }

    fn push_history(&mut self) {
        if self.history.len() >= 32 {
            self.history.remove(0);
        }
        self.history.push(self.preset.clone());
    }

    /// Roll back to the previous preset snapshot (used by `/debug/step-back` and undo).
    pub fn step_back(&mut self) -> Result<(), String> {
        let Some(prev) = self.history.pop() else {
            return Err("no history snapshot available".into());
        };
        let bp = prev.to_blueprint().map_err(|e| e.to_string())?;
        self.engine
            .load_patch(&bp)
            .map_err(|e| format!("{:?}", e))?;
        self.preset = prev;
        Ok(())
    }

    fn sync_engine(&mut self) -> Result<TierValidationReport, String> {
        let report = validate_for_profile(&self.preset, &self.profile);
        let bp = self.preset.to_blueprint().map_err(|e| e.to_string())?;
        self.engine
            .load_patch(&bp)
            .map_err(|e| format!("{:?}", e))?;
        Ok(report)
    }

    pub fn execute(&mut self, cmd: GraphCommand) -> CommandResponse {
        match cmd {
            GraphCommand::ListCatalog => CommandResponse::Catalog {
                modules: Self::catalog(),
                master_params: Self::master_params_catalog(),
            },
            GraphCommand::GetGraph | GraphCommand::ExportPreset => CommandResponse::Graph {
                preset: self.preset.clone(),
            },
            GraphCommand::ClearGraph => {
                self.push_history();
                self.preset.modules.clear();
                self.preset.cables.clear();
                match self.sync_engine() {
                    Ok(v) => CommandResponse::Ok {
                        message: "graph cleared".into(),
                        validation: Some(v),
                    },
                    Err(e) => CommandResponse::Error { error: e },
                }
            }
            GraphCommand::AddModule { id, kind, ui_pos } => {
                let Some(mk) = ModuleKind::from_name(&kind) else {
                    return CommandResponse::Error {
                        error: format!("unknown module kind '{}'", kind),
                    };
                };
                if self.preset.modules.iter().any(|m| m.id == id) {
                    return CommandResponse::Error {
                        error: format!("module id {} already exists", id),
                    };
                }
                self.push_history();
                let params = mk
                    .params()
                    .iter()
                    .map(|p| PresetParam {
                        id: p.id.0,
                        value: p.default,
                    })
                    .collect();
                self.preset.modules.push(PresetModule {
                    id,
                    kind,
                    params,
                    ui_pos,
                });
                match self.sync_engine() {
                    Ok(v) => CommandResponse::Ok {
                        message: format!("added module {}", id),
                        validation: Some(v),
                    },
                    Err(e) => {
                        let _ = self.step_back();
                        CommandResponse::Error { error: e }
                    }
                }
            }
            GraphCommand::RemoveModule { id } => {
                self.push_history();
                self.preset.modules.retain(|m| m.id != id);
                self.preset
                    .cables
                    .retain(|c| c.from_node != id && c.to_node != id);
                match self.sync_engine() {
                    Ok(v) => CommandResponse::Ok {
                        message: format!("removed module {}", id),
                        validation: Some(v),
                    },
                    Err(e) => CommandResponse::Error { error: e },
                }
            }
            GraphCommand::ConnectCable {
                from_node,
                from_port,
                to_node,
                to_port,
                amount,
            } => {
                self.push_history();
                self.preset.cables.push(PresetCable {
                    from_node,
                    from_port,
                    to_node,
                    to_port,
                    amount,
                });
                match self.sync_engine() {
                    Ok(v) => CommandResponse::Ok {
                        message: format!(
                            "connected {}:{} -> {}:{} ({:.2})",
                            from_node, from_port, to_node, to_port, amount
                        ),
                        validation: Some(v),
                    },
                    Err(e) => {
                        let _ = self.step_back();
                        CommandResponse::Error { error: e }
                    }
                }
            }
            GraphCommand::DisconnectCable {
                from_node,
                from_port,
                to_node,
                to_port,
            } => {
                self.push_history();
                self.preset.cables.retain(|c| {
                    !(c.from_node == from_node
                        && c.from_port == from_port
                        && c.to_node == to_node
                        && c.to_port == to_port)
                });
                match self.sync_engine() {
                    Ok(v) => CommandResponse::Ok {
                        message: "disconnected cable".into(),
                        validation: Some(v),
                    },
                    Err(e) => CommandResponse::Error { error: e },
                }
            }
            GraphCommand::SetParam {
                node_id,
                param_id,
                value,
            } => {
                let Some(m) = self.preset.modules.iter_mut().find(|m| m.id == node_id) else {
                    return CommandResponse::Error {
                        error: format!("unknown module {}", node_id),
                    };
                };
                if let Some(p) = m.params.iter_mut().find(|p| p.id == param_id) {
                    p.value = value;
                } else {
                    m.params.push(PresetParam {
                        id: param_id,
                        value,
                    });
                }
                self.engine.set_param(NodeId(node_id), ParamId(param_id), value);
                CommandResponse::Ok {
                    message: format!("set {}:{} = {:.4}", node_id, param_id, value),
                    validation: None,
                }
            }
            GraphCommand::SetParamByName {
                node_id,
                param_name,
                value,
            } => {
                let Some(m) = self.preset.modules.iter().find(|m| m.id == node_id) else {
                    return CommandResponse::Error {
                        error: format!("unknown module {}", node_id),
                    };
                };
                let Some(mk) = ModuleKind::from_name(&m.kind) else {
                    return CommandResponse::Error {
                        error: format!("unknown module kind '{}'", m.kind),
                    };
                };
                let Some(pdesc) = mk
                    .params()
                    .iter()
                    .find(|p| p.name.eq_ignore_ascii_case(&param_name))
                else {
                    return CommandResponse::Error {
                        error: format!("unknown param '{}' on {}", param_name, m.kind),
                    };
                };
                self.execute(GraphCommand::SetParam {
                    node_id,
                    param_id: pdesc.id.0,
                    value,
                })
            }
            GraphCommand::SetMasterReverb {
                mix,
                decay,
                damping,
            } => {
                self.master_reverb = (mix.clamp(0.0, 1.0), decay.clamp(0.0, 0.96), damping.clamp(0.0, 0.95));
                self.engine
                    .set_master_reverb(self.master_reverb.0, self.master_reverb.1, self.master_reverb.2);
                CommandResponse::Ok {
                    message: format!(
                        "set master_reverb mix={:.2} decay={:.2} damping={:.2}",
                        self.master_reverb.0, self.master_reverb.1, self.master_reverb.2
                    ),
                    validation: None,
                }
            }
            GraphCommand::SetOversampling { factor } => {
                let updated = self.engine.profile().with_oversampling(factor);
                self.engine.set_profile(updated);
                CommandResponse::Ok {
                    message: format!(
                        "set oversampling={}x ({:.0} Hz)",
                        updated.oversampling,
                        updated.sample_rate * (updated.oversampling as f32)
                    ),
                    validation: None,
                }
            }
            GraphCommand::SetMetadata {
                name,
                category,
                author,
                tags,
            } => {
                if let Some(n) = name {
                    self.preset.metadata.name = n;
                }
                if let Some(c) = category {
                    self.preset.metadata.category = c;
                }
                if let Some(a) = author {
                    self.preset.metadata.author = a;
                }
                if let Some(t) = tags {
                    self.preset.metadata.tags = t;
                }
                CommandResponse::Ok {
                    message: format!("updated metadata '{}'", self.preset.metadata.name),
                    validation: None,
                }
            }
            GraphCommand::SetMacroMapping {
                macro_index,
                label,
                target_node,
                target_param,
                min,
                max,
            } => {
                self.preset.macros.retain(|m| m.macro_index != macro_index);
                self.preset.macros.push(MacroMapping {
                    macro_index,
                    label,
                    target_node,
                    target_param,
                    min,
                    max,
                });
                CommandResponse::Ok {
                    message: format!("mapped macro {} -> {}:{}", macro_index, target_node, target_param),
                    validation: None,
                }
            }
            GraphCommand::ClearMacros => {
                self.preset.macros.clear();
                CommandResponse::Ok {
                    message: "cleared macros".into(),
                    validation: None,
                }
            }
            GraphCommand::ListFactoryPresets => CommandResponse::Presets {
                presets: Self::preset_summaries(),
            },
            GraphCommand::LoadFactoryPresetByName { name } => {
                let Some(found) = factory_presets()
                    .into_iter()
                    .find(|p| p.metadata.name.eq_ignore_ascii_case(&name))
                else {
                    return CommandResponse::Error {
                        error: format!("factory preset '{}' not found", name),
                    };
                };
                self.execute(GraphCommand::LoadPreset { preset: found })
            }
            GraphCommand::Batch { commands } => {
                let results = commands.into_iter().map(|c| self.execute(c)).collect();
                CommandResponse::BatchResult { results }
            }
            GraphCommand::LoadPreset { preset } => {
                self.push_history();
                self.preset = preset;
                match self.sync_engine() {
                    Ok(v) => CommandResponse::Ok {
                        message: format!("loaded preset '{}'", self.preset.metadata.name),
                        validation: Some(v),
                    },
                    Err(e) => {
                        let _ = self.step_back();
                        CommandResponse::Error { error: e }
                    }
                }
            }
            GraphCommand::TriggerNote {
                note_id,
                midi_note,
                velocity,
                gate,
            } => {
                if gate {
                    self.engine.note_on(note_id, midi_note, velocity);
                } else {
                    self.engine.note_off(note_id);
                }
                CommandResponse::Ok {
                    message: format!("note {} gate={}", note_id, gate),
                    validation: None,
                }
            }
            GraphCommand::UpdateExpression {
                note_id,
                pitch_bend_semitones,
                slide_y,
                pressure_z,
            } => {
                self.engine
                    .update_expression(note_id, pitch_bend_semitones, slide_y, pressure_z);
                CommandResponse::Ok {
                    message: format!("updated expression for note {}", note_id),
                    validation: None,
                }
            }
            GraphCommand::RenderPreviewWav {
                midi_note,
                duration_secs,
            } => {
                let (_, stats) = self.render_preview_wav(midi_note, duration_secs);
                CommandResponse::Render { stats }
            }
        }
    }

    /// Render a 16-bit stereo PCM WAV preview directly from the real compiled `DesktopSynthEngine`.
    pub fn render_preview_wav(&mut self, midi_note: f32, duration_secs: f32) -> (Vec<u8>, RenderStats) {
        let sr = self.profile.sample_rate.max(8000.0) as u32;
        let total_frames = ((duration_secs.clamp(0.05, 5.0)) * (sr as f32)) as usize;
        let release_frame = (total_frames * 3) / 4;

        self.engine.note_on(9001, midi_note, 0.9);
        let mut l = [0.0f32; 128];
        let mut r = [0.0f32; 128];
        let mut pcm: Vec<i16> = Vec::with_capacity(total_frames * 2);
        let mut energy = 0.0f32;
        let mut peak = 0.0f32;
        let mut rendered = 0usize;

        while rendered < total_frames {
            if rendered >= release_frame {
                self.engine.note_off(9001);
            }
            let chunk = (total_frames - rendered).min(128);
            self.engine.render_stereo(&mut l[..chunk], &mut r[..chunk]);
            for i in 0..chunk {
                let sl = l[i].clamp(-1.0, 1.0);
                let sr_s = r[i].clamp(-1.0, 1.0);
                energy += sl * sl + sr_s * sr_s;
                peak = peak.max(sl.abs()).max(sr_s.abs());
                pcm.push((sl * 32767.0) as i16);
                pcm.push((sr_s * 32767.0) as i16);
            }
            rendered += chunk;
        }
        self.engine.note_off(9001);

        let wav = encode_wav_stereo_i16(sr, &pcm);
        let rms = (energy / ((total_frames * 2).max(1) as f32)).sqrt();
        let stats = RenderStats {
            sample_rate: sr,
            frames: total_frames,
            rms,
            peak,
            wav_bytes_len: wav.len(),
        };
        (wav, stats)
    }
}

fn encode_wav_stereo_i16(sample_rate: u32, interleaved: &[i16]) -> Vec<u8> {
    let data_bytes = (interleaved.len() * 2) as u32;
    let riff_size = 36 + data_bytes;
    let mut out = Vec::with_capacity((44 + data_bytes) as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    out.extend_from_slice(&2u16.to_le_bytes()); // stereo
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 4).to_le_bytes()); // byte rate
    out.extend_from_slice(&4u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in interleaved {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}
