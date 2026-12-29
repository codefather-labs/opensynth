//! Polyphonic MPE voice allocator with const-generic tier sizing (`#![no_std]` & MCU-safe).

use crate::dsp::{MasterHallReverb, ModuleKind, SynthModule};
use crate::expression::VoiceExpression;
use crate::graph::{
    CompiledGraph, GraphCompiler, GraphError, GraphSpec, NodeDescriptor, MAX_BLOCK_SIZE, MAX_NODES,
};
use crate::module::{DspModule, GraphRunner, ProcessContext};
use crate::port::{NodeId, ParamId, PortId};
use crate::profile::EngineProfile;

pub const MAX_VOICES: usize = 64;

/// Patch template that can be cloned into every active voice.
#[derive(Debug, Clone)]
pub struct PatchBlueprint {
    pub spec: GraphSpec,
    pub kinds: [Option<ModuleKind>; MAX_NODES],
    pub params: [[f32; 8]; MAX_NODES],
    pub output_node: Option<NodeId>,
}

impl Default for PatchBlueprint {
    fn default() -> Self {
        Self::new()
    }
}

impl PatchBlueprint {
    pub const fn new() -> Self {
        Self {
            spec: GraphSpec::new(),
            kinds: [None; MAX_NODES],
            params: [[0.0; 8]; MAX_NODES],
            output_node: None,
        }
    }

    pub fn add_module(&mut self, id: NodeId, kind: ModuleKind) -> Result<usize, GraphError> {
        let idx = self.spec.node_count();
        self.spec.add_node(NodeDescriptor {
            id,
            ports: kind.ports(),
        })?;
        self.kinds[idx] = Some(kind);
        for p in kind.params() {
            if (p.id.0 as usize) < 8 {
                self.params[idx][p.id.0 as usize] = p.default;
            }
        }
        if kind == ModuleKind::OutputSink {
            self.output_node = Some(id);
        }
        Ok(idx)
    }

    pub fn set_param(&mut self, id: NodeId, param: ParamId, value: f32) -> Result<(), GraphError> {
        let idx = self
            .spec
            .find_node_index(id)
            .ok_or(GraphError::UnknownNode(id))?;
        if (param.0 as usize) < 8 {
            self.params[idx][param.0 as usize] = value;
        }
        Ok(())
    }

    pub fn add_cable(&mut self, cable: crate::graph::Cable) -> Result<(), GraphError> {
        self.spec.add_cable(cable)
    }
}

/// Lightweight per-voice state parameterized by max nodes per voice (`NODES`).
struct VoiceSlot<const NODES: usize> {
    active: bool,
    age: u64,
    tail_samples: usize,
    target_midi_note: f32,
    expression: VoiceExpression,
    modules: [Option<SynthModule>; NODES],
}

impl<const NODES: usize> VoiceSlot<NODES> {
    const fn empty() -> Self {
        Self {
            active: false,
            age: 0,
            tail_samples: 0,
            target_midi_note: 60.0,
            expression: VoiceExpression {
                note_id: 0,
                midi_note: 60.0,
                pitch_bend_semitones: 0.0,
                slide_y: 0.5,
                pressure_z: 0.0,
                velocity: 0.8,
                gate: false,
            },
            modules: [const { None }; NODES],
        }
    }

    fn load_blueprint(&mut self, bp: &PatchBlueprint, voice_idx: usize) {
        let n = bp.spec.node_count().min(NODES);
        for i in 0..NODES {
            if i < n {
                if let Some(kind) = bp.kinds[i] {
                    let mut m = kind.instantiate();
                    for p in kind.params() {
                        if (p.id.0 as usize) < 8 {
                            m.set_param(p.id, bp.params[i][p.id.0 as usize]);
                        }
                    }
                    match &mut m {
                        SynthModule::AnalogOsc(o) => o.seed_voice_phase(voice_idx),
                        SynthModule::WavetableOsc(o) => o.seed_voice_phase(voice_idx),
                        SynthModule::SupersawOsc(o) => o.seed_voice_phase(voice_idx),
                        SynthModule::FmOsc(o) => o.seed_voice_phase(voice_idx),
                        _ => {}
                    }
                    self.modules[i] = Some(m);
                } else {
                    self.modules[i] = None;
                }
            } else {
                self.modules[i] = None;
            }
        }
    }

