//! Flagship 4-Row Studio Console UI for OpenSynth (Desktop Standalone + VST3/CLAP):
//! - Row 1: Studio Header with brand badge, preset switcher, 5+1 instant skin tabs, AI Router pill
//! - Row 2: Hero Visualizer Deck (Live Oscilloscope + Filter Response Curve + ADSR Envelope Curve)
//! - Row 3: Structured Modular Rack with sculpted 54px rotary knobs, labeled jacks & hanging Bezier cables
//! - Row 4: Authentic 25-Key (C3–C5) MicroFreak Capacitive Touch Keyboard with glowing X/Y/Z halos

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use nih_plug_egui::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use opensynth_api::ServerHandle;
use opensynth_core::{
    EngineProfile, ModuleKind, NodeId, ParamId, PerformanceTier, PortDirection, PortKind,
};
use opensynth_preset::factory::factory_presets;
use opensynth_preset::{validate_for_profile, Preset, PresetCable, PRESET_CATEGORIES};
use rtrb::{Consumer, Producer};

use crate::bridge::AudioCommand;
use crate::live_router::{parse_theme_name, start_live_ui_router, LiveRouterHandle, LiveStateSnapshot, LiveUiEvent};
use crate::sys_metrics::ResourceMonitor;
use crate::theme::{CardStyle, ThemeKind, ThemeTokens};
use crate::ui_assets::UiRasterAtlas;
use crate::widgets::{
    knob_automation_hud, normalize_param, paint_adsr_curve, paint_canvas_backdrop,
    paint_capacitive_keyboard, paint_effector_visualizer, paint_filter_curve,
    paint_hero_oscilloscope, paint_jack_raster, paint_microfreak_keyboard_raster,
    paint_modal_resonator_stage, paint_omnifx_hero_stage, paint_pitch_mod_panel_raster,
    paint_stereo_meter_raster, paint_styled_cable, paint_tube8x_stage, rotary_knob_ex,
    rotary_knob_raster, HudDragTarget, KnobSweepVisual,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JackRef {
    pub node_id: u16,
    pub port_id: u8,
    pub direction: PortDirection,
    pub kind: PortKind,
}

pub fn can_connect_jacks(from: JackRef, to: JackRef) -> bool {
    if from.node_id == to.node_id {
        return false;
    }
    if from.direction == PortDirection::Output && to.direction == PortDirection::Input {
        from.kind.can_connect_to(to.kind)
    } else {
        false
    }
}

pub fn hit_test_jack(cursor: [f32; 2], jack_center: [f32; 2], radius: f32) -> bool {
    let dx = cursor[0] - jack_center[0];
    let dy = cursor[1] - jack_center[1];
    dx * dx + dy * dy <= radius * radius
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CableVisibility {
    On,
    Dim,
    Off,
}

impl CableVisibility {
    fn next(self) -> Self {
        match self {
            Self::On => Self::Dim,
            Self::Dim => Self::Off,
            Self::Off => Self::On,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::On => "Cables: On",
            Self::Dim => "Cables: Dim",
            Self::Off => "Cables: Off",
        }
    }
}

#[derive(Debug, Clone)]
pub struct KnobAutoSweep {
    pub enabled: bool,
    pub rate_hz: f32,   // 0.02 Hz (50s glacial retrowave) .. 3.0 Hz (fast wobble)
    pub range_min: f32, // Sweep start value (in real parameter units)
    pub range_max: f32, // Sweep end value (in real parameter units)
    pub phase: f32,
}

impl KnobAutoSweep {
    fn default_for_param(param_name: &str, pmin: f32, pmax: f32, current: f32) -> Self {
        match param_name {
            // Detune: subtle lush analog drift around current value by default
            "detune" => Self {
                enabled: false,
                rate_hz: 0.08,
                range_min: (current - 0.35).clamp(pmin, pmax),
                range_max: (current + 0.35).clamp(pmin, pmax),
                phase: 0.0,
            },
            // Waveform: Saw (0.0) <-> Square (1.0) by default
            "waveform" => Self {
                enabled: false,
                rate_hz: 0.14,
                range_min: pmin,
                range_max: 1.0_f32.clamp(pmin, pmax),
                phase: 0.0,
            },
            // Cutoff: musical filter sweep between 180 Hz and 4200 Hz by default
            "cutoff_hz" => Self {
                enabled: false,
                rate_hz: 0.12,
                range_min: 180.0_f32.clamp(pmin, pmax),
                range_max: 4200.0_f32.clamp(pmin, pmax),
                phase: 0.0,
            },
            // Everything else (pulse_width, resonance, drive, fatness, stereo_width, etc.): clean musical sweep
            _ => Self {
                enabled: false,
                rate_hz: 0.16,
                range_min: pmin,
                range_max: pmax,
                phase: 0.0,
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ActiveKnobHud {
    pub node_id: u16,
    pub param_id: u8,
    pub anchor_center: Pos2,
    pub drag_target: Option<HudDragTarget>,
}

pub struct RackUiState {
    pub theme: ThemeKind,
    pub preview_tier: PerformanceTier,
    pub preset: Preset,
    pub preset_bank: Vec<Preset>,
    pub factory_index: usize,
    pub browser_open: bool,
    pub browser_category: Option<String>,
    pub browser_search: String,
    pub favorites: HashSet<String>,
    pub favorites_only: bool,
    pub macro_values: [f32; 4],
    pub cable_matrix_open: bool,
    pub dragging_from: Option<(JackRef, Pos2)>,
    pub touch_active: bool,
    pub touch_x: f32,
    pub touch_y: f32,
    pub touch_z: f32,
    pub touch_start_midi: f32,
    pub cable_vis: CableVisibility,
    pub base_octave: i32,
    pub held_keys: HashSet<u8>,
    pub auto_sweeps: HashMap<(u16, u8), KnobAutoSweep>,
    pub open_hud: Option<ActiveKnobHud>,
    pub status_message: String,
    pub producer: Arc<Mutex<Producer<AudioCommand>>>,
    scope_consumer: Option<Arc<Mutex<Consumer<f32>>>>,
    pub scope_ring: Vec<f32>,
    ai_router: Option<ServerHandle>,
    live_router: Option<LiveRouterHandle>,
    live_queue: Arc<Mutex<Vec<LiveUiEvent>>>,
    live_state: Arc<Mutex<LiveStateSnapshot>>,
    master_reverb: [f32; 3],
    anim_phase: f32,
    raster_atlas: Option<UiRasterAtlas>,
    pub selected_module_id: Option<u16>,
    pub pitch_strip: f32,
    pub mod_strip: f32,
    pub rack_view_expanded: bool,
    pub oversampling: u8,
    res_monitor: ResourceMonitor,
}

impl RackUiState {
    pub fn new(preset: Preset, producer: Arc<Mutex<Producer<AudioCommand>>>) -> Self {
        let preset_bank = factory_presets();
        let macro_values = Self::compute_macro_values(&preset);
        let theme = ThemeKind::OmniFxObsidian;
        let master_reverb = [0.24, 0.84, 0.34];
        let selected_module_id = preset
            .modules
            .iter()
            .find(|m| matches!(m.kind.as_str(), "MoogLadderFilter" | "SvfFilter" | "HarmonicExciter"))
            .or_else(|| preset.modules.first())
            .map(|m| m.id);
        let live_state = Arc::new(Mutex::new(LiveStateSnapshot {
            theme: theme.label().to_string(),
            oversampling: 8,
            master_reverb,
            preset: preset.clone(),
        }));
        Self {
            theme,
            preview_tier: PerformanceTier::DesktopUnleashed,
            preset,
            preset_bank,
            factory_index: 0,
            browser_open: false,
            browser_category: None,
            browser_search: String::new(),
            favorites: HashSet::new(),
            favorites_only: false,
            macro_values,
            cable_matrix_open: false,
            dragging_from: None,
            touch_active: false,
            touch_x: 0.5,
            touch_y: 0.5,
            touch_z: 0.5,
            touch_start_midi: 60.0,
            cable_vis: CableVisibility::On,
            base_octave: 3,
            held_keys: HashSet::new(),
            auto_sweeps: HashMap::new(),
            open_hud: None,
            status_message: "Play with A-K keys or MicroFreak PCB · Right-click ANY knob for Auto-Sweep HUD".into(),
            producer,
            scope_consumer: None,
            scope_ring: vec![0.0; 256],
            ai_router: None,
            live_router: None,
            live_queue: Arc::new(Mutex::new(Vec::new())),
            live_state,
            master_reverb,
            anim_phase: 0.0,
            raster_atlas: None,
            selected_module_id,
            pitch_strip: 0.0,
            mod_strip: 0.25,
            rack_view_expanded: false,
            oversampling: 8,
            res_monitor: ResourceMonitor::new(),
        }
    }

    /// Update a parameter on a module in the active preset and push lock-free to the audio thread.
    pub fn set_module_param(&mut self, node_id: u16, param_id: u8, value: f32) {
        if let Some(m) = self.preset.modules.iter_mut().find(|m| m.id == node_id) {
            if let Some(p) = m.params.iter_mut().find(|p| p.id == param_id) {
                p.value = value;
            } else {
                m.params.push(opensynth_preset::PresetParam {
                    id: param_id,
                    value,
                });
            }
        }
        self.push_cmd(AudioCommand::SetParam {
            node: NodeId(node_id),
            param: ParamId(param_id),
            value,
        });
    }

    /// Update the capacitive PITCH strip (-1.0..=1.0 -> ±2 semitones bend) and push lock-free to audio.
    pub fn set_pitch_strip(&mut self, val: f32) {
        self.pitch_strip = val.clamp(-1.0, 1.0);
        let bend = self.pitch_strip * 2.0;
        self.push_cmd(AudioCommand::UpdateExpression {
            note_id: 777,
            pitch_bend_semitones: bend,
            slide_y: self.mod_strip,
            pressure_z: self.touch_z,
        });
        for &k in &self.held_keys {
            self.push_cmd(AudioCommand::UpdateExpression {
                note_id: k as u32,
                pitch_bend_semitones: bend,
                slide_y: self.mod_strip,
                pressure_z: 0.85,
            });
        }
    }

    /// Update the capacitive MOD strip (0.0..=1.0 -> slide_y / CC1 modulation) and push lock-free to audio.
    pub fn set_mod_strip(&mut self, val: f32) {
        self.mod_strip = val.clamp(0.0, 1.0);
        let bend = self.pitch_strip * 2.0;
        self.push_cmd(AudioCommand::UpdateExpression {
            note_id: 777,
            pitch_bend_semitones: bend,
            slide_y: self.mod_strip,
            pressure_z: self.touch_z,
        });
        for &k in &self.held_keys {
            self.push_cmd(AudioCommand::UpdateExpression {
                note_id: k as u32,
                pitch_bend_semitones: bend,
                slide_y: self.mod_strip,
                pressure_z: 0.85,
            });
        }
    }

    fn active_harmonics_and_sat_params(&self) -> (f32, f32, f32, f32, f32) {
        let mut drive = 0.38_f32;
        let mut even = 0.34_f32;
        let mut odd = 0.22_f32;
        let mut air = 0.28_f32;
        let mut sub = 0.48_f32;
        for m in &self.preset.modules {
            match m.kind.as_str() {
                "HarmonicExciter" => {
                    for p in &m.params {
                        match p.id {
                            0 => even = p.value,
                            1 => odd = p.value,
                            2 => air = p.value,
                            3 => sub = p.value,
                            _ => {}
                        }
                    }
                }
                "TapeSatComp" | "OverdriveWavefolder" => {
                    if let Some(p) = m.params.iter().find(|p| p.id == 0) {
                        drive = p.value.clamp(0.0, 1.0);
                    }
                }
                "MoogLadderFilter" => {
                    if let Some(p) = m.params.iter().find(|p| p.id == 2) {
                        drive = ((p.value - 1.0) / 1.5).clamp(0.15, 1.0);
                    }
                }
                _ => {}
            }
        }
        (drive, even, odd, air, sub)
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

    pub fn filtered_preset_indices(&self) -> Vec<usize> {
        let q = self.browser_search.trim().to_lowercase();
        self.preset_bank
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                if let Some(cat) = &self.browser_category {
                    if &p.metadata.category != cat {
                        return false;
                    }
                }
                if self.favorites_only && !self.favorites.contains(&p.metadata.name) {
                    return false;
                }
                if !q.is_empty() {
                    let in_name = p.metadata.name.to_lowercase().contains(&q);
                    let in_cat = p.metadata.category.to_lowercase().contains(&q);
                    let in_tags = p.metadata.tags.iter().any(|t| t.to_lowercase().contains(&q));
                    if !(in_name || in_cat || in_tags) {
                        return false;
                    }
                }
                true
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn load_preset_index(&mut self, index: usize) -> bool {
        if let Some(p) = self.preset_bank.get(index).cloned() {
            self.factory_index = index;
            self.macro_values = Self::compute_macro_values(&p);
            self.status_message = format!("Preset: {} [{}]", p.metadata.name, p.metadata.category);
            self.preset = p;
            self.reload_preset_to_audio();
            true
        } else {
            false
        }
    }

    pub fn load_preset_by_name(&mut self, name: &str) -> bool {
        let needle = name.trim().to_lowercase();
        if let Some(idx) = self
            .preset_bank
            .iter()
            .position(|p| p.metadata.name.to_lowercase() == needle)
            .or_else(|| {
                self.preset_bank
                    .iter()
                    .position(|p| p.metadata.name.to_lowercase().contains(&needle))
            })
        {
            self.load_preset_index(idx)
        } else {
            false
        }
    }

    pub fn set_macro(&mut self, macro_idx: usize, normalized: f32) -> Option<(u16, u8, f32)> {
        if macro_idx >= 4 {
            return None;
        }
        let norm = normalized.clamp(0.0, 1.0);
        self.macro_values[macro_idx] = norm;
        let mapping = self
            .preset
            .macros
            .iter()
            .find(|m| m.macro_index as usize == macro_idx)?
            .clone();
        let val = mapping.min + norm * (mapping.max - mapping.min);
        if let Some(m) = self
            .preset
            .modules
            .iter_mut()
            .find(|m| m.id == mapping.target_node)
        {
            if let Some(p) = m.params.iter_mut().find(|p| p.id == mapping.target_param) {
                p.value = val;
            } else {
                m.params.push(opensynth_preset::PresetParam {
                    id: mapping.target_param,
                    value: val,
                });
            }
        }
        self.push_cmd(AudioCommand::SetParam {
            node: NodeId(mapping.target_node),
            param: ParamId(mapping.target_param),
            value: val,
        });
        Some((mapping.target_node, mapping.target_param, val))
    }

    pub fn set_cable_amount(&mut self, cable_idx: usize, amount: f32) -> bool {
        if let Some(c) = self.preset.cables.get_mut(cable_idx) {
            c.amount = amount.clamp(-2.0, 2.0);
            self.reload_preset_to_audio();
            true
        } else {
            false
        }
    }

    pub fn remove_cable(&mut self, cable_idx: usize) -> bool {
        if cable_idx < self.preset.cables.len() {
            self.preset.cables.remove(cable_idx);
            self.reload_preset_to_audio();
            true
        } else {
            false
        }
    }

    /// 1-click modular pipeline insertion: splices Filters/FX in series right before `OutputSink`,
    /// or patches Modulators (`Lfo`, `SampleAndHold`, `AdsrEnv`) straight into the first filter's `cutoff_cv`.
    pub fn insert_module_in_chain(&mut self, kind: ModuleKind) -> u16 {
        let next_id = self.preset.modules.iter().map(|m| m.id).max().unwrap_or(0) + 1;
        let params = kind
            .params()
            .iter()
            .map(|p| opensynth_preset::PresetParam {
                id: p.id.0,
                value: p.default,
            })
            .collect();
        self.preset.modules.push(opensynth_preset::PresetModule {
            id: next_id,
            kind: kind.name().to_string(),
            params,
            ui_pos: [0.0, 0.0],
        });

        let stereo_fx_ports = match kind {
            ModuleKind::AnalogPhaser
            | ModuleKind::StereoDelay
            | ModuleKind::StereoReverb
            | ModuleKind::GranularCloud
            | ModuleKind::ShimmerPitchDelay
            | ModuleKind::TapeSatComp
            | ModuleKind::LoFiCrusher
            | ModuleKind::FreqShifter
            | ModuleKind::StereoEqTilt
            | ModuleKind::TremoloAutoPan => Some((0u8, 1u8, 4u8, 5u8)),
            ModuleKind::BbdChorus | ModuleKind::HarmonicExciter => Some((0u8, 1u8, 5u8, 6u8)),
            ModuleKind::TubeSaturator8x => Some((0u8, 5u8, 4u8, 6u8)),
            ModuleKind::ModalResonator => Some((0u8, 0u8, 4u8, 5u8)),
            _ => None,
        };
        let mono_proc_ports = match kind {
            ModuleKind::MoogLadderFilter | ModuleKind::SvfFilter | ModuleKind::RingMod => Some((0u8, 4u8)),
            ModuleKind::CombFilter | ModuleKind::OverdriveWavefolder | ModuleKind::FormantFilter => Some((0u8, 3u8)),
            _ => None,
        };
        let mod_out_port = match kind {
            ModuleKind::Lfo => Some(2u8),
            ModuleKind::SampleAndHold => Some(3u8),
            ModuleKind::AdsrEnv => Some(5u8),
            _ => None,
        };

        if let Some((in_l, in_r, out_l, out_r)) = stereo_fx_ports {
            if let Some(out_node) = self.preset.modules.iter().find(|m| m.kind == "OutputSink").map(|m| m.id) {
                let mut prev_l: Option<(u16, u8)> = None;
                let mut prev_r: Option<(u16, u8)> = None;
                for c in &mut self.preset.cables {
                    if c.to_node == out_node && c.to_port == 0 && prev_l.is_none() {
                        prev_l = Some((c.from_node, c.from_port));
                        c.to_node = next_id;
                        c.to_port = in_l;
                    } else if c.to_node == out_node && c.to_port == 1 && prev_r.is_none() {
                        prev_r = Some((c.from_node, c.from_port));
                        c.to_node = next_id;
                        c.to_port = in_r;
                    }
                }
                if prev_l.is_some() {
                    self.preset.cables.push(PresetCable {
                        from_node: next_id,
                        from_port: out_l,
                        to_node: out_node,
                        to_port: 0,
                        amount: 1.0,
                    });
                    self.preset.cables.push(PresetCable {
                        from_node: next_id,
                        from_port: out_r,
                        to_node: out_node,
                        to_port: 1,
                        amount: 1.0,
                    });
                }
            }
        } else if let Some((in_p, out_p)) = mono_proc_ports {
            if let Some(out_node) = self.preset.modules.iter().find(|m| m.kind == "OutputSink").map(|m| m.id) {
                let mut spliced = false;
                for c in &mut self.preset.cables {
                    if c.to_node == out_node && c.to_port == 0 && !spliced {
                        c.to_node = next_id;
                        c.to_port = in_p;
                        spliced = true;
                    }
                }
                if spliced {
                    self.preset.cables.push(PresetCable {
                        from_node: next_id,
                        from_port: out_p,
                        to_node: out_node,
                        to_port: 0,
                        amount: 1.0,
                    });
                }
            }
        } else if let Some(out_p) = mod_out_port {
            if let Some(target_id) = self
                .preset
                .modules
                .iter()
                .find(|m| {
                    matches!(
                        m.kind.as_str(),
                        "MoogLadderFilter" | "SvfFilter" | "CombFilter" | "WavetableOsc"
                    )
                })
                .map(|m| m.id)
            {
                self.preset.cables.push(PresetCable {
                    from_node: next_id,
                    from_port: out_p,
                    to_node: target_id,
                    to_port: 1,
                    amount: 0.35,
                });
            }
        }

        self.reload_preset_to_audio();
        self.status_message = format!("Inserted {} #{} into pipeline", kind.name(), next_id);
        next_id
    }

    pub fn set_theme(&mut self, theme: ThemeKind) {
        self.theme = theme;
    }

    pub fn attach_scope(&mut self, consumer: Arc<Mutex<Consumer<f32>>>) {
        self.scope_consumer = Some(consumer);
    }

    pub fn drain_scope(&mut self) -> usize {
        let Some(cons_arc) = &self.scope_consumer else {
            return 0;
        };
        let mut count = 0usize;
        if let Ok(mut cons) = cons_arc.lock() {
            while let Ok(s) = cons.pop() {
                if !self.scope_ring.is_empty() {
                    self.scope_ring.remove(0);
                    self.scope_ring.push(s);
                }
                count += 1;
            }
        }
        count
    }

    pub fn toggle_ai_router(&mut self, bind_addr: &str) -> Result<Option<std::net::SocketAddr>, String> {
        if let Some(mut handle) = self.live_router.take() {
            handle.stop();
            self.status_message = "AI Router stopped".into();
            return Ok(None);
        }
        if let Some(mut handle) = self.ai_router.take() {
            handle.stop();
            self.status_message = "AI Router stopped".into();
            return Ok(None);
        }
        match self.start_live_router(bind_addr) {
            Ok(addr) => Ok(Some(addr)),
            Err(_) => {
                // Fallback to ephemeral localhost port if preferred port is occupied by another instance
                let addr = self.start_live_router("127.0.0.1:0")?;
                Ok(Some(addr))
            }
        }
    }

    pub fn ai_router_addr(&self) -> Option<std::net::SocketAddr> {
        self.ai_router
            .as_ref()
            .map(|h| h.addr)
            .or_else(|| self.live_router.as_ref().map(|h| h.addr))
    }

    pub fn start_live_router(&mut self, bind_addr: &str) -> Result<std::net::SocketAddr, String> {
        if let Some(h) = &self.live_router {
            return Ok(h.addr);
        }
        self.sync_live_state();
        let handle = start_live_ui_router(
            bind_addr,
            Arc::clone(&self.live_queue),
            Arc::clone(&self.live_state),
        )
        .map_err(|e| e.to_string())?;
        let addr = handle.addr;
        self.live_router = Some(handle);
        self.status_message = format!("Live AI Router active on http://{}", addr);
        Ok(addr)
    }

    fn sync_live_state(&self) {
        if let Ok(mut s) = self.live_state.lock() {
            s.theme = self.theme.label().to_string();
            s.oversampling = self.oversampling;
            s.master_reverb = self.master_reverb;
            s.preset = self.preset.clone();
        }
    }

    pub fn push_cmd(&self, cmd: AudioCommand) {
        if let Ok(mut prod) = self.producer.lock() {
            let _ = prod.push(cmd);
        }
    }

    fn reload_preset_to_audio(&mut self) {
        if let Ok(bp) = self.preset.to_blueprint() {
            self.push_cmd(AudioCommand::LoadBlueprint(Box::new(bp)));
        }
    }

    pub fn drain_live_events(&mut self) {
        let events: Vec<LiveUiEvent> = {
            let Ok(mut q) = self.live_queue.lock() else {
                return;
            };
            q.drain(..).collect()
        };
        if events.is_empty() {
            return;
        }
        let mut needs_reload = false;
        for ev in events {
            self.apply_live_event(ev, &mut needs_reload);
        }
        if needs_reload {
            self.macro_values = Self::compute_macro_values(&self.preset);
            self.reload_preset_to_audio();
        }
        self.sync_live_state();
    }

    fn apply_live_event(&mut self, ev: LiveUiEvent, needs_reload: &mut bool) {
        match ev {
            LiveUiEvent::Batch { events } => {
                for sub in events {
                    self.apply_live_event(sub, needs_reload);
                }
            }
            LiveUiEvent::SetTheme { theme } => {
                if let Some(tk) = parse_theme_name(&theme) {
                    self.theme = tk;
                    self.status_message = format!("Skin: {}", tk.label());
                }
            }
            LiveUiEvent::LoadFactoryPreset { index } => {
                self.load_preset_index(index);
            }
            LiveUiEvent::LoadPresetByName { name } => {
                self.load_preset_by_name(&name);
            }
            LiveUiEvent::LoadPreset { preset } => {
                self.preset = preset;
                *needs_reload = true;
            }
            LiveUiEvent::ClearGraph => {
                self.preset.modules.clear();
                self.preset.cables.clear();
                self.preset.macros.clear();
                self.auto_sweeps.clear();
                *needs_reload = true;
            }
            LiveUiEvent::AddModule { id, kind, ui_pos } => {
                if let Some(mk) = ModuleKind::from_name(&kind) {
                    if !self.preset.modules.iter().any(|m| m.id == id) {
                        let params = mk
                            .params()
                            .iter()
                            .map(|p| opensynth_preset::PresetParam {
                                id: p.id.0,
                                value: p.default,
                            })
                            .collect();
                        self.preset.modules.push(opensynth_preset::PresetModule {
                            id,
                            kind,
                            params,
                            ui_pos,
                        });
                        *needs_reload = true;
                    }
                }
            }
            LiveUiEvent::InsertModuleInChain { kind } => {
                if let Some(mk) = ModuleKind::from_name(&kind) {
                    self.insert_module_in_chain(mk);
                }
            }
            LiveUiEvent::RemoveModule { id } => {
                self.preset.modules.retain(|m| m.id != id);
                self.preset
                    .cables
                    .retain(|c| c.from_node != id && c.to_node != id);
                *needs_reload = true;
            }
            LiveUiEvent::SetMacro { index, value } => {
                self.set_macro(index, value);
            }
            LiveUiEvent::SetMacroMapping {
                macro_index,
                label,
                target_node,
                target_param,
                min,
                max,
            } => {
                self.preset.macros.retain(|m| m.macro_index != macro_index);
                self.preset.macros.push(opensynth_preset::MacroMapping {
                    macro_index,
                    label,
                    target_node,
                    target_param,
                    min,
                    max,
                });
                self.macro_values = Self::compute_macro_values(&self.preset);
            }
            LiveUiEvent::SetMetadata {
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
            }
            LiveUiEvent::SetMasterReverb {
                mix,
                decay,
                damping,
            } => {
                self.master_reverb = [
                    mix.clamp(0.0, 1.0),
                    decay.clamp(0.0, 0.96),
                    damping.clamp(0.0, 0.95),
                ];
                self.push_cmd(AudioCommand::SetMasterReverb {
                    mix: self.master_reverb[0],
                    decay: self.master_reverb[1],
                    damping: self.master_reverb[2],
                });
            }
            LiveUiEvent::SetOversampling { factor } => {
                let sanitized = opensynth_core::dsp::sanitize_oversampling(factor);
                self.oversampling = sanitized;
                self.push_cmd(AudioCommand::SetProfile(
                    EngineProfile::for_tier(self.preview_tier, 48_000.0).with_oversampling(sanitized),
                ));
            }
            LiveUiEvent::SetKnobAutoSweep {
                node_id,
                param_id,
                min,
                max,
                speed_hz,
                enabled,
            } => {
                let key = (node_id, param_id);
                if enabled {
                    let sw = self.auto_sweeps.entry(key).or_insert(KnobAutoSweep {
                        enabled: true,
                        rate_hz: speed_hz.clamp(0.05, 8.0),
                        range_min: min.clamp(0.0, 1.0),
                        range_max: max.clamp(0.0, 1.0),
                        phase: 0.0,
                    });
                    sw.enabled = true;
                    sw.range_min = min.clamp(0.0, 1.0);
                    sw.range_max = max.clamp(0.0, 1.0);
                    sw.rate_hz = speed_hz.clamp(0.05, 8.0);
                } else if let Some(sw) = self.auto_sweeps.get_mut(&key) {
                    sw.enabled = false;
                }
            }
            LiveUiEvent::SetParam {
                node_id,
                param_id,
                value,
            } => {
                if let Some(m) = self.preset.modules.iter_mut().find(|m| m.id == node_id) {
                    if let Some(p) = m.params.iter_mut().find(|p| p.id == param_id) {
                        p.value = value;
                    } else {
                        m.params.push(opensynth_preset::PresetParam {
                            id: param_id,
                            value,
                        });
                    }
                }
                self.push_cmd(AudioCommand::SetParam {
                    node: NodeId(node_id),
                    param: ParamId(param_id),
                    value,
                });
            }
            LiveUiEvent::SetParamByName {
                node_id,
                param_name,
                value,
            } => {
                let param_id = self
                    .preset
                    .modules
                    .iter()
                    .find(|m| m.id == node_id)
                    .and_then(|m| ModuleKind::from_name(&m.kind))
                    .and_then(|mk| {
                        mk.params()
                            .iter()
                            .find(|p| p.name.eq_ignore_ascii_case(&param_name))
                            .map(|p| p.id.0)
                    });
                if let Some(pid) = param_id {
                    self.apply_live_event(
                        LiveUiEvent::SetParam {
                            node_id,
                            param_id: pid,
                            value,
                        },
                        needs_reload,
                    );
                }
            }
            LiveUiEvent::NoteOn {
                note_id,
                midi_note,
                velocity,
            } => {
                if *needs_reload {
                    self.macro_values = Self::compute_macro_values(&self.preset);
                    self.reload_preset_to_audio();
                    *needs_reload = false;
                }
                self.push_cmd(AudioCommand::NoteOn {
                    note_id,
                    midi_note,
                    velocity,
                });
            }
            LiveUiEvent::NoteOff { note_id } => {
                if *needs_reload {
                    self.macro_values = Self::compute_macro_values(&self.preset);
                    self.reload_preset_to_audio();
                    *needs_reload = false;
                }
                self.push_cmd(AudioCommand::NoteOff { note_id });
            }
            LiveUiEvent::TouchDown { x, y, z } => {
                self.touch_active = true;
                self.touch_x = x.clamp(0.0, 1.0);
                self.touch_y = y.clamp(0.0, 1.0);
                self.touch_z = z.clamp(0.0, 1.0);
                let midi = 48.0 + self.touch_x * 24.0;
                self.push_cmd(AudioCommand::NoteOn {
                    note_id: 777,
                    midi_note: midi,
                    velocity: self.touch_z,
                });
                self.push_cmd(AudioCommand::UpdateExpression {
                    note_id: 777,
                    pitch_bend_semitones: 0.0,
                    slide_y: self.touch_y,
                    pressure_z: self.touch_z,
                });
            }
            LiveUiEvent::TouchMove { x, y, z } => {
                self.touch_active = true;
                self.touch_x = x.clamp(0.0, 1.0);
                self.touch_y = y.clamp(0.0, 1.0);
                self.touch_z = z.clamp(0.0, 1.0);
                let bend = (self.touch_x - 0.5) * 12.0;
                self.push_cmd(AudioCommand::UpdateExpression {
                    note_id: 777,
                    pitch_bend_semitones: bend,
                    slide_y: self.touch_y,
                    pressure_z: self.touch_z,
                });
            }
            LiveUiEvent::TouchUp => {
                self.touch_active = false;
                self.push_cmd(AudioCommand::NoteOff { note_id: 777 });
            }
            LiveUiEvent::AddCable {
                from_node,
                from_port,
                to_node,
                to_port,
                amount,
            } => {
                self.preset.cables.push(PresetCable {
                    from_node,
                    from_port,
                    to_node,
                    to_port,
                    amount,
                });
                *needs_reload = true;
            }
            LiveUiEvent::DisconnectCable {
                from_node,
                from_port,
                to_node,
                to_port,
            } => {
                self.preset.cables.retain(|c| {
                    !(c.from_node == from_node
                        && c.from_port == from_port
                        && c.to_node == to_node
                        && c.to_port == to_port)
                });
                *needs_reload = true;
            }
            LiveUiEvent::OpenKnobHud { node_id, param_id } => {
                self.open_hud = Some(ActiveKnobHud {
                    node_id,
                    param_id,
                    anchor_center: Pos2::new(420.0, 340.0),
                    drag_target: None,
                });
            }
        }
    }

    fn active_filter_params(&self) -> (f32, f32) {
        for m in &self.preset.modules {
            if m.kind == "MoogLadderFilter" || m.kind == "SvfFilter" {
                let cut = m.params.iter().find(|p| p.id == 0).map(|p| p.value).unwrap_or(1400.0);
                let res = m.params.iter().find(|p| p.id == 1).map(|p| p.value).unwrap_or(0.35);
                return (cut, res);
            }
        }
        (1800.0, 0.3)
    }

    fn active_adsr_params(&self) -> (f32, f32, f32, f32) {
        for m in &self.preset.modules {
            if m.kind == "AdsrEnv" {
                let a = m.params.iter().find(|p| p.id == 0).map(|p| p.value).unwrap_or(0.02);
                let d = m.params.iter().find(|p| p.id == 1).map(|p| p.value).unwrap_or(0.25);
                let s = m.params.iter().find(|p| p.id == 2).map(|p| p.value).unwrap_or(0.7);
                let r = m.params.iter().find(|p| p.id == 3).map(|p| p.value).unwrap_or(0.35);
                return (a, d, s, r);
            }
        }
        (0.02, 0.25, 0.7, 0.35)
    }

    fn handle_computer_keyboard(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        // Z / X shift octave down / up
        ctx.input(|i| {
            if i.key_pressed(egui::Key::Z) {
                self.base_octave = (self.base_octave - 1).clamp(1, 6);
            }
            if i.key_pressed(egui::Key::X) {
                self.base_octave = (self.base_octave + 1).clamp(1, 6);
            }
        });

        let key_map: &[(egui::Key, i32)] = &[
            (egui::Key::A, 0),  // C
            (egui::Key::W, 1),  // C#
            (egui::Key::S, 2),  // D
            (egui::Key::E, 3),  // D#
            (egui::Key::D, 4),  // E
            (egui::Key::F, 5),  // F
            (egui::Key::T, 6),  // F#
            (egui::Key::G, 7),  // G
            (egui::Key::Y, 8),  // G#
            (egui::Key::H, 9),  // A
            (egui::Key::U, 10), // A#
            (egui::Key::J, 11), // B
            (egui::Key::K, 12), // C+1
            (egui::Key::O, 13), // C#+1
            (egui::Key::L, 14), // D+1
            (egui::Key::P, 15), // D#+1
        ];

        let base_midi = (self.base_octave + 1) * 12;
        let mut currently_down = HashSet::new();
        ctx.input(|i| {
            for &(key, offset) in key_map {
                if i.key_down(key) {
                    let midi = (base_midi + offset).clamp(12, 108) as u8;
                    currently_down.insert(midi);
                }
            }
        });

        // Newly pressed notes
        for &midi in &currently_down {
            if !self.held_keys.contains(&midi) {
                self.push_cmd(AudioCommand::NoteOn {
                    note_id: 1000 + midi as u32,
                    midi_note: midi as f32,
                    velocity: 0.82,
                });
                self.touch_x = ((midi as f32 - 48.0) / 24.0).clamp(0.0, 1.0);
                self.touch_y = 0.55;
                self.touch_z = 0.82;
            }
        }
        // Released notes
        let released: Vec<u8> = self
            .held_keys
            .iter()
            .copied()
            .filter(|m| !currently_down.contains(m))
            .collect();
        for midi in released {
            self.push_cmd(AudioCommand::NoteOff {
                note_id: 1000 + midi as u32,
            });
        }
        self.held_keys = currently_down;
    }

    fn add_module(&mut self, kind: ModuleKind) {
        let next_id = self.preset.modules.iter().map(|m| m.id).max().unwrap_or(0) + 1;
        let params = kind
            .params()
            .iter()
            .map(|p| opensynth_preset::PresetParam {
                id: p.id.0,
                value: p.default,
            })
            .collect();
        self.preset.modules.push(opensynth_preset::PresetModule {
            id: next_id,
            kind: kind.name().to_string(),
            params,
            ui_pos: [0.0, 0.0],
        });
        self.reload_preset_to_audio();
        self.status_message = format!("Added {} #{}", kind.name(), next_id);
    }

    /// Advance all active per-knob Auto-Sweep modulators by `dt_secs` and dispatch
    /// smoothed `AudioCommand::SetParam` messages to the lock-free audio bridge.
    /// Returns the number of active sweeps updated.
    pub fn step_auto_sweeps(&mut self, dt_secs: f32) -> usize {
        let open_key = self.open_hud.map(|h| (h.node_id, h.param_id));
        let mut active_count = 0usize;
        let mut auto_updates: Vec<(u16, u8, f32)> = Vec::new();
        for (&(node_id, param_id), sweep) in self.auto_sweeps.iter_mut() {
            let is_open_preview = open_key == Some((node_id, param_id));
            if !sweep.enabled && !is_open_preview {
                continue;
            }
            sweep.phase = (sweep.phase + dt_secs * sweep.rate_hz * std::f32::consts::TAU)
                % std::f32::consts::TAU;
            if !sweep.enabled {
                continue;
            }
            active_count += 1;
            if let Some(m) = self.preset.modules.iter_mut().find(|m| m.id == node_id) {
                if let Some(kind) = ModuleKind::from_name(&m.kind) {
                    if let Some(pdesc) = kind.params().iter().find(|p| p.id.0 == param_id) {
                        let lo = sweep.range_min.min(sweep.range_max).clamp(pdesc.min, pdesc.max);
                        let hi = sweep.range_max.max(sweep.range_min).clamp(pdesc.min, pdesc.max);
                        let t = 0.5 - 0.5 * sweep.phase.cos();
                        let val = (lo + t * (hi - lo)).clamp(pdesc.min, pdesc.max);
                        if let Some(p) = m.params.iter_mut().find(|p| p.id == param_id) {
                            p.value = val;
                        } else {
                            m.params.push(opensynth_preset::PresetParam {
                                id: param_id,
                                value: val,
                            });
                        }
                        auto_updates.push((node_id, param_id, val));
                    }
                }
            }
        }
        for (nid, pid, val) in auto_updates {
            self.push_cmd(AudioCommand::SetParam {
                node: NodeId(nid),
                param: ParamId(pid),
                value: val,
            });
        }
        active_count
    }

    pub fn draw(&mut self, ctx: &egui::Context) {
        self.drain_live_events();
        self.drain_scope();
        self.handle_computer_keyboard(ctx);
        let dt_secs = ctx.input(|i| i.stable_dt).clamp(0.001, 0.1);
        self.anim_phase = (self.anim_phase + dt_secs * 0.22 * std::f32::consts::TAU) % std::f32::consts::TAU;

        let active_sweeps = self.step_auto_sweeps(dt_secs);

        if self.live_router.is_some()
            || self.touch_active
            || !self.held_keys.is_empty()
            || active_sweeps > 0
            || self.open_hud.is_some()
        {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }

        let tokens = ThemeTokens::for_kind(self.theme);
        let mut visuals = if tokens.render.is_light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        visuals.panel_fill = Color32::TRANSPARENT;
        visuals.override_text_color = Some(tokens.text_primary);
        ctx.set_visuals(visuals);

        // Paint full-window skin backdrop first
        let screen_rect = ctx.screen_rect();
        let bg_painter = ctx.layer_painter(egui::LayerId::background());
        paint_canvas_backdrop(&bg_painter, screen_rect, self.theme, &tokens);

        // Flagship OmniFX 5-Zone Hybrid Raster+Vector Studio View (default skin)
        if self.theme == ThemeKind::OmniFxObsidian && !self.rack_view_expanded {
            if self.raster_atlas.is_none() {
                self.raster_atlas = Some(UiRasterAtlas::load(ctx));
            }
            self.draw_omnifx_hybrid_ui(ctx, &tokens);
            return;
        }

        // --- ROW 1: Flagship Studio Header ---
        egui::TopBottomPanel::top("opensynth_header")
            .frame(
                egui::Frame::NONE
                    .fill(tokens.card_bg)
                    .stroke(Stroke::new(1.0_f32, tokens.card_border.linear_multiply(0.6)))
                    .inner_margin(egui::Margin::symmetric(16, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Brand mark (painted glowing dot — no missing Unicode glyphs!)
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::new(14.0, 14.0), Sense::hover());
                    ui.painter().circle_filled(dot_rect.center(), 5.5_f32, tokens.accent);
                    ui.label(
                        RichText::new("OPENSYNTH")
                            .size(17.0)
                            .strong()
                            .color(tokens.text_primary),
                    );
                    ui.label(
                        RichText::new("MODULAR")
                            .size(10.0)
                            .color(tokens.text_muted),
                    );
                    if self.theme == ThemeKind::OmniFxObsidian && self.rack_view_expanded {
                        ui.add_space(6.0);
                        if ui
                            .add(
                                egui::Button::new(RichText::new("< OmniFX Studio").size(10.5).strong().color(tokens.accent))
                                    .fill(tokens.knob_track)
                                    .corner_radius(5.0),
                            )
                            .clicked()
                        {
                            self.rack_view_expanded = false;
                        }
                    }
                    ui.add_space(12.0);

                    // Preset prev / browser toggle / next
                    let total_presets = self.preset_bank.len().max(1);
                    if ui.button("<").clicked() {
                        let idx = (self.factory_index + total_presets - 1) % total_presets;
                        self.load_preset_index(idx);
                    }
                    let browser_label = format!(
                        "{} ({}/{})",
                        self.preset.metadata.name,
                        self.factory_index + 1,
                        total_presets
                    );
                    if ui
                        .add(
                            egui::Button::new(RichText::new(browser_label).strong().size(11.5))
                                .fill(if self.browser_open { tokens.accent.linear_multiply(0.28) } else { tokens.knob_track })
                                .corner_radius(5.0),
                        )
                        .clicked()
                    {
                        self.browser_open = !self.browser_open;
                    }
                    if ui.button(">").clicked() {
                        let idx = (self.factory_index + 1) % total_presets;
                        self.load_preset_index(idx);
                    }

                    let is_fav = self.favorites.contains(&self.preset.metadata.name);
                    if ui
                        .small_button(if is_fav { "★" } else { "☆" })
                        .on_hover_text("Toggle Favorite")
                        .clicked()
                    {
                        let name = self.preset.metadata.name.clone();
                        if is_fav {
                            self.favorites.remove(&name);
                        } else {
                            self.favorites.insert(name);
                        }
                    }

                    ui.add_space(6.0);

                    // Categorized + Insert Module menu covering all 27 modular synth & FX blocks
                    egui::ComboBox::from_id_salt("add_module_box")
                        .width(126.0)
                        .selected_text(RichText::new("+ Insert Module").size(11.5).color(tokens.accent))
                        .show_ui(ui, |ui| {
                            let groups: &[(&str, &[ModuleKind])] = &[
                                ("GRANULAR & SPACE FX", &[
                                    ModuleKind::GranularCloud,
                                    ModuleKind::ShimmerPitchDelay,
                                    ModuleKind::StereoReverb,
                                    ModuleKind::StereoDelay,
                                ]),
                                ("ANALOG & TONE FX", &[
                                    ModuleKind::TubeSaturator8x,
                                    ModuleKind::HarmonicExciter,
                                    ModuleKind::TapeSatComp,
                                    ModuleKind::FormantFilter,
                                    ModuleKind::FreqShifter,
                                    ModuleKind::StereoEqTilt,
                                    ModuleKind::TremoloAutoPan,
                                    ModuleKind::LoFiCrusher,
                                    ModuleKind::AnalogPhaser,
                                    ModuleKind::BbdChorus,
                                    ModuleKind::RingMod,
                                    ModuleKind::OverdriveWavefolder,
                                ]),
                                ("OSCILLATORS & PHYSICAL", &[
                                    ModuleKind::ModalResonator,
                                    ModuleKind::AnalogOsc,
                                    ModuleKind::WavetableOsc,
                                    ModuleKind::SupersawOsc,
                                    ModuleKind::FmOsc,
                                ]),
                                ("FILTERS & MODULATORS", &[
                                    ModuleKind::MoogLadderFilter,
                                    ModuleKind::SvfFilter,
                                    ModuleKind::CombFilter,
                                    ModuleKind::AdsrEnv,
                                    ModuleKind::Lfo,
                                    ModuleKind::SampleAndHold,
                                    ModuleKind::AttenuverterMix,
                                ]),
                            ];
                            for &(header, kinds) in groups {
                                ui.label(RichText::new(header).size(9.5).strong().color(tokens.accent));
                                for &kind in kinds {
                                    if ui.selectable_label(false, kind.name()).clicked() {
                                        self.insert_module_in_chain(kind);
                                    }
                                }
                                ui.separator();
                            }
                        });

                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Matrix")
                                    .size(11.0)
                                    .color(if self.cable_matrix_open { tokens.accent } else { tokens.text_primary }),
                            )
                            .fill(tokens.knob_track)
                            .corner_radius(5.0),
                        )
                        .on_hover_text("Edit Cable Depths (-2..+2) & Patch Matrix")
                        .clicked()
                    {
                        self.cable_matrix_open = !self.cable_matrix_open;
                    }

                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(self.cable_vis.label())
                                    .size(11.5)
                                    .color(tokens.text_primary),
                            )
                            .fill(tokens.knob_track)
                            .corner_radius(5.0),
                        )
                        .clicked()
                    {
                        self.cable_vis = self.cable_vis.next();
                    }

                    ui.add_space(4.0);
                    if ui.small_button("-").clicked() {
                        self.base_octave = (self.base_octave - 1).clamp(1, 6);
                    }
                    ui.label(
                        RichText::new(format!("Oct C{} (A-K)", self.base_octave))
                            .size(11.0)
                            .color(tokens.text_muted),
                    );
                    if ui.small_button("+").clicked() {
                        self.base_octave = (self.base_octave + 1).clamp(1, 6);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let ai_active = self.ai_router_addr().is_some();
                        let ai_text = match self.ai_router_addr() {
                            Some(a) => format!("AI ROUTER :{}", a.port()),
                            None => "AI ROUTER OFF".to_string(),
                        };
                        let ai_btn = egui::Button::new(
                            RichText::new(ai_text)
                                .size(11.0)
                                .strong()
                                .color(if ai_active { tokens.bg_canvas } else { tokens.text_muted }),
                        )
                        .fill(if ai_active { tokens.mod_ring } else { tokens.knob_track })
                        .corner_radius(10.0);
                        if ui.add(ai_btn).clicked() {
                            let _ = self.toggle_ai_router("127.0.0.1:9455");
                        }

                        // Compact Tier Badge
                        let report = validate_for_profile(
                            &self.preset,
                            &EngineProfile::for_tier(self.preview_tier, 48_000.0),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{}V · {}x OS · {} MODS · {} CABLES",
                                report.effective_voices,
                                report.effective_oversampling,
                                report.node_count,
                                report.cable_count
                            ))
                            .size(10.0)
                            .color(tokens.text_muted),
                        );
                    });
                });
            });

        // --- MACRO BAR (4 Live Studio Macro Controls + Save .osynth) ---
        egui::TopBottomPanel::top("opensynth_macro_bar")
            .frame(
                egui::Frame::NONE
                    .fill(tokens.card_bg.linear_multiply(0.92))
                    .stroke(Stroke::new(1.0_f32, tokens.card_border.linear_multiply(0.45)))
                    .inner_margin(egui::Margin::symmetric(16, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("MACROS")
                            .size(10.0)
                            .strong()
                            .color(tokens.accent),
                    );
                    ui.add_space(6.0);
                    let macro_labels: [String; 4] = core::array::from_fn(|idx| {
                        self.preset
                            .macros
                            .iter()
                            .find(|m| m.macro_index as usize == idx)
                            .map(|m| m.label.clone())
                            .unwrap_or_else(|| format!("Macro {}", idx + 1))
                    });
                    for idx in 0..4 {
                        ui.label(
                            RichText::new(format!("M{} {}", idx + 1, macro_labels[idx]))
                                .size(10.5)
                                .color(tokens.text_muted),
                        );
                        let mut val = self.macro_values[idx];
                        let slider = egui::Slider::new(&mut val, 0.0..=1.0)
                            .show_value(false)
                            .trailing_fill(true);
                        if ui.add_sized([82.0, 16.0], slider).changed() {
                            self.set_macro(idx, val);
                        }
                        ui.add_space(8.0);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button("Save .osynth")
                            .on_hover_text("Save current patch to presets/<name>.osynth")
                            .clicked()
                        {
                            if let Ok(json) = self.preset.to_json_pretty() {
                                let safe: String = self
                                    .preset
                                    .metadata
                                    .name
                                    .chars()
                                    .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
                                    .collect();
                                let dir = std::path::PathBuf::from("presets");
                                let _ = std::fs::create_dir_all(&dir);
                                let path = dir.join(format!("{}.osynth", safe));
                                match std::fs::write(&path, json) {
                                    Ok(_) => self.status_message = format!("Saved {}", path.display()),
                                    Err(e) => self.status_message = format!("Save failed: {}", e),
                                }
                            }
                        }
                        ui.label(
                            RichText::new(&self.preset.metadata.category)
                                .size(10.5)
                                .color(tokens.accent),
                        );
                    });
                });
            });

        // --- COLLAPSIBLE MASSIVE-STYLE 300-PRESET BROWSER ---
        if self.browser_open {
            egui::TopBottomPanel::top("opensynth_preset_browser")
                .frame(
                    egui::Frame::NONE
                        .fill(tokens.card_bg)
                        .stroke(Stroke::new(1.0_f32, tokens.accent.linear_multiply(0.5)))
                        .inner_margin(egui::Margin::symmetric(16, 8)),
                )
                .show(ctx, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let all_sel = self.browser_category.is_none();
                        if ui.selectable_label(all_sel, format!("All ({})", self.preset_bank.len())).clicked() {
                            self.browser_category = None;
                        }
                        for &cat in &PRESET_CATEGORIES {
                            let sel = self.browser_category.as_deref() == Some(cat);
                            if ui.selectable_label(sel, cat).clicked() {
                                self.browser_category = Some(cat.to_string());
                            }
                        }
                        if ui.selectable_label(self.favorites_only, format!("★ Favs ({})", self.favorites.len())).clicked() {
                            self.favorites_only = !self.favorites_only;
                        }
                        ui.add(
                            egui::TextEdit::singleline(&mut self.browser_search)
                                .hint_text("Search 300 presets...")
                                .desired_width(160.0),
                        );
                    });
                    ui.add_space(4.0);
                    let indices = self.filtered_preset_indices();
                    egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                        egui::Grid::new("preset_browser_grid")
                            .num_columns(3)
                            .spacing([10.0, 4.0])
                            .show(ui, |ui| {
                                let mut clicked_idx: Option<usize> = None;
                                for (col_i, &idx) in indices.iter().enumerate() {
                                    let p = &self.preset_bank[idx];
                                    let star = if self.favorites.contains(&p.metadata.name) { "★ " } else { "" };
                                    let label = format!("{}{}", star, p.metadata.name);
                                    if ui.selectable_label(self.factory_index == idx, label).clicked() {
                                        clicked_idx = Some(idx);
                                    }
                                    if (col_i + 1) % 3 == 0 {
                                        ui.end_row();
                                    }
                                }
                                if let Some(idx) = clicked_idx {
                                    self.load_preset_index(idx);
                                }
                            });
                    });
                });
        }

        // --- COLLAPSIBLE CABLE DEPTH & MATRIX INSPECTOR ---
        if self.cable_matrix_open {
            egui::TopBottomPanel::top("opensynth_cable_matrix")
                .frame(
                    egui::Frame::NONE
                        .fill(tokens.card_bg)
                        .stroke(Stroke::new(1.0_f32, tokens.mod_ring.linear_multiply(0.5)))
                        .inner_margin(egui::Margin::symmetric(16, 6)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("PATCH MATRIX ({} CABLES)", self.preset.cables.len()))
                                .size(10.5)
                                .strong()
                                .color(tokens.mod_ring),
                        );
                        ui.label(
                            RichText::new("Adjust cable attenuverter depth (-2.0..+2.0) or remove cables")
                                .size(10.0)
                                .color(tokens.text_muted),
                        );
                    });
                    let mut remove_idx: Option<usize> = None;
                    let mut changed = false;
                    egui::ScrollArea::vertical().max_height(110.0).show(ui, |ui| {
                        for idx in 0..self.preset.cables.len() {
                            let c = &mut self.preset.cables[idx];
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "#{}:p{} -> #{}:p{}",
                                        c.from_node, c.from_port, c.to_node, c.to_port
                                    ))
                                    .size(10.5),
                                );
                                if ui
                                    .add(egui::Slider::new(&mut c.amount, -2.0..=2.0).fixed_decimals(2))
                                    .changed()
                                {
                                    changed = true;
                                }
                                if ui.small_button("×").clicked() {
                                    remove_idx = Some(idx);
                                }
                            });
                        }
                    });
                    if let Some(idx) = remove_idx {
                        self.remove_cable(idx);
                    } else if changed {
                        self.reload_preset_to_audio();
                    }
                });
        }

        // --- ROW 4: Bottom 25-Key MicroFreak Capacitive Touch Keyboard ---
        egui::TopBottomPanel::bottom("opensynth_keyboard_panel")
            .resizable(false)
            .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(20, 10)))
            .show(ctx, |ui| {
                let desired = Vec2::new(ui.available_width(), 126.0);
                let (rect, response) = ui.allocate_exact_size(desired, Sense::click_and_drag());

                let primary_down = ui.input(|i| i.pointer.primary_down());
                let ptr_on_kb = response.is_pointer_button_down_on()
                    || (self.touch_active && primary_down);
                if ptr_on_kb {
                    if let Some(pos) = response
                        .interact_pointer_pos()
                        .or_else(|| ui.input(|i| i.pointer.interact_pos()))
                    {
                        let nx = ((pos.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0);
                        let ny = (1.0 - (pos.y - rect.top()) / rect.height().max(1.0)).clamp(0.0, 1.0);
                        let nz = if ui.input(|i| i.modifiers.shift) { 0.95 } else { 0.4 + ny * 0.55 };
                        self.touch_x = nx;
                        self.touch_y = ny;
                        self.touch_z = nz;
                        let target_midi = keyboard_pos_to_midi(nx, ny, self.base_octave);
                        if !self.touch_active {
                            self.touch_active = true;
                            self.touch_start_midi = target_midi;
                            self.push_cmd(AudioCommand::NoteOn {
                                note_id: 777,
                                midi_note: target_midi,
                                velocity: nz,
                            });
                            self.push_cmd(AudioCommand::UpdateExpression {
                                note_id: 777,
                                pitch_bend_semitones: self.pitch_strip * 2.0,
                                slide_y: ny.max(self.mod_strip),
                                pressure_z: nz,
                            });
                        } else {
                            let delta_semi = target_midi - self.touch_start_midi;
                            self.push_cmd(AudioCommand::UpdateExpression {
                                note_id: 777,
                                pitch_bend_semitones: self.pitch_strip * 2.0 + delta_semi,
                                slide_y: ny.max(self.mod_strip),
                                pressure_z: nz,
                            });
                        }
                    }
                } else if self.touch_active {
                    self.touch_active = false;
                    self.push_cmd(AudioCommand::NoteOff { note_id: 777 });
                }

                let painter = ui.painter_at(rect);
                paint_capacitive_keyboard(
                    &painter,
                    rect,
                    self.touch_active || !self.held_keys.is_empty(),
                    self.touch_x,
                    self.touch_y,
                    self.touch_z,
                    &tokens,
                );
            });

        // --- ROW 2 + ROW 3: Hero Visualizers + Structured Modular Rack ---
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(20, 10)))
            .show(ctx, |ui| {
                // ROW 2: Hero Visualizer Deck (Oscilloscope + Filter Curve + ADSR Curve)
                let avail_w = ui.available_width();
                let (cut, res) = self.active_filter_params();
                let (a, d, s, r) = self.active_adsr_params();

                ui.horizontal(|ui| {
                    let h = 118.0_f32;
                    let w1 = avail_w * 0.41;
                    let w2 = avail_w * 0.33;
                    let w3 = (avail_w - w1 - w2 - 16.0).max(120.0);

                    let (r1, _) = ui.allocate_exact_size(Vec2::new(w1, h), Sense::hover());
                    paint_hero_oscilloscope(ui, r1, &self.scope_ring, self.anim_phase, &tokens);

                    let (r2, _) = ui.allocate_exact_size(Vec2::new(w2, h), Sense::hover());
                    paint_filter_curve(ui, r2, cut, res, &tokens);

                    let (r3, _) = ui.allocate_exact_size(Vec2::new(w3, h), Sense::hover());
                    paint_adsr_curve(ui, r3, a, d, s, r, &tokens);
                });

                ui.add_space(6.0);

                // Interactive Horizontal Signal-Chain Pipeline Strip (color-coded chips + quick remove)
                let mut strip_remove_id: Option<u16> = None;
                egui::Frame::NONE
                    .fill(tokens.card_bg.linear_multiply(0.85))
                    .stroke(Stroke::new(1.0, tokens.card_border.linear_multiply(0.45)))
                    .corner_radius(6.0)
                    .inner_margin(egui::Margin::symmetric(10, 4))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                            ui.label(
                                RichText::new("PIPELINE")
                                    .size(9.5)
                                    .strong()
                                    .color(tokens.accent),
                            );
                            for (i, m) in self.preset.modules.iter().enumerate() {
                                if let Some(k) = ModuleKind::from_name(&m.kind) {
                                    if i > 0 {
                                        ui.label(RichText::new("->").size(9.5).color(tokens.text_muted));
                                    }
                                    let col = module_category_color(k, &tokens);
                                    egui::Frame::NONE
                                        .fill(col.linear_multiply(0.18))
                                        .stroke(Stroke::new(1.0, col.linear_multiply(0.75)))
                                        .corner_radius(4.0)
                                        .inner_margin(egui::Margin::symmetric(6, 2))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(format!("{} #{}", m.kind, m.id))
                                                        .size(9.5)
                                                        .color(tokens.text_primary),
                                                );
                                                if k != ModuleKind::OutputSink
                                                    && k != ModuleKind::ExpressiveInput
                                                    && ui.small_button("x").clicked()
                                                {
                                                    strip_remove_id = Some(m.id);
                                                }
                                            });
                                        });
                                }
                            }
                        });
                    });
                if let Some(rm_id) = strip_remove_id {
                    self.preset.modules.retain(|m| m.id != rm_id);
                    self.preset.cables.retain(|c| c.from_node != rm_id && c.to_node != rm_id);
                    self.reload_preset_to_audio();
                    self.status_message = format!("Removed module #{} from pipeline", rm_id);
                }

                ui.add_space(6.0);

                // ROW 3: Structured Modular Rack Grid (3 equal columns — fits 6 modules cleanly with zero overflow!)
                let mut jack_positions: Vec<(JackRef, Pos2)> = Vec::new();
                let mut param_changes: Vec<(u16, u8, f32)> = Vec::new();
                let mut remove_module_id: Option<u16> = None;
                let mut unplug_input: Option<(u16, u8)> = None;
                let cables_snapshot = self.preset.cables.clone();
                let cols = 3usize;
                let card_w = ((avail_w - 24.0) / cols as f32).floor().max(320.0);
                let rack_rect = ui.available_rect_before_wrap();

                egui::ScrollArea::vertical().show(ui, |ui| {
                    egui::Grid::new("modular_rack_grid")
                        .num_columns(cols)
                        .min_col_width(card_w)
                        .max_col_width(card_w)
                        .spacing(Vec2::new(12.0, 12.0))
                        .show(ui, |ui| {
                            for (idx, module) in self.preset.modules.iter_mut().enumerate() {
                                let Some(kind) = ModuleKind::from_name(&module.kind) else {
                                    continue;
                                };
                                let accent_col = module_category_color(kind, &tokens);
                                let frame_resp = egui::Frame::NONE
                                    .fill(tokens.card_bg)
                                    .stroke(Stroke::new(1.2_f32, tokens.card_border.linear_multiply(0.85)))
                                    .corner_radius(tokens.render.corner_radius)
                                    .inner_margin(10.0)
                                    .show(ui, |ui| {
                                        ui.set_width(card_w - 20.0);
                                        ui.set_min_height(166.0);
                                        ui.vertical(|ui| {
                                            // Module header pinned neatly to top-left
                                            ui.horizontal(|ui| {
                                                let (bar_r, _) = ui.allocate_exact_size(Vec2::new(6.0, 12.0), Sense::hover());
                                                ui.painter().rect_filled(bar_r, 2.0, accent_col);
                                                ui.label(
                                                    RichText::new(module.kind.to_uppercase())
                                                        .size(11.5)
                                                        .strong()
                                                        .color(tokens.text_primary),
                                                );
                                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                    if kind != ModuleKind::OutputSink
                                                        && ui
                                                            .small_button("x")
                                                            .on_hover_text("Remove module")
                                                            .clicked()
                                                    {
                                                        remove_module_id = Some(module.id);
                                                    }
                                                    ui.label(
                                                        RichText::new(format!("#{}", module.id))
                                                            .size(10.0)
                                                            .color(tokens.text_muted),
                                                    );
                                                });
                                            });
                                            ui.add_space(4.0);
                                            if paint_effector_visualizer(ui, kind, &module.params, self.anim_phase, &tokens) {
                                                ui.add_space(4.0);
                                            }

                                            if kind.params().is_empty() {
                                                ui.label(
                                                    RichText::new("MPE / MICROFREAK X-Y-Z SOURCE")
                                                        .size(9.5)
                                                        .color(tokens.text_muted),
                                                );
                                                ui.add_space(62.0);
                                            } else {
                                                // Sculpted rotary knobs in uniform fixed-width cells (zero clutter — right-click ANY knob to Automate!)
                                                ui.horizontal_wrapped(|ui| {
                                                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                                                    for pdesc in kind.params() {
                                                        // Hide internal pwm_auto flag (replaced by universal right-click Automate on every knob)
                                                        if kind == ModuleKind::AnalogOsc && pdesc.id.0 == 5 {
                                                            continue;
                                                        }
                                                        let val_ref = if let Some(p) =
                                                            module.params.iter_mut().find(|p| p.id == pdesc.id.0)
                                                        {
                                                            &mut p.value
                                                        } else {
                                                            module.params.push(opensynth_preset::PresetParam {
                                                                id: pdesc.id.0,
                                                                value: pdesc.default,
                                                            });
                                                            &mut module.params.last_mut().unwrap().value
                                                        };
                                                        let has_cv = cables_snapshot.iter().any(|c| {
                                                            c.to_node == module.id
                                                                && c.to_port == pdesc.cv_input_port.0
                                                        });
                                                        let key = (module.id, pdesc.id.0);
                                                        let sweep_vis = self.auto_sweeps.get(&key).and_then(|s| {
                                                            if s.enabled {
                                                                Some(KnobSweepVisual {
                                                                    min_norm: normalize_param(s.range_min, pdesc.min, pdesc.max),
                                                                    max_norm: normalize_param(s.range_max, pdesc.min, pdesc.max),
                                                                })
                                                            } else {
                                                                None
                                                            }
                                                        });
                                                        let auto_on = sweep_vis.is_some();

                                                        ui.allocate_ui(Vec2::new(66.0, 82.0), |ui| {
                                                            let (resp, knob_center) = rotary_knob_ex(
                                                                ui,
                                                                val_ref,
                                                                pdesc.min,
                                                                pdesc.max,
                                                                pdesc.default,
                                                                pdesc.name,
                                                                has_cv,
                                                                sweep_vis,
                                                                &tokens,
                                                            );
                                                            // Keep live HUD anchored directly on its knob if open
                                                            if let Some(hud) = &mut self.open_hud {
                                                                if hud.node_id == module.id && hud.param_id == pdesc.id.0 {
                                                                    hud.anchor_center = knob_center;
                                                                }
                                                            }
                                                            if resp.changed() {
                                                                param_changes.push((module.id, pdesc.id.0, *val_ref));
                                                                if auto_on {
                                                                    if let Some(s) = self.auto_sweeps.get_mut(&key) {
                                                                        s.enabled = false;
                                                                    }
                                                                }
                                                            }
                                                            if resp.secondary_clicked() {
                                                                let cur_v = *val_ref;
                                                                self.auto_sweeps.entry(key).or_insert_with(|| {
                                                                    KnobAutoSweep::default_for_param(
                                                                        pdesc.name,
                                                                        pdesc.min,
                                                                        pdesc.max,
                                                                        cur_v,
                                                                    )
                                                                });
                                                                self.open_hud = Some(ActiveKnobHud {
                                                                    node_id: module.id,
                                                                    param_id: pdesc.id.0,
                                                                    anchor_center: knob_center,
                                                                    drag_target: None,
                                                                });
                                                            }
                                                        });
                                                    }
                                                });
                                            }

                                            ui.add_space(4.0);
                                            if paint_effector_visualizer(ui, kind, &module.params, self.anim_phase, &tokens) {
                                                ui.add_space(4.0);
                                            }

                                            // Labeled Port Jacks neatly along the bottom strip
                                            ui.horizontal_wrapped(|ui| {
                                                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                                                for port in kind.ports() {
                                                    let color = match port.kind {
                                                        PortKind::Audio => tokens.cable_audio,
                                                        PortKind::Cv => tokens.cable_cv,
                                                        PortKind::Gate => tokens.cable_gate,
                                                    };
                                                    ui.allocate_ui(Vec2::new(34.0, 30.0), |ui| {
                                                        ui.vertical_centered(|ui| {
                                                            let (rect, resp) = ui.allocate_exact_size(
                                                                Vec2::new(15.0, 15.0),
                                                                Sense::click_and_drag(),
                                                            );
                                                            let center = rect.center();
                                                            let jref = JackRef {
                                                                node_id: module.id,
                                                                port_id: port.id.0,
                                                                direction: port.direction,
                                                                kind: port.kind,
                                                            };
                                                            jack_positions.push((jref, center));

                                                            ui.painter().circle_filled(center, 6.2_f32, tokens.knob_track);
                                                            ui.painter().circle_stroke(
                                                                center,
                                                                6.2_f32,
                                                                Stroke::new(2.0_f32, color),
                                                            );
                                                            if resp.drag_started()
                                                                && port.direction == PortDirection::Output
                                                            {
                                                                self.dragging_from = Some((jref, center));
                                                            }
                                                            if resp.secondary_clicked()
                                                                && port.direction == PortDirection::Input
                                                            {
                                                                unplug_input = Some((module.id, port.id.0));
                                                            }
                                                            let short = short_port_label(port.name);
                                                            ui.label(
                                                                RichText::new(short)
                                                                    .size(8.0)
                                                                    .color(tokens.text_muted),
                                                            );
                                                            let hint = if port.direction == PortDirection::Input {
                                                                format!(
                                                                    "{} ({:?} Input) — Right-click to unplug",
                                                                    port.name, port.kind
                                                                )
                                                            } else {
                                                                format!(
                                                                    "{} ({:?} Output) — Drag to any input jack",
                                                                    port.name, port.kind
                                                                )
                                                            };
                                                            resp.on_hover_text(hint);
                                                        });
                                                    });
                                                }
                                            });
                                        });
                                    });

                                // Skin-specific chrome overlays
                                let r = frame_resp.response.rect;
                                match tokens.render.card {
                                    CardStyle::BrushedMetalRack => {
                                        for pt in [
                                            Pos2::new(r.left() + 6.0, r.top() + 6.0),
                                            Pos2::new(r.right() - 6.0, r.top() + 6.0),
                                            Pos2::new(r.left() + 6.0, r.bottom() - 6.0),
                                            Pos2::new(r.right() - 6.0, r.bottom() - 6.0),
                                        ] {
                                            ui.painter().circle_filled(pt, 2.8_f32, Color32::from_rgb(130, 134, 142));
                                            ui.painter().line_segment(
                                                [pt - Vec2::new(1.8, 1.8), pt + Vec2::new(1.8, 1.8)],
                                                Stroke::new(0.8_f32, Color32::from_rgb(30, 32, 36)),
                                            );
                                        }
                                    }
                                    CardStyle::FrostedGlass => {
                                        // Top specular glass highlight edge
                                        ui.painter().line_segment(
                                            [Pos2::new(r.left() + 10.0, r.top() + 1.0), Pos2::new(r.right() - 10.0, r.top() + 1.0)],
                                            Stroke::new(1.2_f32, Color32::from_rgba_premultiplied(255, 255, 255, 55)),
                                        );
                                    }
                                    CardStyle::FlatSlate => {
                                        // Crisp category top accent bar (Vital/Serum style)
                                        ui.painter().rect_filled(
                                            Rect::from_min_max(r.left_top(), Pos2::new(r.right(), r.top() + 3.0)),
                                            2.0,
                                            accent_col,
                                        );
                                    }
                                    CardStyle::EditorialGrid => {}
                                }

                                if (idx + 1) % cols == 0 {
                                    ui.end_row();
                                }
                            }
                        });
                });

                for (nid, pid, val) in param_changes {
                    self.push_cmd(AudioCommand::SetParam {
                        node: NodeId(nid),
                        param: ParamId(pid),
                        value: val,
                    });
                }
                if let Some(rm_id) = remove_module_id {
                    self.preset.modules.retain(|m| m.id != rm_id);
                    self.preset
                        .cables
                        .retain(|c| c.from_node != rm_id && c.to_node != rm_id);
                    self.reload_preset_to_audio();
                }
                if let Some((to_n, to_p)) = unplug_input {
                    self.preset
                        .cables
                        .retain(|c| !(c.to_node == to_n && c.to_port == to_p));
                    self.reload_preset_to_audio();
                }

                // Hanging Reason-style patch cables (clipped cleanly to the rack area above the keyboard)
                let cable_painter = ctx
                    .layer_painter(egui::LayerId::new(
                        egui::Order::Middle,
                        egui::Id::new("patch_cables_layer"),
                    ))
                    .with_clip_rect(rack_rect);
                if self.cable_vis != CableVisibility::Off {
                    let alpha_mul = if self.cable_vis == CableVisibility::Dim {
                        0.28
                    } else {
                        0.85
                    };
                    for cable in &self.preset.cables {
                        let from_pos = jack_positions
                            .iter()
                            .find(|(j, _)| j.node_id == cable.from_node && j.port_id == cable.from_port);
                        let to_pos = jack_positions
                            .iter()
                            .find(|(j, _)| j.node_id == cable.to_node && j.port_id == cable.to_port);
                        if let (Some((jf, p0)), Some((_, p3))) = (from_pos, to_pos) {
                            let color = match jf.kind {
                                PortKind::Audio => tokens.cable_audio,
                                PortKind::Cv => tokens.cable_cv,
                                PortKind::Gate => tokens.cable_gate,
                            }
                            .linear_multiply(alpha_mul);
                            paint_styled_cable(&cable_painter, *p0, *p3, color, tokens.render.cable);
                        }
                    }
                }

                // Circular Knob Automation HUD overlay (rendered on top of everything when open)
                if let Some(mut hud) = self.open_hud {
                    let hud_key = (hud.node_id, hud.param_id);
                    let param_info = self
                        .preset
                        .modules
                        .iter()
                        .find(|m| m.id == hud.node_id)
                        .and_then(|m| {
                            let kind = ModuleKind::from_name(&m.kind)?;
                            let pd = kind.params().iter().find(|p| p.id.0 == hud.param_id)?;
                            let cv = m
                                .params
                                .iter()
                                .find(|p| p.id == hud.param_id)
                                .map(|p| p.value)
                                .unwrap_or(pd.default);
                            Some((pd.name, pd.name.to_uppercase(), pd.min, pd.max, pd.default, cv))
                        });

                    if let Some((pname, plabel, pmin, pmax, pdef, cur_val)) = param_info {
                        let entry = self.auto_sweeps.entry(hud_key).or_insert_with(|| {
                            KnobAutoSweep::default_for_param(pname, pmin, pmax, cur_val)
                        });
                        let hud_res = knob_automation_hud(
                            ctx,
                            hud.anchor_center,
                            &plabel,
                            pmin,
                            pmax,
                            &mut entry.enabled,
                            &mut entry.rate_hz,
                            &mut entry.range_min,
                            &mut entry.range_max,
                            entry.phase,
                            &mut hud.drag_target,
                            &tokens,
                        );
                        if hud_res.reset_requested {
                            if let Some(m) = self.preset.modules.iter_mut().find(|m| m.id == hud.node_id) {
                                if let Some(p) = m.params.iter_mut().find(|p| p.id == hud.param_id) {
                                    p.value = pdef;
                                }
                            }
                            self.push_cmd(AudioCommand::SetParam {
                                node: NodeId(hud.node_id),
                                param: ParamId(hud.param_id),
                                value: pdef,
                            });
                        }
                        self.open_hud = if hud_res.close_requested { None } else { Some(hud) };
                    } else {
                        self.open_hud = None;
                    }
                }

                if let Some((from_jack, start_pos)) = self.dragging_from {
                    if let Some(pointer) = ctx.pointer_latest_pos() {
                        paint_styled_cable(
                            &cable_painter,
                            start_pos,
                            pointer,
                            tokens.accent,
                            tokens.render.cable,
                        );
                        if ctx.input(|i| i.pointer.any_released()) {
                            for &(target_jack, tpos) in &jack_positions {
                                if hit_test_jack([pointer.x, pointer.y], [tpos.x, tpos.y], 13.0)
                                    && can_connect_jacks(from_jack, target_jack)
                                {
                                    self.preset.cables.push(PresetCable {
                                        from_node: from_jack.node_id,
                                        from_port: from_jack.port_id,
                                        to_node: target_jack.node_id,
                                        to_port: target_jack.port_id,
                                        amount: 1.0,
                                    });
                                    self.reload_preset_to_audio();
                                    break;
                                }
                            }
                            self.dragging_from = None;
                        }
                    }
                }
            });
    }
}

