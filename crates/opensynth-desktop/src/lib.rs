//! `opensynth-desktop`: Standalone + VST3 + CLAP plugin wrapping `opensynth-core`,
//! `opensynth-preset`, and optional `opensynth-api`, with Reason-style `egui` modular rack UI.

pub mod bridge;
pub mod live_router;
pub mod rack_ui;
pub mod sys_metrics;
pub mod theme;
pub mod ui_assets;
pub mod widgets;

use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};

use nih_plug::prelude::*;
use nih_plug_egui::{create_egui_editor, EguiState};
use opensynth_core::voice::DesktopSynthEngine;
use opensynth_core::EngineProfile;
use opensynth_preset::factory::massive_neuro_reese;
use rtrb::{Consumer, Producer};

use crate::bridge::{create_audio_bridge, create_scope_bridge, AudioCommand};
use crate::rack_ui::RackUiState;

#[derive(Params)]
pub struct OpenSynthParams {
    #[persist = "editor-state"]
    editor_state: Arc<EguiState>,

    #[id = "master_gain"]
    pub master_gain: FloatParam,

    #[id = "master_reverb_mix"]
    pub master_reverb_mix: FloatParam,
}

impl Default for OpenSynthParams {
    fn default() -> Self {
        Self {
            editor_state: EguiState::from_size(1280, 840),
            master_gain: FloatParam::new(
                "Master Gain",
                0.90,
                FloatRange::Linear { min: 0.0, max: 1.4 },
            ),
            master_reverb_mix: FloatParam::new(
                "Master Hall Reverb",
                0.24,
                FloatRange::Linear { min: 0.0, max: 0.85 },
            ),
        }
    }
}

/// Core lock-free audio processor used by both the `nih-plug` plugin and headless integration tests.
pub struct HeadlessProcessor {
    pub engine: Box<DesktopSynthEngine>,
    consumer: Consumer<AudioCommand>,
    scope_prod: Producer<f32>,
    scratch_l: [f32; 128],
    scratch_r: [f32; 128],
}

impl HeadlessProcessor {
    pub fn new(profile: EngineProfile) -> (Self, Producer<AudioCommand>) {
        let (proc, prod, _scope_cons) = Self::new_with_scope(profile);
        (proc, prod)
    }

    pub fn new_with_scope(
        profile: EngineProfile,
    ) -> (Self, Producer<AudioCommand>, Consumer<f32>) {
        let (prod, cons) = create_audio_bridge(256);
        let (scope_prod, scope_cons) = create_scope_bridge(2048);
        let mut engine = DesktopSynthEngine::new_boxed(profile);
        engine.set_master_reverb(0.24, 0.84, 0.34);
        let preset = massive_neuro_reese();
        if let Ok(bp) = preset.to_blueprint() {
            let _ = engine.load_patch(&bp);
        }
        (
            Self {
                engine,
                consumer: cons,
                scope_prod,
                scratch_l: [0.0; 128],
                scratch_r: [0.0; 128],
            },
            prod,
            scope_cons,
        )
    }

    /// Drain all pending lock-free commands from UI/AI Router (zero mutex, zero alloc).
    pub fn drain_commands(&mut self) -> usize {
        let mut count = 0;
        while let Ok(cmd) = self.consumer.pop() {
            count += 1;
            match cmd {
                AudioCommand::LoadBlueprint(bp) => {
                    let _ = self.engine.load_patch(&bp);
                }
                AudioCommand::SetParam { node, param, value } => {
                    self.engine.set_param(node, param, value);
                }
                AudioCommand::SetMasterReverb { mix, decay, damping } => {
                    self.engine.set_master_reverb(mix, decay, damping);
                }
                AudioCommand::SetProfile(prof) => {
                    self.engine.set_profile(prof);
                }
                AudioCommand::NoteOn {
                    note_id,
                    midi_note,
                    velocity,
                } => {
                    self.engine.note_on(note_id, midi_note, velocity);
                }
                AudioCommand::NoteOff { note_id } => {
                    self.engine.note_off(note_id);
                }
                AudioCommand::UpdateExpression {
                    note_id,
                    pitch_bend_semitones,
                    slide_y,
                    pressure_z,
                } => {
                    self.engine
                        .update_expression(note_id, pitch_bend_semitones, slide_y, pressure_z);
                }
            }
        }
        count
    }