    /// Click-free soft retrigger: restarts envelopes from current level (no snap-to-zero click),
    /// keeps free-running analog oscillator phases, filter continuity, and FX tails intact.
    fn retrigger_note(&mut self, node_count: usize) {
        let n = node_count.min(NODES);
        for i in 0..n {
            if let Some(m) = self.modules[i].as_mut() {
                match m {
                    SynthModule::AdsrEnv(env) => env.retrigger_soft(),
                    SynthModule::SampleAndHold(_) => m.reset(),
                    _ => {}
                }
            }
        }
    }

    fn set_param(&mut self, slot: usize, param: ParamId, value: f32) {
        if slot < NODES {
            if let Some(m) = self.modules[slot].as_mut() {
                m.set_param(param, value);
            }
        }
    }

    fn glide_ms(&self, node_count: usize) -> f32 {
        let n = node_count.min(NODES);
        for i in 0..n {
            if let Some(SynthModule::ExpressiveInput(inp)) = &self.modules[i] {
                return inp.glide_ms;
            }
        }
        0.0
    }

    fn has_active_envelope(&self, node_count: usize) -> bool {
        let n = node_count.min(NODES);
        let mut found_env = false;
        for i in 0..n {
            if let Some(SynthModule::AdsrEnv(env)) = &self.modules[i] {
                found_env = true;
                if env.is_active() {
                    return true;
                }
            }
        }
        if !found_env {
            self.expression.gate
        } else {
            false
        }
    }
}

struct OptionModuleAdapter<'a>(&'a mut Option<SynthModule>);

impl<'a> DspModule for OptionModuleAdapter<'a> {
    fn set_param(&mut self, param: ParamId, value: f32) {
        if let Some(m) = self.0.as_mut() {
            m.set_param(param, value);
        }
    }
    fn reset(&mut self) {
        if let Some(m) = self.0.as_mut() {
            m.reset();
        }
    }
    fn process(
        &mut self,
        ctx: &ProcessContext,
        inputs: &crate::module::PortBuffers,
        outputs: &mut crate::module::PortBuffers,
    ) {
        if let Some(m) = self.0.as_mut() {
            m.process(ctx, inputs, outputs);
        }
    }
}

/// Complete polyphonic synthesizer engine (`#![no_std]` compatible, const-generic capacity).
pub struct SynthEngine<const VOICES: usize = 16, const NODES: usize = 24> {
    profile: EngineProfile,
    compiled: Option<CompiledGraph>,
    output_slot: Option<usize>,
    voices: [VoiceSlot<NODES>; VOICES],
    runner: GraphRunner,
    master_reverb: MasterHallReverb,
    dc_x_l: f32,
    dc_y_l: f32,
    dc_x_r: f32,
    dc_y_r: f32,
    poly_norm: f32,
    age_counter: u64,
    last_midi_note: Option<f32>,
}

pub type McuSynthEngine = SynthEngine<6, 16>;
pub type MobileSynthEngine = SynthEngine<16, 24>;
pub type DesktopSynthEngine = SynthEngine<32, 32>;

impl<const VOICES: usize, const NODES: usize> SynthEngine<VOICES, NODES> {
    pub const fn new(profile: EngineProfile) -> Self {
        Self {
            profile,
            compiled: None,
            output_slot: None,
            voices: [const { VoiceSlot::empty() }; VOICES],
            runner: GraphRunner::new(),
            master_reverb: MasterHallReverb::new(),
            dc_x_l: 0.0,
            dc_y_l: 0.0,
            dc_x_r: 0.0,
            dc_y_r: 0.0,
            poly_norm: 0.72,
            age_counter: 0,
            last_midi_note: None,
        }
    }

