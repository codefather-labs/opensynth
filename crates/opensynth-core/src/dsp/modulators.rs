//! Modulators & Utilities:
//! - AdsrEnv: every stage knob (Attack, Decay, Sustain, Release) has a live CV input!
//! - Lfo: multi-wave with Rate & Depth CV inputs.
//! - AttenuverterMix: 2-input mixer + VCA modulation.
//! - ExpressiveInput: exposes MPE/MicroFreak X/Y/Z/Velocity/Gate as CV/Gate outputs.

use core::f32::consts::TAU;

use crate::module::{DspModule, PortBuffers, ProcessContext};
use crate::port::{ParamDescriptor, ParamId, PortDescriptor, PortDirection, PortId, PortKind};

// ============================================================================
// 1. AdsrEnv (Attack, Decay, Sustain, Release — ALL individually CV-modulatable!)
// ============================================================================

pub static ADSR_ENV_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "gate_in", kind: PortKind::Gate, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "attack_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "decay_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "sustain_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "release_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(5), name: "env_out", kind: PortKind::Cv, direction: PortDirection::Output },
];

pub static ADSR_ENV_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "attack_s", min: 0.001, max: 5.0, default: 0.015, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(1), name: "decay_s", min: 0.001, max: 5.0, default: 0.25, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(2), name: "sustain", min: 0.0, max: 1.0, default: 0.7, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(3), name: "release_s", min: 0.001, max: 8.0, default: 0.35, cv_input_port: PortId(4) },
    ParamDescriptor { id: ParamId(4), name: "curve", min: 0.0, max: 1.0, default: 0.55, cv_input_port: PortId(2) },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EnvStage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

#[derive(Debug, Clone)]
pub struct AdsrEnv {
    stage: EnvStage,
    level: f32,
    prev_gate: bool,
    pub attack_s: f32,
    pub decay_s: f32,
    pub sustain: f32,
    pub release_s: f32,
    pub curve: f32, // 0=Linear digital, 1=Snappy analog RC capacitor exponential curve
}

impl Default for AdsrEnv {
    fn default() -> Self {
        Self {
            stage: EnvStage::Idle,
            level: 0.0,
            prev_gate: false,
            attack_s: 0.015,
            decay_s: 0.25,
            sustain: 0.7,
            release_s: 0.35,
            curve: 0.55,
        }
    }
}

impl AdsrEnv {
    pub fn is_active(&self) -> bool {
        self.stage != EnvStage::Idle || self.level > 1e-4
    }

    /// Click-free soft retrigger: restarts Attack from the current envelope level instead of snapping to 0.0.
    pub fn retrigger_soft(&mut self) {
        self.stage = EnvStage::Attack;
        self.prev_gate = true;
    }
}

impl DspModule for AdsrEnv {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.attack_s = value.clamp(0.001, 5.0),
            1 => self.decay_s = value.clamp(0.001, 5.0),
            2 => self.sustain = value.clamp(0.0, 1.0),
            3 => self.release_s = value.clamp(0.001, 8.0),
            4 => self.curve = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.stage = EnvStage::Idle;
        self.level = 0.0;
        self.prev_gate = false;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let gate_in = inputs.port(PortId(0));
        let atk_cv = inputs.port(PortId(1));
        let dec_cv = inputs.port(PortId(2));
        let sus_cv = inputs.port(PortId(3));
        let rel_cv = inputs.port(PortId(4));
        let out = outputs.port_mut(PortId(5));