    /// Process an arbitrary-length stereo buffer in 128-sample chunks.
    pub fn process_stereo(&mut self, out_l: &mut [f32], out_r: &mut [f32], master_gain: f32) {
        self.drain_commands();
        let total = out_l.len().min(out_r.len());
        let mut offset = 0;
        while offset < total {
            let chunk = (total - offset).min(128);
            self.engine
                .render_stereo(&mut self.scratch_l[..chunk], &mut self.scratch_r[..chunk]);
            for i in 0..chunk {
                // Transparent linear + soft-knee studio limiter:
                // 100% linear (zero harmonic distortion) up to +/-0.72, smooth knee ceiling at +/-0.95.
                let soft_limit = |x: f32| -> f32 {
                    let a = x.abs();
                    if a <= 0.72 {
                        x
                    } else {
                        x.signum() * (0.72 + 0.23 * ((a - 0.72) / 0.23).tanh())
                    }
                };
                let sl = soft_limit(self.scratch_l[i] * master_gain);
                let sr = soft_limit(self.scratch_r[i] * master_gain);
                out_l[offset + i] = sl;
                out_r[offset + i] = sr;
                // Non-blocking lock-free scope push (silently drops if UI is closed)
                let _ = self.scope_prod.push((sl + sr) * 0.5);
            }
            offset += chunk;
        }
    }
}

pub struct OpenSynthPlugin {
    params: Arc<OpenSynthParams>,
    processor: HeadlessProcessor,
    producer: Arc<Mutex<Producer<AudioCommand>>>,
    scope_consumer: Arc<Mutex<Consumer<f32>>>,
    sustain_down: bool,
    sustained_notes: [bool; 128],
    active_notes: [bool; 128],
    pitch_bend_semi: f32,
    mod_wheel: f32,
}

impl Default for OpenSynthPlugin {
    fn default() -> Self {
        let (processor, prod, scope_cons) =
            HeadlessProcessor::new_with_scope(EngineProfile::desktop_unleashed(48_000.0));
        Self {
            params: Arc::new(OpenSynthParams::default()),
            processor,
            producer: Arc::new(Mutex::new(prod)),
            scope_consumer: Arc::new(Mutex::new(scope_cons)),
            sustain_down: false,
            sustained_notes: [false; 128],
            active_notes: [false; 128],
            pitch_bend_semi: 0.0,
            mod_wheel: 0.5,
        }
    }
}