    /// Heap-allocate and initialize `SynthEngine` in-place without placing it on the thread stack.
    #[cfg(feature = "std")]
    pub fn new_boxed(profile: EngineProfile) -> std::boxed::Box<Self> {
        let layout = std::alloc::Layout::new::<Self>();
        // SAFETY: layout is non-zero sized; every field is initialized before constructing Box.
        unsafe {
            let ptr = std::alloc::alloc_zeroed(layout) as *mut Self;
            if ptr.is_null() {
                std::alloc::handle_alloc_error(layout);
            }
            core::ptr::addr_of_mut!((*ptr).profile).write(profile);
            core::ptr::addr_of_mut!((*ptr).compiled).write(None);
            core::ptr::addr_of_mut!((*ptr).output_slot).write(None);
            core::ptr::addr_of_mut!((*ptr).age_counter).write(0);
            core::ptr::addr_of_mut!((*ptr).last_midi_note).write(None);
            core::ptr::addr_of_mut!((*ptr).poly_norm).write(0.72);
            let mr_ptr = core::ptr::addr_of_mut!((*ptr).master_reverb);
            core::ptr::addr_of_mut!((*mr_ptr).mix).write(0.0);
            core::ptr::addr_of_mut!((*mr_ptr).decay).write(0.84);
            core::ptr::addr_of_mut!((*mr_ptr).damping).write(0.35);
            core::ptr::addr_of_mut!((*mr_ptr).lfo_b).write(0.25);
            let voices_ptr = core::ptr::addr_of_mut!((*ptr).voices) as *mut VoiceSlot<NODES>;
            for i in 0..VOICES {
                let vp = voices_ptr.add(i);
                core::ptr::addr_of_mut!((*vp).active).write(false);
                core::ptr::addr_of_mut!((*vp).age).write(0);
                core::ptr::addr_of_mut!((*vp).tail_samples).write(0);
                core::ptr::addr_of_mut!((*vp).target_midi_note).write(60.0);
                core::ptr::addr_of_mut!((*vp).expression).write(VoiceExpression::default());
                let mods_ptr = core::ptr::addr_of_mut!((*vp).modules) as *mut Option<SynthModule>;
                for j in 0..NODES {
                    mods_ptr.add(j).write(None);
                }
            }
            std::boxed::Box::from_raw(ptr)
        }
    }

    pub fn profile(&self) -> EngineProfile {
        self.profile
    }

    pub fn set_profile(&mut self, profile: EngineProfile) {
        self.profile = profile;
        let max_v = self.effective_max_voices();
        for v in &mut self.voices[max_v..] {
            v.active = false;
            v.expression.gate = false;
        }
    }

    #[inline]
    pub fn effective_max_voices(&self) -> usize {
        self.profile.max_voices.min(VOICES)
    }

    pub fn set_master_reverb(&mut self, mix: f32, decay: f32, damping: f32) {
        self.master_reverb.set_params(mix, decay, damping);
    }

    pub fn load_patch(&mut self, bp: &PatchBlueprint) -> Result<(), GraphError> {
        if bp.spec.node_count() > NODES {
            return Err(GraphError::NodeCapacityExceeded);
        }
        let compiled = GraphCompiler::compile(&bp.spec, &self.profile)?;
        let out_slot = bp.output_node.and_then(|id| compiled.slot_for_node_id(id));
        let node_count = compiled.node_count();
        let max_v = self.effective_max_voices();
        for (vi, v) in self.voices[..max_v].iter_mut().enumerate() {
            // Preserve any currently held note (keyboard / MIDI / DAW piano roll / touch)
            // so switching presets immediately plays the new patch on the held note!
            let was_held = v.active && v.expression.gate;
            v.load_blueprint(bp, vi);
            if was_held {
                v.active = true;
                v.expression.gate = true;
                v.tail_samples = 0;
                v.retrigger_note(node_count);
            } else {
                v.active = false;
                v.expression.gate = false;
            }
        }
        self.compiled = Some(compiled);
        self.output_slot = out_slot;
        Ok(())
    }