        for i in 0..len {
            let gate = gate_in[i] > 0.5 || ctx.expression.gate;
            if gate && !self.prev_gate {
                self.stage = EnvStage::Attack;
            } else if !gate && self.prev_gate {
                self.stage = EnvStage::Release;
            }
            self.prev_gate = gate;

            let atk = (self.attack_s + atk_cv[i] * 0.5).clamp(0.001, 8.0);
            let dec = (self.decay_s + dec_cv[i] * 0.5).clamp(0.001, 8.0);
            let sus = (self.sustain + sus_cv[i]).clamp(0.0, 1.0);
            let rel = (self.release_s + rel_cv[i] * 0.5).clamp(0.001, 10.0);

            match self.stage {
                EnvStage::Idle => self.level = 0.0,
                EnvStage::Attack => {
                    self.level += 1.0 / (atk * sr);
                    if self.level >= 1.0 {
                        self.level = 1.0;
                        self.stage = EnvStage::Decay;
                    }
                }
                EnvStage::Decay => {
                    // True analog RC exponential decay toward sustain
                    let coeff = 1.0 - libm::expf(-3.5 / (dec * sr));
                    let lin = (1.0 - sus) / (dec * sr);
                    let exp_step = (self.level - sus) * coeff;
                    self.level -= lin * (1.0 - self.curve) + exp_step * self.curve;
                    if self.level <= sus + 1e-4 {
                        self.level = sus;
                        self.stage = EnvStage::Sustain;
                    }
                }
                EnvStage::Sustain => {
                    self.level = sus;
                }
                EnvStage::Release => {
                    // True analog RC exponential release proportional to current level (never cuts short at low sustain!)
                    let coeff = 1.0 - libm::expf(-4.2 / (rel * sr));
                    let lin = 1.0 / (rel * sr);
                    let exp_step = self.level * coeff;
                    self.level -= lin * (1.0 - self.curve) + exp_step * self.curve;
                    if self.level <= 1e-4 {
                        self.level = 0.0;
                        self.stage = EnvStage::Idle;
                    }
                }
            }
            let vel_scale = 0.35 + 0.65 * ctx.expression.velocity.clamp(0.0, 1.0);
            out[i] = self.level * vel_scale;
        }
    }
}

// ============================================================================
// 2. Lfo (Sine / Tri / Saw / Square / S&H with Rate & Depth CV)
// ============================================================================

pub static LFO_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "rate_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "depth_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "cv_out", kind: PortKind::Cv, direction: PortDirection::Output },
];

pub static LFO_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "rate_hz", min: 0.05, max: 40.0, default: 2.5, cv_input_port: PortId(0) },
    ParamDescriptor { id: ParamId(1), name: "depth", min: 0.0, max: 1.0, default: 1.0, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(2), name: "waveform", min: 0.0, max: 4.0, default: 0.0, cv_input_port: PortId(1) },
];

#[derive(Debug, Clone)]
pub struct Lfo {
    phase: f32,
    sh_value: f32,
    rng: u32,
    pub rate_hz: f32,
    pub depth: f32,
    pub waveform: u8, // 0=Sine, 1=Tri, 2=Saw, 3=Square, 4=S&H
}

impl Default for Lfo {
    fn default() -> Self {
        Self {
            phase: 0.0,
            sh_value: 0.0,
            rng: 0x1234_5678,
            rate_hz: 2.5,
            depth: 1.0,
            waveform: 0,
        }
    }
}

impl DspModule for Lfo {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.rate_hz = value.clamp(0.05, 40.0),
            1 => self.depth = value.clamp(0.0, 1.0),
            2 => self.waveform = (value.clamp(0.0, 4.0) + 0.5) as u8,
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.phase = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let rate_cv = inputs.port(PortId(0));
        let depth_cv = inputs.port(PortId(1));
        let out = outputs.port_mut(PortId(2));

        for i in 0..len {
            let rate = (self.rate_hz * libm::powf(2.0, rate_cv[i].clamp(-4.0, 4.0))).clamp(0.02, 80.0);
            let depth = (self.depth + depth_cv[i]).clamp(0.0, 2.0);
            let val = match self.waveform {
                0 => libm::sinf(self.phase * TAU),
                1 => 1.0 - 4.0 * libm::fabsf(self.phase - 0.5),
                2 => 2.0 * self.phase - 1.0,
                3 => if self.phase < 0.5 { 1.0 } else { -1.0 },
                _ => self.sh_value,
            };
            out[i] = val * depth;

            self.phase += rate / sr;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
                // Deterministic xorshift32 for S&H
                let mut x = self.rng;
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                self.rng = x;
                self.sh_value = ((x as f32) / (u32::MAX as f32)) * 2.0 - 1.0;
            }
        }
    }
}

// ============================================================================
// 3. AttenuverterMix (2-input mixer + VCA amp modulation)
// ============================================================================

pub static ATTENUVERTER_MIX_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "in_a", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "in_b", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "vca_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "audio_out", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(4), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(5), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static ATTENUVERTER_MIX_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "gain_a", min: -2.0, max: 2.0, default: 1.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "gain_b", min: -2.0, max: 2.0, default: 0.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(2), name: "vca_bias", min: 0.0, max: 1.0, default: 0.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(3), name: "vca_sat", min: 0.0, max: 1.0, default: 0.25, cv_input_port: PortId(2) },
];