impl Plugin for OpenSynthPlugin {
    const NAME: &'static str = "OpenSynth";
    const VENDOR: &'static str = "OpenSynth";
    const URL: &'static str = "https://opensynth.dev";
    const EMAIL: &'static str = "hello@opensynth.dev";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];

    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let mut state_val = RackUiState::new(massive_neuro_reese(), Arc::clone(&self.producer));
        state_val.attach_scope(Arc::clone(&self.scope_consumer));
        let router_env = std::env::var("OPENSYNTH_AI_ROUTER").unwrap_or_else(|_| "127.0.0.1:9455".into());
        if !router_env.eq_ignore_ascii_case("off") && !router_env.trim().is_empty() {
            if state_val.start_live_router(&router_env).is_err() {
                let _ = state_val.start_live_router("127.0.0.1:0");
            }
        }
        let ui_state = Arc::new(Mutex::new(state_val));
        create_egui_editor(
            self.params.editor_state.clone(),
            ui_state,
            |_, _| {},
            move |egui_ctx, _setter, state| {
                if let Ok(mut s) = state.lock() {
                    s.draw(egui_ctx);
                }
            },
        )
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        let mut prof = self.processor.engine.profile();
        prof.sample_rate = buffer_config.sample_rate;
        self.processor.engine.set_profile(prof);
        true
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        while let Some(event) = context.next_event() {
            match event {
                NoteEvent::NoteOn { note, velocity, .. } => {
                    let n = (note as usize).min(127);
                    self.active_notes[n] = true;
                    self.sustained_notes[n] = false;
                    self.processor
                        .engine
                        .note_on(note as u32, note as f32, velocity);
                    if self.pitch_bend_semi.abs() > 1e-4 || (self.mod_wheel - 0.5).abs() > 1e-3 {
                        self.processor.engine.update_expression(
                            note as u32,
                            self.pitch_bend_semi,
                            self.mod_wheel,
                            velocity,
                        );
                    }
                }
                NoteEvent::NoteOff { note, .. } => {
                    let n = (note as usize).min(127);
                    self.active_notes[n] = false;
                    if self.sustain_down {
                        self.sustained_notes[n] = true;
                    } else {
                        self.processor.engine.note_off(note as u32);
                    }
                }
                NoteEvent::MidiPitchBend { value, .. } => {
                    // Standard +/- 2 semitone pitch bend
                    self.pitch_bend_semi = (value * 2.0 - 1.0) * 2.0;
                    for n in 0..128 {
                        if self.active_notes[n] || self.sustained_notes[n] {
                            self.processor.engine.update_expression(
                                n as u32,
                                self.pitch_bend_semi,
                                self.mod_wheel,
                                0.5,
                            );
                        }
                    }
                }
                NoteEvent::MidiCC { cc, value, .. } => {
                    if cc == 64 {
                        // Sustain pedal (CC64)
                        let down = value >= 0.5;
                        if self.sustain_down && !down {
                            for n in 0..128 {
                                if self.sustained_notes[n] {
                                    self.sustained_notes[n] = false;
                                    if !self.active_notes[n] {
                                        self.processor.engine.note_off(n as u32);
                                    }
                                }
                            }
                        }
                        self.sustain_down = down;
                    } else if cc == 1 {
                        // ModWheel (CC1) -> expressive slide_y
                        self.mod_wheel = value.clamp(0.0, 1.0);
                        for n in 0..128 {
                            if self.active_notes[n] || self.sustained_notes[n] {
                                self.processor.engine.update_expression(
                                    n as u32,
                                    self.pitch_bend_semi,
                                    self.mod_wheel,
                                    0.5,
                                );
                            }
                        }
                    }
                }
                NoteEvent::PolyPressure { note, pressure, .. } => {
                    self.processor
                        .engine
                        .update_expression(note as u32, self.pitch_bend_semi, self.mod_wheel, pressure);
                }
                NoteEvent::PolyTuning { note, tuning, .. } => {
                    self.processor
                        .engine
                        .update_expression(note as u32, tuning, self.mod_wheel, 0.5);
                }
                _ => {}
            }
        }

        let rev_mix = self.params.master_reverb_mix.value();
        self.processor.engine.set_master_reverb(rev_mix, 0.84, 0.34);
        let gain = self.params.master_gain.value();
        let num_samples = buffer.samples();
        let channels = buffer.as_slice();
        if channels.len() >= 2 {
            let (left, right) = channels.split_at_mut(1);
            self.processor.process_stereo(
                &mut left[0][..num_samples],
                &mut right[0][..num_samples],
                gain,
            );
        }
        ProcessStatus::Normal
    }
}

impl ClapPlugin for OpenSynthPlugin {
    const CLAP_ID: &'static str = "dev.opensynth.modular";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Open-source cross-platform modular synthesizer with universal knob CV routing");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for OpenSynthPlugin {
    const VST3_CLASS_ID: [u8; 16] = *b"OpenSynthModVst3";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

nih_export_clap!(OpenSynthPlugin);
nih_export_vst3!(OpenSynthPlugin);