    pub fn set_param(&mut self, node_id: NodeId, param: ParamId, value: f32) {
        let Some(compiled) = &self.compiled else { return };
        let Some(slot) = compiled.slot_for_node_id(node_id) else { return };
        let max_v = self.effective_max_voices();
        for v in &mut self.voices[..max_v] {
            v.set_param(slot, param, value);
        }
    }

    pub fn note_on(&mut self, note_id: u32, midi_note: f32, velocity: f32) {
        let max_v = self.effective_max_voices();
        if max_v == 0 {
            return;
        }
        let node_count = self.compiled.as_ref().map(|c| c.node_count()).unwrap_or(0);

        let mut target = None;
        for i in 0..max_v {
            if self.voices[i].active && self.voices[i].expression.note_id == note_id {
                target = Some(i);
                break;
            }
        }
        if target.is_none() {
            for i in 0..max_v {
                if !self.voices[i].active {
                    target = Some(i);
                    break;
                }
            }
        }
        let idx = target.unwrap_or_else(|| {
            let mut oldest = 0;
            for i in 1..max_v {
                if self.voices[i].age < self.voices[oldest].age {
                    oldest = i;
                }
            }
            oldest
        });

        self.age_counter = self.age_counter.wrapping_add(1);
        let prev_note = self.last_midi_note;
        self.last_midi_note = Some(midi_note);
        let v = &mut self.voices[idx];
        let glide = v.glide_ms(node_count);
        let start_note = if glide > 0.5 {
            prev_note.unwrap_or(midi_note)
        } else {
            midi_note
        };
        v.retrigger_note(node_count);
        v.active = true;
        v.tail_samples = 0;
        v.age = self.age_counter;
        v.target_midi_note = midi_note;
        v.expression = VoiceExpression {
            note_id,
            midi_note: start_note,
            pitch_bend_semitones: 0.0,
            slide_y: 0.5,
            pressure_z: velocity.clamp(0.0, 1.0),
            velocity: velocity.clamp(0.0, 1.0),
            gate: true,
        };
    }

    pub fn note_off(&mut self, note_id: u32) {
        let max_v = self.effective_max_voices();
        for v in &mut self.voices[..max_v] {
            if v.active && v.expression.note_id == note_id {
                v.expression.gate = false;
            }
        }
    }

    pub fn update_expression(
        &mut self,
        note_id: u32,
        pitch_bend_semitones: f32,
        slide_y: f32,
        pressure_z: f32,
    ) {
        let max_v = self.effective_max_voices();
        for v in &mut self.voices[..max_v] {
            if v.active && v.expression.note_id == note_id {
                v.expression.pitch_bend_semitones = pitch_bend_semitones;
                v.expression.slide_y = slide_y.clamp(0.0, 1.0);
                v.expression.pressure_z = pressure_z.clamp(0.0, 1.0);
            }
        }
    }

    pub fn active_voice_count(&self) -> usize {
        let max_v = self.effective_max_voices();
        let mut count = 0;
        for v in &self.voices[..max_v] {
            if v.active {
                count += 1;
            }
        }
        count
    }