fn module_category_color(kind: ModuleKind, tokens: &ThemeTokens) -> Color32 {
    match kind {
        ModuleKind::AnalogOsc | ModuleKind::WavetableOsc | ModuleKind::SupersawOsc | ModuleKind::FmOsc => {
            tokens.cable_audio
        }
        ModuleKind::MoogLadderFilter
        | ModuleKind::SvfFilter
        | ModuleKind::CombFilter
        | ModuleKind::FormantFilter => tokens.mod_ring,
        ModuleKind::AdsrEnv
        | ModuleKind::Lfo
        | ModuleKind::SampleAndHold
        | ModuleKind::ExpressiveInput => tokens.cable_cv,
        ModuleKind::GranularCloud | ModuleKind::ShimmerPitchDelay | ModuleKind::StereoReverb => {
            tokens.accent
        }
        _ => tokens.cable_gate,
    }
}

impl RackUiState {
    /// Render the flagship OmniFX-Grade 5-Zone Hybrid Raster+Vector Studio UI
    /// matching `docs/design/omnifx/OpenSynth_OmniFX_CAD_Blueprint_XY.png`:
    /// - Z1 Header (44px): Raster logo, `< Preset >` pill, AI Router, MasterReverb, Full Rack, Skin
    /// - Z2 Signal Chain Ribbon (104px): Raster In/Out stereo meters + raster module icons + 3.5mm jacks
    /// - Z3 Hero Visualizer Stage: Live waveform + Filter/FFT + Saturation S-Curve + 8-Bar Harmonics
    /// - Z4 Modular Knob & CV Deck: LFO/Env + selected module raster knobs + 3.5mm CV jacks + HUD
    /// - Z5 Bottom Performance Deck: Raster PITCH/MOD touch strips + MicroFreak 2-Oct PCB keyboard
    fn draw_omnifx_hybrid_ui(&mut self, ctx: &egui::Context, tokens: &ThemeTokens) {
        let mut jack_positions: HashMap<(u16, u8), (Pos2, JackRef)> = HashMap::new();
        let mut strip_jacks: Vec<(Pos2, JackRef)> = Vec::new();
        let mut remove_mod_id: Option<u16> = None;
        let mut insert_mod_kind: Option<ModuleKind> = None;
        let mut clicked_hud: Option<(u16, u8, Pos2)> = None;

        // Ensure selected_module_id points to a valid module in the current preset
        if self.selected_module_id.is_none()
            || !self
                .preset
                .modules
                .iter()
                .any(|m| Some(m.id) == self.selected_module_id)
        {
            self.selected_module_id = self
                .preset
                .modules
                .iter()
                .find(|m| matches!(m.kind.as_str(), "MoogLadderFilter" | "SvfFilter" | "HarmonicExciter"))
                .or_else(|| self.preset.modules.first())
                .map(|m| m.id);
        }

        // Compute live RMS level from scope ring for Z2 stereo meters
        let live_rms = if self.scope_ring.is_empty() {
            0.0
        } else {
            let sum: f32 = self.scope_ring.iter().map(|s| s * s).sum();
            (sum / self.scope_ring.len() as f32).sqrt() * 2.2
        };
        let in_lvl = (live_rms * 0.85).clamp(0.0, 1.0);
        let out_lvl_l = live_rms.clamp(0.0, 1.1);
        let out_lvl_r = (live_rms * 0.94).clamp(0.0, 1.1);

        // ====================================================================
        // Z1: TOP HEADER BAR (44px)
        // ====================================================================
        egui::TopBottomPanel::top("omnifx_z1_header")
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(24, 26, 32))
                    .stroke(Stroke::new(1.0_f32, tokens.card_border))
                    .inner_margin(egui::Margin::symmetric(16, 7)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(atlas) = &self.raster_atlas {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                        ui.painter().image(atlas.logo_mark.id(), r, uv, Color32::WHITE);
                    }
                    ui.label(
                        RichText::new("OpenSynth")
                            .size(16.0)
                            .strong()
                            .color(tokens.text_primary),
                    );
                    ui.add_space(16.0);

                    // Centered Preset Pill (< Name >)
                    let total = self.preset_bank.len().max(1);
                    if ui.button("<").clicked() {
                        let idx = (self.factory_index + total - 1) % total;
                        self.load_preset_index(idx);
                    }
                    let pill_txt = format!("  {} ({}/{})  ", self.preset.metadata.name, self.factory_index + 1, total);
                    if ui
                        .add(
                            egui::Button::new(RichText::new(pill_txt).size(11.5).strong().color(tokens.text_primary))
                                .fill(if self.browser_open {
                                    tokens.accent.linear_multiply(0.32)
                                } else {
                                    Color32::from_rgb(32, 35, 43)
                                })
                                .stroke(Stroke::new(1.0_f32, tokens.card_border))
                                .corner_radius(6.0),
                        )
                        .clicked()
                    {
                        self.browser_open = !self.browser_open;
                    }
                    if ui.button(">").clicked() {
                        let idx = (self.factory_index + 1) % total;
                        self.load_preset_index(idx);
                    }

                    ui.add_space(8.0);
                    // Unleashed Oversampling Tier Pill: [ 2x | 4x | 8x 384kHz ]
                    egui::Frame::NONE
                        .fill(Color32::from_rgb(18, 21, 27))
                        .stroke(Stroke::new(1.0_f32, tokens.card_border))
                        .corner_radius(6.0)
                        .inner_margin(egui::Margin::symmetric(4, 2))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                                for &(os_val, lbl) in &[(2u8, "2x"), (4u8, "4x"), (8u8, "8x 384kHz")] {
                                    let active = self.oversampling == os_val;
                                    let fill = if active && os_val == 8 {
                                        Color32::from_rgb(245, 158, 11)
                                    } else if active {
                                        Color32::from_rgb(31, 209, 165)
                                    } else {
                                        Color32::from_rgb(26, 30, 38)
                                    };
                                    let txt_col = if active {
                                        Color32::from_rgb(14, 17, 22)
                                    } else {
                                        tokens.text_muted
                                    };
                                    let btn = egui::Button::new(
                                        RichText::new(lbl).monospace().size(9.5).strong().color(txt_col),
                                    )
                                    .fill(fill)
                                    .corner_radius(4.0);
                                    if ui.add(btn).clicked() {
                                        self.oversampling = os_val;
                                        self.push_cmd(AudioCommand::SetProfile(
                                            EngineProfile::for_tier(self.preview_tier, 48_000.0)
                                                .with_oversampling(os_val),
                                        ));
                                    }
                                }
                            });
                        });

                    ui.add_space(6.0);
                    // Live CPU % & RAM MB Resource Telemetry Pill
                    let res = self.res_monitor.poll();
                    let cpu_col = if res.cpu_percent > 70.0 {
                        Color32::from_rgb(251, 113, 133)
                    } else if res.cpu_percent > 35.0 {
                        Color32::from_rgb(245, 158, 11)
                    } else {
                        Color32::from_rgb(52, 211, 153)
                    };
                    egui::Frame::NONE
                        .fill(Color32::from_rgb(20, 22, 28))
                        .stroke(Stroke::new(1.0_f32, tokens.card_border))
                        .corner_radius(6.0)
                        .inner_margin(egui::Margin::symmetric(8, 3))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                                ui.label(
                                    RichText::new(format!("CPU {:4.1}%", res.cpu_percent))
                                        .monospace()
                                        .size(9.5)
                                        .color(cpu_col),
                                );
                                // Mini live CPU load bar
                                let (bar_r, _) = ui.allocate_exact_size(Vec2::new(34.0, 6.0), Sense::hover());
                                let bp = ui.painter_at(bar_r);
                                bp.rect_filled(bar_r, 3.0, Color32::from_rgb(34, 38, 48));
                                let bw = (bar_r.width() * (res.cpu_percent / 100.0).clamp(0.04, 1.0)).max(2.0);
                                bp.rect_filled(
                                    Rect::from_min_size(bar_r.min, Vec2::new(bw, bar_r.height())),
                                    3.0,
                                    cpu_col,
                                );
                                ui.label(
                                    RichText::new(format!("RAM {:.0}MB", res.ram_mb))
                                        .monospace()
                                        .size(9.5)
                                        .color(Color32::from_rgb(56, 189, 248)),
                                );
                            });
                        });

                    ui.add_space(6.0);
                    // Master Hall Reverb quick mix
                    ui.label(RichText::new("Hall").size(10.0).color(tokens.text_muted));
                    let mut rev_mix = self.master_reverb[0];
                    if ui
                        .add(egui::Slider::new(&mut rev_mix, 0.0..=0.85).show_value(false))
                        .changed()
                    {
                        self.master_reverb[0] = rev_mix;
                        self.push_cmd(AudioCommand::SetMasterReverb {
                            mix: self.master_reverb[0],
                            decay: self.master_reverb[1],
                            damping: self.master_reverb[2],
                        });
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Skin switcher (all 7 skins)
                        egui::ComboBox::from_id_salt("omnifx_skin_box")
                            .width(136.0)
                            .selected_text(RichText::new(self.theme.label()).size(10.0))
                            .show_ui(ui, |ui| {
                                for &sk in ThemeKind::ALL {
                                    if ui.selectable_label(self.theme == sk, sk.label()).clicked() {
                                        self.theme = sk;
                                    }
                                }
                            });

                        if ui
                            .add(
                                egui::Button::new(RichText::new("Full Rack").size(10.0))
                                    .fill(Color32::from_rgb(32, 35, 43))
                                    .corner_radius(5.0),
                            )
                            .clicked()
                        {
                            self.rack_view_expanded = true;
                        }

                        if ui
                            .add(
                                egui::Button::new(RichText::new(self.cable_vis.label()).size(10.0))
                                    .fill(Color32::from_rgb(32, 35, 43))
                                    .corner_radius(5.0),
                            )
                            .clicked()
                        {
                            self.cable_vis = self.cable_vis.next();
                        }

                        let ai_on = self.live_router.is_some() || self.ai_router.is_some();
                        let ai_col = if ai_on {
                            Color32::from_rgb(52, 211, 153)
                        } else {
                            tokens.text_muted
                        };
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(if ai_on { "AI Router: ON" } else { "AI Router" })
                                        .size(10.5)
                                        .color(ai_col),
                                )
                                .fill(if ai_on {
                                    Color32::from_rgba_unmultiplied(52, 211, 153, 28)
                                } else {
                                    Color32::from_rgb(30, 33, 40)
                                })
                                .stroke(Stroke::new(1.0_f32, ai_col.linear_multiply(0.55)))
                                .corner_radius(6.0),
                            )
                            .clicked()
                        {
                            let _ = self.toggle_ai_router("127.0.0.1:9455");
                        }
                    });
                });
            });

        // Optional Preset Browser Drawer (373 presets)
        if self.browser_open {
            egui::SidePanel::left("omnifx_preset_drawer")
                .resizable(true)
                .default_width(250.0)
                .frame(
                    egui::Frame::NONE
                        .fill(Color32::from_rgb(22, 24, 30))
                        .stroke(Stroke::new(1.0_f32, tokens.card_border))
                        .inner_margin(egui::Margin::same(10)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("PRESETS (373)").strong().size(11.5).color(tokens.accent));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("X").clicked() {
                                self.browser_open = false;
                            }
                        });
                    });
                    ui.text_edit_singleline(&mut self.browser_search);
                    ui.horizontal_wrapped(|ui| {
                        if ui.selectable_label(self.browser_category.is_none(), "All").clicked() {
                            self.browser_category = None;
                        }
                        for &cat in &PRESET_CATEGORIES {
                            let active = self.browser_category.as_deref() == Some(cat);
                            if ui.selectable_label(active, cat).clicked() {
                                self.browser_category = Some(cat.to_string());
                            }
                        }
                    });
                    ui.separator();
                    let indices = self.filtered_preset_indices();
                    let mut pick: Option<usize> = None;
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for idx in indices {
                            let p = &self.preset_bank[idx];
                            let active = idx == self.factory_index;
                            if ui
                                .selectable_label(active, format!("{} [{}]", p.metadata.name, p.metadata.category))
                                .clicked()
                            {
                                pick = Some(idx);
                            }
                        }
                    });
                    if let Some(idx) = pick {
                        self.load_preset_index(idx);
                    }
                });
        }

        // ====================================================================
        // Z5: BOTTOM PERFORMANCE DECK (Exact 1:1 natural aspect ratios for
        // `pitch_mod_panel.png` [212/320 = 0.6625] & `microfreak_keyboard.png` [1064/320 = 3.325])
        // ====================================================================
        egui::TopBottomPanel::bottom("omnifx_z5_performance_deck")
            .resizable(false)
            .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(16, 8)))
            .show(ctx, |ui| {
                let avail_w = ui.available_width();
                let gap = 10.0_f32;
                let deck_h = 240.0_f32;
                // Exact 1:1 aspect ratio for Pitch/Mod (212/320 = 0.6625) and MicroFreak PCB (1064/320 = 3.325)
                let pm_w = (deck_h * (212.0 / 320.0)).round(); // 159 px
                let kb_w_nat = (deck_h * (1064.0 / 320.0)).round(); // 798 px
                let kb_w = kb_w_nat.min((avail_w - pm_w - gap).max(260.0));
                let perf_w = (avail_w - pm_w - kb_w - gap * 2.0).max(0.0);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);

                    // Z5-A: Capacitive PITCH & MOD Touch Strip Panel (Exact 1:1 Raster)
                    let (pm_rect, _) = ui.allocate_exact_size(Vec2::new(pm_w, deck_h), Sense::hover());
                    if let Some(atlas) = &self.raster_atlas {
                        let (new_p, new_m, p_jack, m_jack) = paint_pitch_mod_panel_raster(
                            ui,
                            pm_rect,
                            self.pitch_strip,
                            self.mod_strip,
                            atlas,
                        );
                        if let Some(pv) = new_p {
                            self.set_pitch_strip(pv);
                        }
                        if let Some(mv) = new_m {
                            self.set_mod_strip(mv);
                        }
                        // Register PITCH/MOD CV-out jacks (mapped to ExpressiveInput NodeId(1) ports 0 & 1)
                        strip_jacks.push((
                            p_jack,
                            JackRef {
                                node_id: 1,
                                port_id: 0,
                                direction: PortDirection::Output,
                                kind: PortKind::Cv,
                            },
                        ));
                        strip_jacks.push((
                            m_jack,
                            JackRef {
                                node_id: 1,
                                port_id: 1,
                                direction: PortDirection::Output,
                                kind: PortKind::Cv,
                            },
                        ));
                    }

                    // Z5-B: MicroFreak 2-Octave Gold-PCB Capacitive Touch Keyboard (Exact 1:1 Raster)
                    let (kb_rect, kb_resp) =
                        ui.allocate_exact_size(Vec2::new(kb_w, deck_h), Sense::click_and_drag());
                    let primary_down = ui.input(|i| i.pointer.primary_down());
                    let ptr_on_kb = kb_resp.is_pointer_button_down_on()
                        || (self.touch_active && primary_down);
                    if ptr_on_kb {
                        if let Some(pos) = kb_resp
                            .interact_pointer_pos()
                            .or_else(|| ui.input(|i| i.pointer.interact_pos()))
                        {
                            let nx = ((pos.x - kb_rect.left()) / kb_rect.width().max(1.0)).clamp(0.0, 1.0);
                            let ny = (1.0 - (pos.y - kb_rect.top()) / kb_rect.height().max(1.0)).clamp(0.0, 1.0);
                            let nz = if ui.input(|i| i.modifiers.shift) { 0.95 } else { 0.42 + ny * 0.54 };
                            self.touch_x = nx;
                            self.touch_y = ny;
                            self.touch_z = nz;
                            let target_midi = keyboard_pos_to_midi(nx, ny, self.base_octave);
                            if !self.touch_active {
                                self.touch_active = true;
                                self.touch_start_midi = target_midi;
                                self.push_cmd(AudioCommand::NoteOn {
                                    note_id: 777,
                                    midi_note: target_midi,
                                    velocity: nz,
                                });
                                self.push_cmd(AudioCommand::UpdateExpression {
                                    note_id: 777,
                                    pitch_bend_semitones: self.pitch_strip * 2.0,
                                    slide_y: ny.max(self.mod_strip),
                                    pressure_z: nz,
                                });
                            } else {
                                // Glissando relative to initial key: sliding to any key reaches the
                                // EXACT same pitch as clicking that key directly!
                                let delta_semi = target_midi - self.touch_start_midi;
                                self.push_cmd(AudioCommand::UpdateExpression {
                                    note_id: 777,
                                    pitch_bend_semitones: self.pitch_strip * 2.0 + delta_semi,
                                    slide_y: ny.max(self.mod_strip),
                                    pressure_z: nz,
                                });
                            }
                        }
                    } else if self.touch_active {
                        self.touch_active = false;
                        self.push_cmd(AudioCommand::NoteOff { note_id: 777 });
                    }
                    if let Some(atlas) = &self.raster_atlas {
                        let painter = ui.painter_at(kb_rect);
                        paint_microfreak_keyboard_raster(
                            &painter,
                            kb_rect,
                            self.touch_active,
                            self.touch_x,
                            self.touch_y,
                            self.touch_z,
                            &self.held_keys,
                            self.base_octave,
                            atlas,
                        );
                    }

                    // Z5-C: Expressive Touch Telemetry & Octave Performance Deck
                    if perf_w >= 120.0 {
                        egui::Frame::NONE
                            .fill(Color32::from_rgb(24, 26, 32))
                            .stroke(Stroke::new(1.0_f32, tokens.card_border))
                            .corner_radius(8.0)
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_min_size(Vec2::new(perf_w - 20.0, deck_h - 20.0));
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("EXPRESSIVE DECK")
                                            .size(9.5)
                                            .strong()
                                            .color(tokens.text_muted),
                                    );
                                    ui.add_space(6.0);

                                    // Octave switcher (C1..C6)
                                    ui.horizontal(|ui| {
                                        if ui
                                            .add(
                                                egui::Button::new(RichText::new("OCT -").size(10.0))
                                                    .fill(Color32::from_rgb(32, 35, 43))
                                                    .corner_radius(5.0),
                                            )
                                            .clicked()
                                        {
                                            self.base_octave = (self.base_octave - 1).clamp(1, 5);
                                        }
                                        ui.label(
                                            RichText::new(format!(
                                                "C{}–C{}",
                                                self.base_octave,
                                                self.base_octave + 2
                                            ))
                                            .monospace()
                                            .strong()
                                            .size(11.0)
                                            .color(tokens.accent),
                                        );
                                        if ui
                                            .add(
                                                egui::Button::new(RichText::new("OCT +").size(10.0))
                                                    .fill(Color32::from_rgb(32, 35, 43))
                                                    .corner_radius(5.0),
                                            )
                                            .clicked()
                                        {
                                            self.base_octave = (self.base_octave + 1).clamp(1, 5);
                                        }
                                    });

                                    ui.add_space(10.0);
                                    // Live X / Y / Z Capacitive Touch Bars
                                    let bars = [
                                        ("SLIDE X", self.touch_x, Color32::from_rgb(56, 189, 248)),
                                        ("TIMBRE Y", self.touch_y, Color32::from_rgb(245, 158, 11)),
                                        ("PRESS Z", self.touch_z, Color32::from_rgb(251, 113, 133)),
                                        ("MOD STRIP", self.mod_strip, Color32::from_rgb(167, 139, 250)),
                                    ];
                                    for (lbl, val, col) in bars {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(lbl)
                                                    .monospace()
                                                    .size(8.5)
                                                    .color(tokens.text_muted),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    ui.label(
                                                        RichText::new(format!("{:.0}%", val * 100.0))
                                                            .monospace()
                                                            .size(8.5)
                                                            .color(tokens.text_primary),
                                                    );
                                                },
                                            );
                                        });
                                        let (br, _) = ui.allocate_exact_size(
                                            Vec2::new(ui.available_width(), 6.0),
                                            Sense::hover(),
                                        );
                                        let bp = ui.painter_at(br);
                                        bp.rect_filled(br, 3.0, Color32::from_rgb(18, 20, 26));
                                        let fw = (br.width() * val.clamp(0.0, 1.0)).max(2.0);
                                        bp.rect_filled(
                                            Rect::from_min_size(br.min, Vec2::new(fw, br.height())),
                                            3.0,
                                            col,
                                        );
                                        ui.add_space(5.0);
                                    }

                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new("Reset Pitch")
                                                        .size(9.5)
                                                        .color(tokens.text_primary),
                                                )
                                                .fill(Color32::from_rgb(32, 35, 43))
                                                .corner_radius(5.0),
                                            )
                                            .clicked()
                                        {
                                            self.set_pitch_strip(0.0);
                                        }
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new("Panic")
                                                        .size(9.5)
                                                        .color(Color32::from_rgb(251, 113, 133)),
                                                )
                                                .fill(Color32::from_rgb(42, 24, 30))
                                                .corner_radius(5.0),
                                            )
                                            .clicked()
                                        {
                                            self.touch_active = false;
                                            self.held_keys.clear();
                                            self.push_cmd(AudioCommand::NoteOff { note_id: 777 });
                                            self.reload_preset_to_audio();
                                        }
                                    });
                                });
                            });
                    }
                });
            });

        // ====================================================================
        // Z2 + Z3 + Z4: CENTRAL PANEL (RIBBON + HERO STAGE + MODULAR KNOB DECK)
        // ====================================================================
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(16, 6)))
            .show(ctx, |ui| {
                let avail_w = ui.available_width();
                let avail_h = ui.available_height();

                // ------------------------------------------------------------
                // Z2: TOP SIGNAL CHAIN RIBBON (104px, In flush-left, Out flush-right)
                // ------------------------------------------------------------
                let ribbon_h = 104.0_f32;
                let meter_w = 48.0_f32;
                let add_w = 44.0_f32;
                let strip_w = (avail_w - meter_w * 2.0 - add_w - 22.0).max(260.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);

                    // Left In Meter (Raster)
                    let (in_r, _) = ui.allocate_exact_size(Vec2::new(meter_w, ribbon_h), Sense::hover());
                    if let Some(atlas) = &self.raster_atlas {
                        paint_stereo_meter_raster(&ui.painter_at(in_r), in_r, in_lvl, in_lvl, "In", atlas, tokens);
                    }

                    // Module Tiles Strip (top-aligned, full height, zero bottom clipping!)
                    ui.allocate_ui_with_layout(
                        Vec2::new(strip_w, ribbon_h),
                        egui::Layout::left_to_right(egui::Align::Min),
                        |ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                            let modules_snap: Vec<(u16, String, Option<ModuleKind>)> = self
                                .preset
                                .modules
                                .iter()
                                .map(|m| (m.id, m.kind.clone(), ModuleKind::from_name(&m.kind)))
                                .collect();
                            let visible_count = modules_snap
                                .iter()
                                .filter(|(_, _, k)| {
                                    matches!(k, Some(kk) if *kk != ModuleKind::ExpressiveInput && *kk != ModuleKind::OutputSink)
                                })
                                .count()
                                .max(1);
                            let tile_w = ((strip_w - (visible_count.saturating_sub(1) as f32 * 8.0))
                                / visible_count as f32)
                                .clamp(96.0, 148.0);
                            for (mod_id, kind_name, kind_opt) in modules_snap {
                                let Some(kind) = kind_opt else { continue };
                                if kind == ModuleKind::ExpressiveInput || kind == ModuleKind::OutputSink {
                                    continue;
                                }
                                let is_sel = self.selected_module_id == Some(mod_id);
                                let cat_col = module_category_color(kind, tokens);
                                let tile_size = Vec2::new(tile_w, ribbon_h);
                                let (t_rect, t_resp) = ui.allocate_exact_size(tile_size, Sense::click());
                                if t_resp.clicked() {
                                    self.selected_module_id = Some(mod_id);
                                }

                                let p = ui.painter_at(t_rect);
                                p.rect_filled(
                                    t_rect,
                                    8.0,
                                    if is_sel {
                                        Color32::from_rgba_unmultiplied(
                                            cat_col.r(),
                                            cat_col.g(),
                                            cat_col.b(),
                                            26,
                                        )
                                    } else {
                                        Color32::from_rgb(28, 30, 36)
                                    },
                                );
                                p.rect_stroke(
                                    t_rect,
                                    8.0,
                                    Stroke::new(
                                        if is_sel { 1.6_f32 } else { 1.0_f32 },
                                        if is_sel { cat_col } else { tokens.card_border },
                                    ),
                                    egui::StrokeKind::Inside,
                                );

                                // Status LED dot top-left + active mix % top-right (Reference A/B)
                                p.circle_filled(Pos2::new(t_rect.left() + 10.0, t_rect.top() + 10.0), 3.4, cat_col);
                                let mix_pct = self
                                    .preset
                                    .modules
                                    .iter()
                                    .find(|m| m.id == mod_id)
                                    .and_then(|m| m.params.last())
                                    .map(|pr| {
                                        if pr.value <= 1.05 && pr.value >= 0.0 {
                                            format!("{:.0}%", pr.value * 100.0)
                                        } else {
                                            "100%".to_string()
                                        }
                                    })
                                    .unwrap_or_else(|| "100%".to_string());
                                p.text(
                                    Pos2::new(t_rect.right() - 8.0, t_rect.top() + 10.0),
                                    egui::Align2::RIGHT_CENTER,
                                    mix_pct,
                                    egui::FontId::monospace(9.0),
                                    tokens.text_muted,
                                );

                                // Large seamless raster module icon centered (Reference A/B)
                                if let Some(atlas) = &self.raster_atlas {
                                    let tex = atlas.icon_for_module(kind);
                                    let icon_rect = Rect::from_center_size(
                                        Pos2::new(t_rect.center().x, t_rect.top() + 45.0),
                                        Vec2::splat(60.0),
                                    );
                                    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                                    p.image(tex.id(), icon_rect, uv, Color32::WHITE);

                                    // Bottom-left IN jack & Bottom-right OUT jack (Raster 3.5mm)
                                    let ports = kind.ports();
                                    let in_port = ports.iter().find(|pd| pd.direction == PortDirection::Input);
                                    let out_port = ports.iter().find(|pd| pd.direction == PortDirection::Output);

                                    if let Some(ip) = in_port {
                                        let jc = Pos2::new(t_rect.left() + 13.0, t_rect.bottom() - 13.0);
                                        let connected = self
                                            .preset
                                            .cables
                                            .iter()
                                            .any(|c| c.to_node == mod_id && c.to_port == ip.id.0);
                                        let jref = JackRef {
                                            node_id: mod_id,
                                            port_id: ip.id.0,
                                            direction: PortDirection::Input,
                                            kind: ip.kind,
                                        };
                                        paint_jack_raster(&p, jc, 15.0, connected, false, atlas);
                                        jack_positions.insert((mod_id, ip.id.0), (jc, jref));
                                    }
                                    if let Some(op) = out_port {
                                        let jc = Pos2::new(t_rect.right() - 13.0, t_rect.bottom() - 13.0);
                                        let connected = self
                                            .preset
                                            .cables
                                            .iter()
                                            .any(|c| c.from_node == mod_id && c.from_port == op.id.0);
                                        let jref = JackRef {
                                            node_id: mod_id,
                                            port_id: op.id.0,
                                            direction: PortDirection::Output,
                                            kind: op.kind,
                                        };
                                        paint_jack_raster(&p, jc, 15.0, connected, false, atlas);
                                        jack_positions.insert((mod_id, op.id.0), (jc, jref));
                                    }
                                }

                                // Short module label centered at bottom
                                let short_name = match kind {
                                    ModuleKind::HarmonicExciter => "Harmonics",
                                    ModuleKind::TubeSaturator8x => "Tube 8x",
                                    ModuleKind::ModalResonator => "Modal",
                                    ModuleKind::MoogLadderFilter => "Moog LP",
                                    ModuleKind::SvfFilter => "SVF Filter",
                                    ModuleKind::TapeSatComp => "Saturation",
                                    ModuleKind::OverdriveWavefolder => "Overdrive",
                                    ModuleKind::BbdChorus => "Chorus",
                                    ModuleKind::StereoDelay => "Delay",
                                    ModuleKind::StereoReverb => "Reverb",
                                    ModuleKind::SupersawOsc => "Supersaw",
                                    ModuleKind::WavetableOsc => "Wavetable",
                                    ModuleKind::AnalogOsc => "Analog Osc",
                                    ModuleKind::FmOsc => "FM Osc",
                                    ModuleKind::AdsrEnv => "ADSR Env",
                                    ModuleKind::AttenuverterMix => "VCA Mix",
                                    _ => kind_name.as_str(),
                                };
                                p.text(
                                    Pos2::new(t_rect.center().x, t_rect.bottom() - 13.0),
                                    egui::Align2::CENTER_CENTER,
                                    short_name,
                                    egui::FontId::proportional(9.5),
                                    tokens.text_primary,
                                );

                                // Right-click tile to remove module
                                if t_resp.secondary_clicked() {
                                    remove_mod_id = Some(mod_id);
                                }
                            }
                        },
                    );

                    // "+" Add Module Tile (all 28 modules)
                    egui::ComboBox::from_id_salt("omnifx_add_mod_btn")
                        .width(add_w)
                        .selected_text(RichText::new("+").size(16.0).strong().color(tokens.accent))
                        .show_ui(ui, |ui| {
                            for &k in opensynth_core::ALL_MODULE_KINDS {
                                if k == ModuleKind::ExpressiveInput || k == ModuleKind::OutputSink {
                                    continue;
                                }
                                if ui.button(k.name()).clicked() {
                                    insert_mod_kind = Some(k);
                                }
                            }
                        });

                    // Right Out Meter (Raster, flush right!)
                    let (out_r, _) = ui.allocate_exact_size(Vec2::new(meter_w, ribbon_h), Sense::hover());
                    if let Some(atlas) = &self.raster_atlas {
                        paint_stereo_meter_raster(&ui.painter_at(out_r), out_r, out_lvl_l, out_lvl_r, "Out", atlas, tokens);
                    }
                });

                ui.add_space(8.0);

                // ------------------------------------------------------------
                // Z3: HERO CENTER VISUALIZER STAGE (fills cleanly with zero dead gap)
                // ------------------------------------------------------------
                let knob_deck_h = 104.0_f32;
                let hero_h = (avail_h - ribbon_h - knob_deck_h - 18.0).clamp(160.0, 420.0);
                let (hero_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, hero_h), Sense::hover());
                let (cut, res) = self.active_filter_params();
                let (sat_drv, h_even, h_odd, h_air, h_sub) = self.active_harmonics_and_sat_params();
                let sel_mod_info = self
                    .selected_module_id
                    .and_then(|id| self.preset.modules.iter().find(|m| m.id == id))
                    .map(|m| (m.id, m.kind.clone(), m.params.clone()));
                let focus_harmonics = sel_mod_info
                    .as_ref()
                    .map(|(_, k, _)| matches!(k.as_str(), "HarmonicExciter" | "TapeSatComp" | "OverdriveWavefolder" | "LoFiCrusher" | "TubeSaturator8x"))
                    .unwrap_or(false);
                match sel_mod_info.as_ref().map(|(_, k, _)| k.as_str()) {
                    Some("ModalResonator") => {
                        let (mid, _, params) = sel_mod_info.as_ref().unwrap();
                        let get_p = |pid: u8, def: f32| {
                            params.iter().find(|p| p.id == pid).map(|p| p.value).unwrap_or(def)
                        };
                        let body = (get_p(0, 0.0).clamp(0.0, 3.0) + 0.5) as u8;
                        let mat = get_p(1, 0.35);
                        let brt = get_p(3, 0.65);
                        let pos = get_p(5, 0.27);
                        let left_rect = Rect::from_min_size(hero_rect.min, Vec2::new(hero_rect.width() * 0.44, hero_rect.height()));
                        let right_rect = Rect::from_min_max(
                            Pos2::new(left_rect.right() + 10.0, hero_rect.top()),
                            hero_rect.max,
                        );
                        paint_omnifx_hero_stage(
                            ui, left_rect, &self.scope_ring, self.anim_phase, cut, res,
                            sat_drv, h_even, h_odd, h_air, h_sub, false, tokens,
                        );
                        if let Some(new_body) = paint_modal_resonator_stage(
                            ui, right_rect, body, mat, brt, pos, self.raster_atlas.as_ref(), tokens,
                        ) {
                            self.set_module_param(*mid, 0, new_body as f32);
                        }
                    }
                    Some("TubeSaturator8x") => {
                        let (mid, _, params) = sel_mod_info.as_ref().unwrap();
                        let get_p = |pid: u8, def: f32| {
                            params.iter().find(|p| p.id == pid).map(|p| p.value).unwrap_or(def)
                        };
                        let drv = get_p(0, 3.2);
                        let bias = get_p(1, 0.35);
                        let topo = (get_p(2, 0.0).clamp(0.0, 3.0) + 0.5) as u8;
                        let left_rect = Rect::from_min_size(hero_rect.min, Vec2::new(hero_rect.width() * 0.44, hero_rect.height()));
                        let right_rect = Rect::from_min_max(
                            Pos2::new(left_rect.right() + 10.0, hero_rect.top()),
                            hero_rect.max,
                        );
                        paint_omnifx_hero_stage(
                            ui, left_rect, &self.scope_ring, self.anim_phase, cut, res,
                            sat_drv, h_even, h_odd, h_air, h_sub, true, tokens,
                        );
                        if let Some(new_topo) = paint_tube8x_stage(
                            ui, right_rect, drv, bias, topo, self.oversampling, tokens,
                        ) {
                            self.set_module_param(*mid, 2, new_topo as f32);
                        }
                    }
                    _ => {
                        paint_omnifx_hero_stage(
                            ui,
                            hero_rect,
                            &self.scope_ring,
                            self.anim_phase,
                            cut,
                            res,
                            sat_drv,
                            h_even,
                            h_odd,
                            h_air,
                            h_sub,
                            focus_harmonics,
                            tokens,
                        );
                    }
                }

                ui.add_space(8.0);

                // ------------------------------------------------------------
                // Z4: MODULAR KNOB & CV DECK (104px, full width + 4 Macros on right)
                // ------------------------------------------------------------
                egui::Frame::NONE
                    .fill(Color32::from_rgb(24, 26, 32))
                    .stroke(Stroke::new(1.0_f32, tokens.card_border))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.set_min_size(Vec2::new(avail_w - 24.0, knob_deck_h - 12.0));
                        ui.horizontal(|ui| {
                            // Left LFO / ENV CV output block
                            let (mod_box, _) = ui.allocate_exact_size(Vec2::new(88.0, knob_deck_h - 16.0), Sense::hover());
                            let mp = ui.painter_at(mod_box);
                            mp.rect_filled(mod_box, 6.0, Color32::from_rgb(20, 22, 27));
                            mp.rect_stroke(mod_box, 6.0, Stroke::new(1.0_f32, tokens.card_border), egui::StrokeKind::Inside);

                            let lfo_id = self.preset.modules.iter().find(|m| m.kind == "Lfo").map(|m| m.id);
                            let env_id = self.preset.modules.iter().find(|m| m.kind == "AdsrEnv").map(|m| m.id);

                            let lfo_y = mod_box.top() + 22.0;
                            let env_y = mod_box.bottom() - 22.0;
                            mp.circle_filled(Pos2::new(mod_box.left() + 12.0, lfo_y), 3.5, Color32::from_rgb(236, 72, 153));
                            mp.text(Pos2::new(mod_box.left() + 22.0, lfo_y), egui::Align2::LEFT_CENTER, "LFO", egui::FontId::proportional(10.0), tokens.text_primary);
                            mp.circle_filled(Pos2::new(mod_box.left() + 12.0, env_y), 3.5, Color32::from_rgb(245, 158, 11));
                            mp.text(Pos2::new(mod_box.left() + 22.0, env_y), egui::Align2::LEFT_CENTER, "Env", egui::FontId::proportional(10.0), tokens.text_primary);

                            if let Some(atlas) = &self.raster_atlas {
                                let lfo_jc = Pos2::new(mod_box.right() - 14.0, lfo_y);
                                let env_jc = Pos2::new(mod_box.right() - 14.0, env_y);
                                paint_jack_raster(&mp, lfo_jc, 16.0, lfo_id.is_some(), false, atlas);
                                paint_jack_raster(&mp, env_jc, 16.0, env_id.is_some(), false, atlas);
                                if let Some(lid) = lfo_id {
                                    jack_positions.insert(
                                        (lid, 3),
                                        (lfo_jc, JackRef { node_id: lid, port_id: 3, direction: PortDirection::Output, kind: PortKind::Cv }),
                                    );
                                }
                                if let Some(eid) = env_id {
                                    jack_positions.insert(
                                        (eid, 5),
                                        (env_jc, JackRef { node_id: eid, port_id: 5, direction: PortDirection::Output, kind: PortKind::Cv }),
                                    );
                                }
                            }

                            ui.add_space(10.0);

                            // Selected module's rotary knobs (using raster knob sprites + 3.5mm CV-in jacks)
                            if let Some(sel_id) = self.selected_module_id {
                                if let Some(m_idx) = self.preset.modules.iter().position(|m| m.id == sel_id) {
                                    let kind_opt = ModuleKind::from_name(&self.preset.modules[m_idx].kind);
                                    if let Some(kind) = kind_opt {
                                        let accent = module_category_color(kind, tokens);
                                        let p_descs = kind.params();
                                        let mut changed_params: Vec<(u8, f32)> = Vec::new();
                                        let use_titanium = matches!(
                                            kind,
                                            ModuleKind::HarmonicExciter
                                                | ModuleKind::TapeSatComp
                                                | ModuleKind::MoogLadderFilter
                                                | ModuleKind::TubeSaturator8x
                                                | ModuleKind::ModalResonator
                                        );
                                        for (pi, pd) in p_descs.iter().take(8).enumerate() {
                                            let mut val = self.preset.modules[m_idx]
                                                .params
                                                .iter()
                                                .find(|p| p.id == pd.id.0)
                                                .map(|p| p.value)
                                                .unwrap_or(pd.default);
                                            let sweep_vis = self
                                                .auto_sweeps
                                                .get(&(sel_id, pd.id.0))
                                                .filter(|sw| sw.enabled)
                                                .map(|sw| KnobSweepVisual {
                                                    min_norm: normalize_param(sw.range_min, pd.min, pd.max),
                                                    max_norm: normalize_param(sw.range_max, pd.min, pd.max),
                                                });
                                            if let Some(atlas) = &self.raster_atlas {
                                                let k_accent = if pi == 2 || pi == 3 {
                                                    Color32::from_rgb(245, 158, 11)
                                                } else if pi >= 6 {
                                                    Color32::from_rgb(52, 211, 153)
                                                } else {
                                                    accent
                                                };
                                                let pretty_lbl = pretty_param_label(pd.name);
                                                let (ch, hud, center) = rotary_knob_raster(
                                                    ui,
                                                    &pretty_lbl,
                                                    &mut val,
                                                    pd.min,
                                                    pd.max,
                                                    50.0,
                                                    k_accent,
                                                    sweep_vis,
                                                    use_titanium,
                                                    atlas,
                                                    tokens,
                                                );
                                                if ch {
                                                    changed_params.push((pd.id.0, val));
                                                }
                                                if hud {
                                                    clicked_hud = Some((sel_id, pd.id.0, center));
                                                }
                                                // 3.5mm CV-in jack right beside each knob
                                                let cv_jc = Pos2::new(center.x + 32.0, center.y - 16.0);
                                                let cv_connected = self.preset.cables.iter().any(|c| {
                                                    c.to_node == sel_id && c.to_port == pd.cv_input_port.0
                                                });
                                                paint_jack_raster(
                                                    &ui.painter(),
                                                    cv_jc,
                                                    15.0,
                                                    cv_connected,
                                                    false,
                                                    atlas,
                                                );
                                                jack_positions.insert(
                                                    (sel_id, pd.cv_input_port.0),
                                                    (
                                                        cv_jc,
                                                        JackRef {
                                                            node_id: sel_id,
                                                            port_id: pd.cv_input_port.0,
                                                            direction: PortDirection::Input,
                                                            kind: PortKind::Cv,
                                                        },
                                                    ),
                                                );
                                            }
                                            ui.add_space(6.0);
                                        }
                                        for (pid, v) in changed_params {
                                            if let Some(p) = self.preset.modules[m_idx]
                                                .params
                                                .iter_mut()
                                                .find(|p| p.id == pid)
                                            {
                                                p.value = v;
                                            } else {
                                                self.preset.modules[m_idx]
                                                    .params
                                                    .push(opensynth_preset::PresetParam { id: pid, value: v });
                                            }
                                            self.push_cmd(AudioCommand::SetParam {
                                                node: NodeId(sel_id),
                                                param: ParamId(pid),
                                                value: v,
                                            });
                                        }
                                    }
                                }
                            }

                            // Right-aligned 4-Macro Performance Strip inside Z4
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let macro_labels: Vec<String> = (0..4)
                                    .map(|i| {
                                        self.preset
                                            .macros
                                            .iter()
                                            .find(|m| m.macro_index as usize == i)
                                            .map(|m| m.label.clone())
                                            .unwrap_or_else(|| format!("M{}", i + 1))
                                    })
                                    .collect();
                                let mut macro_updates: Vec<(usize, f32)> = Vec::new();
                                for i in (0..4).rev() {
                                    let mut mv = self.macro_values[i];
                                    if let Some(atlas) = &self.raster_atlas {
                                        let m_col = match i {
                                            0 => Color32::from_rgb(56, 189, 248),
                                            1 => Color32::from_rgb(245, 158, 11),
                                            2 => Color32::from_rgb(129, 140, 248),
                                            _ => Color32::from_rgb(167, 139, 250),
                                        };
                                        let (ch, _, _) = rotary_knob_raster(
                                            ui,
                                            &macro_labels[i],
                                            &mut mv,
                                            0.0,
                                            1.0,
                                            44.0,
                                            m_col,
                                            None,
                                            false,
                                            atlas,
                                            tokens,
                                        );
                                        if ch {
                                            macro_updates.push((i, mv));
                                        }
                                    }
                                }
                                for (idx, v) in macro_updates {
                                    self.set_macro(idx, v);
                                }
                            });
                        });
                    });
            });

        // Apply deferred module remove / insert
        if let Some(id) = remove_mod_id {
            self.preset.modules.retain(|m| m.id != id);
            self.preset.cables.retain(|c| c.from_node != id && c.to_node != id);
            self.reload_preset_to_audio();
        }
        if let Some(k) = insert_mod_kind {
            self.insert_module_in_chain(k);
        }
        if let Some((nid, pid, anchor)) = clicked_hud {
            self.open_hud = Some(ActiveKnobHud {
                node_id: nid,
                param_id: pid,
                anchor_center: anchor,
                drag_target: None,
            });
        }

        // ====================================================================
        // OVERLAY: UNIVERSAL ANY-TO-ANY PATCH CABLES + DRAG-TO-PATCH + HUD
        // ====================================================================
        for (pos, jref) in strip_jacks {
            jack_positions.entry((jref.node_id, jref.port_id)).or_insert((pos, jref));
        }

        // Pointer drag-to-patch interaction across ALL visible 3.5mm jacks
        let ptr_pos = ctx.input(|i| i.pointer.hover_pos());
        let ptr_pressed = ctx.input(|i| i.pointer.primary_pressed());
        let ptr_released = ctx.input(|i| i.pointer.primary_released());
        if ptr_pressed {
            if let Some(pos) = ptr_pos {
                for &(jc, jref) in jack_positions.values() {
                    if jref.direction == PortDirection::Output
                        && hit_test_jack([pos.x, pos.y], [jc.x, jc.y], 12.0)
                    {
                        self.dragging_from = Some((jref, jc));
                        break;
                    }
                }
            }
        }
        if ptr_released {
            if let (Some((from_j, _)), Some(pos)) = (self.dragging_from.take(), ptr_pos) {
                for &(jc, to_j) in jack_positions.values() {
                    if can_connect_jacks(from_j, to_j)
                        && hit_test_jack([pos.x, pos.y], [jc.x, jc.y], 14.0)
                    {
                        self.preset.cables.push(PresetCable {
                            from_node: from_j.node_id,
                            from_port: from_j.port_id,
                            to_node: to_j.node_id,
                            to_port: to_j.port_id,
                            amount: 1.0,
                        });
                        self.reload_preset_to_audio();
                        break;
                    }
                }
            }
        }

        // Paint translucent glowing modular patch cables on foreground layer
        if self.cable_vis != CableVisibility::Off {
            let fg = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("omnifx_cables_fg"),
            ));
            let alpha_mul = if self.cable_vis == CableVisibility::Dim { 0.35 } else { 0.88 };
            for c in &self.preset.cables {
                if let (Some(&(p0, j0)), Some(&(p1, _))) = (
                    jack_positions.get(&(c.from_node, c.from_port)),
                    jack_positions.get(&(c.to_node, c.to_port)),
                ) {
                    let base_col = match j0.kind {
                        PortKind::Audio => tokens.cable_audio,
                        PortKind::Cv => tokens.cable_cv,
                        PortKind::Gate => tokens.cable_gate,
                    };
                    let col = Color32::from_rgba_unmultiplied(
                        base_col.r(),
                        base_col.g(),
                        base_col.b(),
                        (255.0 * alpha_mul) as u8,
                    );
                    paint_styled_cable(&fg, p0, p1, col, tokens.render.cable);
                }
            }
            if let (Some((from_j, p0)), Some(p1)) = (self.dragging_from, ptr_pos) {
                let col = match from_j.kind {
                    PortKind::Audio => tokens.cable_audio,
                    PortKind::Cv => tokens.cable_cv,
                    PortKind::Gate => tokens.cable_gate,
                };
                paint_styled_cable(&fg, p0, p1, col, tokens.render.cable);
            }
        }

        // Right-click Circular Knob Auto-Sweep HUD overlay
        if let Some(mut hud) = self.open_hud {
            let mut close_hud = false;
            if let Some(m) = self.preset.modules.iter().find(|m| m.id == hud.node_id) {
                if let Some(kind) = ModuleKind::from_name(&m.kind) {
                    if let Some(pd) = kind.params().iter().find(|p| p.id.0 == hud.param_id) {
                        let cur_val = m
                            .params
                            .iter()
                            .find(|p| p.id == hud.param_id)
                            .map(|p| p.value)
                            .unwrap_or(pd.default);
                        let sw = self
                            .auto_sweeps
                            .entry((hud.node_id, hud.param_id))
                            .or_insert_with(|| KnobAutoSweep::default_for_param(pd.name, pd.min, pd.max, cur_val));
                        let res = knob_automation_hud(
                            ctx,
                            hud.anchor_center,
                            pd.name,
                            pd.min,
                            pd.max,
                            &mut sw.enabled,
                            &mut sw.rate_hz,
                            &mut sw.range_min,
                            &mut sw.range_max,
                            sw.phase,
                            &mut hud.drag_target,
                            tokens,
                        );
                        if res.close_requested {
                            close_hud = true;
                        }
                    }
                }
            }
            self.open_hud = if close_hud { None } else { Some(hud) };
        }
    }
}