#[derive(Debug, Clone)]
pub struct AttenuverterMix {
    pub gain_a: f32,
    pub gain_b: f32,
    pub vca_bias: f32,
    pub vca_sat: f32, // Classic Minimoog CP3 / OTA mixer overdrive
}

impl Default for AttenuverterMix {
    fn default() -> Self {
        Self {
            gain_a: 1.0,
            gain_b: 0.0,
            vca_bias: 0.0,
            vca_sat: 0.25,
        }
    }
}

impl DspModule for AttenuverterMix {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.gain_a = value.clamp(-2.0, 2.0),
            1 => self.gain_b = value.clamp(-2.0, 2.0),
            2 => self.vca_bias = value.clamp(0.0, 1.0),
            3 => self.vca_sat = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {}

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let a = inputs.port(PortId(0));
        let b = inputs.port(PortId(1));
        let vca = inputs.port(PortId(2));
        let in_r = inputs.port(PortId(4));

        let mut has_r = false;
        for i in 0..len {
            if in_r[i] != 0.0 {
                has_r = true;
                break;
            }
        }

        let drv = 1.0 + self.vca_sat * 3.2;
        let norm = 1.0 / libm::tanhf(drv).max(0.2);
        let bias = self.vca_sat * 0.14;
        let bias_t = libm::tanhf(bias);

        for i in 0..len {
            let amp = (self.vca_bias + vca[i]).clamp(0.0, 2.0);
            let raw_l = (a[i] * self.gain_a + b[i] * self.gain_b) * amp;
            let yl = if self.vca_sat > 0.01 {
                (libm::tanhf(raw_l * drv + bias) - bias_t) * norm
            } else {
                raw_l
            };
            outputs.port_mut(PortId(3))[i] = yl;

            if has_r {
                let raw_r = (in_r[i] * self.gain_a + b[i] * self.gain_b) * amp;
                let yr = if self.vca_sat > 0.01 {
                    (libm::tanhf(raw_r * drv + bias) - bias_t) * norm
                } else {
                    raw_r
                };
                outputs.port_mut(PortId(5))[i] = yr;
            } else {
                outputs.port_mut(PortId(5))[i] = yl;
            }
        }
    }
}

// ============================================================================
// 4. ExpressiveInput (MPE / MicroFreak X, Y, Z, Velocity, Gate -> CV/Gate)
// ============================================================================

pub static EXPRESSIVE_INPUT_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "pitch_cv", kind: PortKind::Cv, direction: PortDirection::Output },
    PortDescriptor { id: PortId(1), name: "slide_y_cv", kind: PortKind::Cv, direction: PortDirection::Output },
    PortDescriptor { id: PortId(2), name: "pressure_z_cv", kind: PortKind::Cv, direction: PortDirection::Output },
    PortDescriptor { id: PortId(3), name: "velocity_cv", kind: PortKind::Cv, direction: PortDirection::Output },
    PortDescriptor { id: PortId(4), name: "gate_out", kind: PortKind::Gate, direction: PortDirection::Output },
];

pub static EXPRESSIVE_INPUT_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "glide_ms", min: 0.0, max: 500.0, default: 0.0, cv_input_port: PortId(0) },
];

#[derive(Debug, Clone, Default)]
pub struct ExpressiveInput {
    pub glide_ms: f32,
}

impl DspModule for ExpressiveInput {
    fn set_param(&mut self, param: ParamId, value: f32) {
        if param.0 == 0 {
            self.glide_ms = value.clamp(0.0, 500.0);
        }
    }
    fn reset(&mut self) {}

    fn process(&mut self, ctx: &ProcessContext, _inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let pitch = ctx.expression.pitch_cv_octaves();
        let slide = ctx.expression.slide_y;
        let pressure = ctx.expression.pressure_z;
        let vel = ctx.expression.velocity;
        let gate = if ctx.expression.gate { 1.0 } else { 0.0 };

        for i in 0..len {
            outputs.port_mut(PortId(0))[i] = pitch;
            outputs.port_mut(PortId(1))[i] = slide;
            outputs.port_mut(PortId(2))[i] = pressure;
            outputs.port_mut(PortId(3))[i] = vel;
            outputs.port_mut(PortId(4))[i] = gate;
        }
    }
}