    pub fn render_stereo(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let len = out_l.len().min(out_r.len()).min(MAX_BLOCK_SIZE);
        for i in 0..len {
            out_l[i] = 0.0;
            out_r[i] = 0.0;
        }
        let Some(compiled) = &self.compiled else { return };
        let Some(out_slot) = self.output_slot else { return };
        let node_count = compiled.node_count();
        let max_v = self.effective_max_voices();

        let mut active_now = 0usize;
        for v in &mut self.voices[..max_v] {
            if !v.active {
                continue;
            }
            active_now += 1;
            let glide = v.glide_ms(node_count);
            if glide > 0.5 && libm::fabsf(v.target_midi_note - v.expression.midi_note) > 1e-4 {
                let dt = (len as f32) / self.profile.sample_rate.max(1000.0);
                let tau = (glide * 0.001).max(0.0005);
                let alpha = 1.0 - libm::expf(-dt / tau);
                v.expression.midi_note += (v.target_midi_note - v.expression.midi_note) * alpha;
            } else {
                v.expression.midi_note = v.target_midi_note;
            }
            let ctx = ProcessContext {
                sample_rate: self.profile.sample_rate,
                block_size: len,
                oversampling: self.profile.oversampling,
                expression: v.expression,
            };

            let mut adapters: [OptionModuleAdapter<'_>; NODES] =
                v.modules.each_mut().map(OptionModuleAdapter);
            self.runner.render_block(compiled, &mut adapters, &ctx);

            let vl = self.runner.slot_output(out_slot, PortId(3));
            let vr = self.runner.slot_output(out_slot, PortId(4));
            let mut blk_peak = 0.0f32;
            for i in 0..len {
                out_l[i] += vl[i];
                out_r[i] += vr[i];
                blk_peak = blk_peak.max(vl[i].abs()).max(vr[i].abs());
            }

            if !v.expression.gate && !v.has_active_envelope(node_count) {
                // Keep voice alive for up to 1.2s while reverb/delay/chorus tail rings out cleanly
                let max_tail = (self.profile.sample_rate * 1.2) as usize;
                v.tail_samples = v.tail_samples.saturating_add(len);
                if blk_peak < 1e-4 || v.tail_samples >= max_tail {
                    v.active = false;
                }
            } else {
                v.tail_samples = 0;
            }
        }

        // Adaptive smoothed polyphony normalization:
        // - 1-voice mono bass/lead runs at full studio loudness (~0.72, no -8 dB penalty!)
        // - 6-12 voice chords scale smoothly down (~0.30..0.41) so reverb & ceiling stay 100% crackle-free
        let target_norm = 0.72 / libm::sqrtf((active_now.max(1) as f32).min(12.0));
        let sr = self.profile.sample_rate.max(1000.0);
        let dc_r = (1.0 - (core::f32::consts::TAU * 15.0 / sr)).clamp(0.95, 0.9995);
        for i in 0..len {
            let coeff = if target_norm < self.poly_norm { 0.025 } else { 0.0012 };
            self.poly_norm += (target_norm - self.poly_norm) * coeff;
            let raw_l = out_l[i] * self.poly_norm;
            let raw_r = out_r[i] * self.poly_norm;

            // 15 Hz Master Stereo DC Blocker (removes asymmetric saturation DC offset)
            let y_l = raw_l - self.dc_x_l + dc_r * self.dc_y_l;
            self.dc_x_l = raw_l;
            self.dc_y_l = y_l;
            let y_r = raw_r - self.dc_x_r + dc_r * self.dc_y_r;
            self.dc_x_r = raw_r;
            self.dc_y_r = y_r;

            out_l[i] = y_l;
            out_r[i] = y_r;
        }
        // Shared Master-Bus Vital/Dattorro 8-Line Modulated FDN Studio Hall Reverb
        self.master_reverb
            .process_stereo(self.profile.sample_rate, &mut out_l[..len], &mut out_r[..len]);
        for i in 0..len {
            let sl = out_l[i];
            let sr = out_r[i];
            let al = sl.abs();
            let ar = sr.abs();
            out_l[i] = if al <= 0.85 { sl } else { sl.signum() * (0.85 + 0.14 * libm::tanhf((al - 0.85) / 0.14)) };
            out_r[i] = if ar <= 0.85 { sr } else { sr.signum() * (0.85 + 0.14 * libm::tanhf((ar - 0.85) / 0.14)) };
        }
    }
}