/// Map normalized `(nx, ny)` in `[0..1] x [0..1]` (`ny=1` top, `ny=0` bottom) onto the
/// exact 2-octave (14 white keys + 10 black keys in 2-3-2-3 layout) MicroFreak PCB keyboard.
pub fn keyboard_pos_to_midi(nx: f32, ny: f32, base_octave: i32) -> f32 {
    const WHITE_SEMITONES: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
    // Black keys sit on the boundaries between white keys (0|1=C#, 1|2=D#, 3|4=F#, 4|5=G#, 5|6=A#)
    const BLACK_KEYS: [(f32, i32); 10] = [
        (1.0, 1),
        (2.0, 3),
        (4.0, 6),
        (5.0, 8),
        (6.0, 10),
        (8.0, 13),
        (9.0, 15),
        (11.0, 18),
        (12.0, 20),
        (13.0, 22),
    ];

    let base_midi = (base_octave + 1) * 12;
    // Account for the ~3% dark outer bezel on left & right of `microfreak_keyboard.png`
    let kx = ((nx - 0.03) / 0.94).clamp(0.0, 0.9999);
    let white_pos = kx * 14.0;

    // Upper 62% of the keyboard height contains the 10 black keys
    if ny > 0.38 {
        for &(boundary, semi) in &BLACK_KEYS {
            if (white_pos - boundary).abs() < 0.32 {
                return (base_midi + semi) as f32;
            }
        }
    }

    let white_idx = (white_pos.floor() as usize).min(13);
    let oct = (white_idx / 7) as i32;
    let deg = white_idx % 7;
    (base_midi + oct * 12 + WHITE_SEMITONES[deg]) as f32
}

fn pretty_param_label(raw: &str) -> String {
    match raw {
        "cutoff_hz" => "Cutoff".into(),
        "resonance" => "Res".into(),
        "drive" => "Drive".into(),
        "keytrack" => "Keytrack".into(),
        "poles" => "Poles".into(),
        "warmth" => "Warmth".into(),
        "even_harmonics" => "Even".into(),
        "odd_harmonics" => "Odd".into(),
        "air_shimmer" => "Air".into(),
        "sub_warmth" => "Sub".into(),
        "output_trim" => "Trim".into(),
        "mix" => "Mix".into(),
        "pulse_width" => "PW".into(),
        "stereo_width" => "Width".into(),
        "feedback" => "Feedback".into(),
        "rate_hz" => "Rate".into(),
        "decay_s" => "Decay".into(),
        "attack_s" => "Attack".into(),
        "release_s" => "Release".into(),
        "sustain" => "Sustain".into(),
        other => other
            .replace("_hz", "")
            .replace("_ms", "")
            .replace("_db", "")
            .replace('_', " "),
    }
}

fn short_port_label(name: &str) -> &'static str {
    match name {
        "audio_in" | "audio_in_l" => "IN L",
        "audio_in_r" => "IN R",
        "audio_out" | "audio_out_l" | "out_l" => "OUT L",
        "audio_out_r" | "out_r" => "OUT R",
        "pitch_cv" => "PITCH",
        "detune_cv" => "DET",
        "pw_cv" => "PW",
        "sub_cv" => "SUB",
        "morph_cv" => "MRPH",
        "unison_cv" => "UNI",
        "mix_cv" => "MIX",
        "ratio_cv" => "RAT",
        "index_cv" => "IDX",
        "ext_fm_in" => "FM",
        "cutoff_cv" => "CUT",
        "res_cv" => "RES",
        "drive_cv" => "DRV",
        "gate_in" | "gate_out" => "GATE",
        "attack_cv" => "ATK",
        "decay_cv" => "DEC",
        "sustain_cv" => "SUS",
        "release_cv" => "REL",
        "env_out" => "ENV",
        "rate_cv" => "RATE",
        "depth_cv" => "DEP",
        "cv_out" => "CV",
        "in_a" => "IN A",
        "in_b" => "IN B",
        "vca_cv" => "VCA",
        "slide_y_cv" => "Y",
        "pressure_z_cv" => "Z",
        "velocity_cv" => "VEL",
        "fold_cv" => "FOLD",
        "time_cv" => "TIME",
        "feedback_cv" => "FB",
        "gain_cv" => "GAIN",
        _ => "IO",
    }
}
