//! Analog Modulation & Processing modules (`#![no_std]`, zero heap allocations):
//! - SampleAndHold: Analog Noise + Clock/Trigger Sample & Hold + Analog Slew Limiter
//! - RingMod: Analog Diode Ring Modulator / AM with internal carrier fallback
//! - CombFilter: Resonant 16-bit (`i16`) pitch-trackable Comb / Flanger Filter (4 KB)
//! - AnalogPhaser: 6-stage Stereo All-Pass Analog Phaser with quadrature LFO

use core::f32::consts::{PI, TAU};

use crate::module::{DspModule, PortBuffers, ProcessContext};
use crate::port::{ParamDescriptor, ParamId, PortDescriptor, PortDirection, PortId, PortKind};

// ============================================================================
// 1. SampleAndHold (Analog Noise + S&H + Slew Limiter)
// ============================================================================

pub static SAMPLE_AND_HOLD_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "rate_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "slew_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "trig_in", kind: PortKind::Gate, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "sh_out", kind: PortKind::Cv, direction: PortDirection::Output },
    PortDescriptor { id: PortId(4), name: "noise_out", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static SAMPLE_AND_HOLD_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "rate_hz", min: 0.1, max: 40.0, default: 4.0, cv_input_port: PortId(0) },
    ParamDescriptor { id: ParamId(1), name: "slew", min: 0.0, max: 1.0, default: 0.15, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(2), name: "depth", min: 0.0, max: 2.0, default: 1.0, cv_input_port: PortId(0) },
    ParamDescriptor { id: ParamId(3), name: "noise_color", min: 0.0, max: 1.0, default: 0.35, cv_input_port: PortId(1) },
];

#[derive(Debug, Clone)]
pub struct SampleAndHold {
    phase: f32,
    rng: u32,
    held: f32,
    slewed: f32,
    pink_lp: f32,
    prev_trig: f32,
    pub rate_hz: f32,
    pub slew: f32,
    pub depth: f32,
    pub noise_color: f32,
}

impl Default for SampleAndHold {
    fn default() -> Self {
        Self {
            phase: 0.0,
            rng: 0xA511_E9B3,
            held: 0.0,
            slewed: 0.0,
            pink_lp: 0.0,
            prev_trig: 0.0,
            rate_hz: 4.0,
            slew: 0.15,
            depth: 1.0,
            noise_color: 0.35,
        }
    }
}

impl SampleAndHold {
    #[inline]
    fn next_white(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        ((x as f32) / (u32::MAX as f32)) * 2.0 - 1.0
    }
}

impl DspModule for SampleAndHold {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.rate_hz = value.clamp(0.1, 40.0),
            1 => self.slew = value.clamp(0.0, 1.0),
            2 => self.depth = value.clamp(0.0, 2.0),
            3 => self.noise_color = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.phase = 0.0;
        self.prev_trig = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let rate_cv = inputs.port(PortId(0));
        let slew_cv = inputs.port(PortId(1));
        let trig_in = inputs.port(PortId(2));

        for i in 0..len {
            let white = self.next_white();
            self.pink_lp += (white - self.pink_lp) * 0.09;
            let colored = white * (1.0 - self.noise_color) + (self.pink_lp * 2.4) * self.noise_color;

            let rate = (self.rate_hz * libm::powf(2.0, rate_cv[i].clamp(-3.0, 3.0))).clamp(0.05, 80.0);
            let trig_rising = trig_in[i] > 0.5 && self.prev_trig <= 0.5;
            self.prev_trig = trig_in[i];

            self.phase += rate / sr;
            if self.phase >= 1.0 || trig_rising {
                if self.phase >= 1.0 {
                    self.phase -= 1.0;
                }
                self.held = colored.clamp(-1.0, 1.0);
            }

            let slew = (self.slew + slew_cv[i]).clamp(0.0, 1.0);
            if slew <= 0.002 {
                self.slewed = self.held;
            } else {
                // Exponential analog RC slew limiter (~2 ms .. 350 ms)
                let tau_s = 0.002 + slew * slew * 0.35;
                let coeff = (1.0 / (tau_s * sr)).min(1.0);
                self.slewed += (self.held - self.slewed) * coeff;
            }

            outputs.port_mut(PortId(3))[i] = self.slewed * self.depth;
            outputs.port_mut(PortId(4))[i] = colored * 0.45;
        }
    }
}

// ============================================================================
// 2. RingMod (Analog Diode Ring Modulator / AM)
// ============================================================================

pub static RING_MOD_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "carrier_in", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "mod_in", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "freq_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "mix_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static RING_MOD_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "freq_hz", min: 20.0, max: 4000.0, default: 261.63, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "mix", min: 0.0, max: 1.0, default: 0.35, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(2), name: "diode_warmth", min: 0.0, max: 1.0, default: 0.30, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(3), name: "am_bias", min: 0.0, max: 1.0, default: 0.25, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(4), name: "keytrack", min: 0.0, max: 1.0, default: 0.50, cv_input_port: PortId(2) },
];

#[derive(Debug, Clone)]
pub struct RingMod {
    phase: f32,
    pub freq_hz: f32,
    pub mix: f32,
    pub diode_warmth: f32,
    pub am_bias: f32,
    pub keytrack: f32,
}

impl Default for RingMod {
    fn default() -> Self {
        Self {
            phase: 0.0,
            freq_hz: 261.63,
            mix: 0.35,
            diode_warmth: 0.30,
            am_bias: 0.25,
            keytrack: 0.50,
        }
    }
}

impl DspModule for RingMod {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.freq_hz = value.clamp(20.0, 4000.0),
            1 => self.mix = value.clamp(0.0, 1.0),
            2 => self.diode_warmth = value.clamp(0.0, 1.0),
            3 => self.am_bias = value.clamp(0.0, 1.0),
            4 => self.keytrack = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.phase = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let carrier = inputs.port(PortId(0));
        let mod_in = inputs.port(PortId(1));
        let freq_cv = inputs.port(PortId(2));
        let mix_cv = inputs.port(PortId(3));
        let out = outputs.port_mut(PortId(4));

        // Detect whether external modulator is patched (non-zero in block)
        let mut ext_active = false;
        for i in 0..len {
            if mod_in[i].abs() > 1e-6 {
                ext_active = true;
                break;
            }
        }

        // Harmonic keytrack anchored at C4 (261.6256 Hz) so freq_hz=261.63 tracks 1:1 with note pitch
        let kt_oct = ((ctx.expression.midi_note - 60.0) / 12.0) * self.keytrack;

        for i in 0..len {
            let hz = (self.freq_hz * libm::powf(2.0, (freq_cv[i] + kt_oct).clamp(-4.0, 4.0))).clamp(10.0, 12_000.0);
            let m = if ext_active {
                mod_in[i]
            } else {
                let s = libm::sinf(self.phase * TAU);
                self.phase += hz / sr;
                if self.phase >= 1.0 {
                    self.phase -= 1.0;
                }
                s
            };

            let c = carrier[i];
            // Balanced ring modulation blended with unipolar AM
            let mod_term = m * (1.0 - self.am_bias * 0.5) + self.am_bias * 0.5;
            let raw_ring = c * mod_term;
            // Subtle diode bridge warmth
            let wet = if self.diode_warmth > 0.01 {
                let drv = 1.0 + self.diode_warmth * 1.8;
                libm::tanhf(raw_ring * drv) / libm::tanhf(drv)
            } else {
                raw_ring
            };

            let mix = (self.mix + mix_cv[i]).clamp(0.0, 1.0);
            out[i] = c * (1.0 - mix) + wet * mix;
        }
    }
}

// ============================================================================
// 3. CombFilter (Resonant 16-bit Pitch-Trackable Comb / Flanger Filter, 4 KB)
// ============================================================================

pub static COMB_FILTER_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "freq_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "fb_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "audio_out", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static COMB_FILTER_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "freq_hz", min: 30.0, max: 2000.0, default: 220.0, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(1), name: "feedback", min: -0.94, max: 0.94, default: 0.68, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(2), name: "damping", min: 0.0, max: 1.0, default: 0.35, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(3), name: "mix", min: 0.0, max: 1.0, default: 0.65, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(4), name: "keytrack", min: 0.0, max: 1.0, default: 0.50, cv_input_port: PortId(1) },
];

const COMB_BUF_LEN: usize = 2048; // 4 KB in i16!
const COMB_SCALE: f32 = 16384.0;

#[derive(Debug, Clone)]
pub struct CombFilter {
    buf: [i16; COMB_BUF_LEN],
    write_idx: usize,
    lp_state: f32,
    out_lp: f32,
    pub freq_hz: f32,
    pub feedback: f32,
    pub damping: f32,
    pub mix: f32,
    pub keytrack: f32,
}

impl Default for CombFilter {
    fn default() -> Self {
        Self {
            buf: [0; COMB_BUF_LEN],
            write_idx: 0,
            lp_state: 0.0,
            out_lp: 0.0,
            freq_hz: 261.63,
            feedback: 0.65,
            damping: 0.50,
            mix: 0.50,
            keytrack: 1.0,
        }
    }
}

impl DspModule for CombFilter {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.freq_hz = value.clamp(30.0, 2000.0),
            1 => self.feedback = value.clamp(-0.94, 0.94),
            2 => self.damping = value.clamp(0.0, 1.0),
            3 => self.mix = value.clamp(0.0, 1.0),
            4 => self.keytrack = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.buf = [0; COMB_BUF_LEN];
        self.write_idx = 0;
        self.lp_state = 0.0;
        self.out_lp = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let ain = inputs.port(PortId(0));
        let freq_cv = inputs.port(PortId(1));
        let fb_cv = inputs.port(PortId(2));
        let out = outputs.port_mut(PortId(3));

        // Anchor keytrack=1.0 directly to played note pitch (with freq_hz/261.63 as harmonic multiplier)
        let note_hz = ctx.expression.effective_freq_hz();
        let tracked_base = note_hz * (self.freq_hz / 261.6256).clamp(0.25, 4.0);
        let base_hz = self.freq_hz * (1.0 - self.keytrack) + tracked_base * self.keytrack;
        let damp_coeff = (1.0 - self.damping * 0.85).clamp(0.06, 0.92);
        let out_smooth = (1.0 - self.damping * 0.45).clamp(0.35, 0.95);

        for i in 0..len {
            let hz = (base_hz * libm::powf(2.0, (freq_cv[i] * 2.0).clamp(-4.0, 4.0)))
                .clamp(25.0, 4000.0);
            let delay_samples = (sr / hz).clamp(4.0, (COMB_BUF_LEN - 2) as f32);

            let mut r = (self.write_idx as f32) - delay_samples;
            if r < 0.0 {
                r += COMB_BUF_LEN as f32;
            }
            let idx0 = (r as usize) % COMB_BUF_LEN;
            let idx1 = (idx0 + 1) % COMB_BUF_LEN;
            let frac = r - (r as usize as f32);
            let s0 = (self.buf[idx0] as f32) / COMB_SCALE;
            let s1 = (self.buf[idx1] as f32) / COMB_SCALE;
            let delayed = s0 * (1.0 - frac) + s1 * frac;

            self.lp_state += (delayed - self.lp_state) * damp_coeff;
            let fb = (self.feedback + fb_cv[i] * 0.4).clamp(-0.92, 0.92);
            let next_val = libm::tanhf(ain[i] + self.lp_state * fb);
            self.buf[self.write_idx] = (next_val.clamp(-1.9, 1.9) * COMB_SCALE) as i16;
            self.write_idx = (self.write_idx + 1) % COMB_BUF_LEN;

            // Warm woody 1-pole smoothing on the comb wet path to eliminate metallic 8-bit buzz
            self.out_lp += (self.lp_state - self.out_lp) * out_smooth;
            out[i] = ain[i] * (1.0 - self.mix) + self.out_lp * self.mix;
        }
    }
}

// ============================================================================
// 4. AnalogPhaser (6-Stage Stereo All-Pass Analog Phaser)
// ============================================================================

pub static ANALOG_PHASER_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in_l", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "rate_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "depth_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out_l", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(5), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static ANALOG_PHASER_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "rate_hz", min: 0.05, max: 6.0, default: 0.42, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "depth", min: 0.0, max: 1.0, default: 0.72, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(2), name: "feedback", min: -0.85, max: 0.85, default: 0.52, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(3), name: "center_hz", min: 150.0, max: 3500.0, default: 750.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(4), name: "mix", min: 0.0, max: 1.0, default: 0.55, cv_input_port: PortId(3) },
];

#[derive(Debug, Clone)]
pub struct AnalogPhaser {
    ap_l: [f32; 6],
    ap_r: [f32; 6],
    fb_l: f32,
    fb_r: f32,
    lfo_phase: f32,
    pub rate_hz: f32,
    pub depth: f32,
    pub feedback: f32,
    pub center_hz: f32,
    pub mix: f32,
}

impl Default for AnalogPhaser {
    fn default() -> Self {
        Self {
            ap_l: [0.0; 6],
            ap_r: [0.0; 6],
            fb_l: 0.0,
            fb_r: 0.0,
            lfo_phase: 0.0,
            rate_hz: 0.42,
            depth: 0.72,
            feedback: 0.52,
            center_hz: 750.0,
            mix: 0.55,
        }
    }
}

impl AnalogPhaser {
    #[inline]
    fn tick_allpass_chain(stages: &mut [f32; 6], x: f32, a: f32) -> f32 {
        let mut sig = x;
        for z in stages.iter_mut() {
            let y = -a * sig + *z;
            *z = sig + a * y;
            sig = y;
        }
        sig
    }
}

impl DspModule for AnalogPhaser {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.rate_hz = value.clamp(0.05, 6.0),
            1 => self.depth = value.clamp(0.0, 1.0),
            2 => self.feedback = value.clamp(-0.85, 0.85),
            3 => self.center_hz = value.clamp(150.0, 3500.0),
            4 => self.mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.ap_l = [0.0; 6];
        self.ap_r = [0.0; 6];
        self.fb_l = 0.0;
        self.fb_r = 0.0;
        self.lfo_phase = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let in_l = inputs.port(PortId(0));
        let in_r = inputs.port(PortId(1));
        let rate_cv = inputs.port(PortId(2));
        let depth_cv = inputs.port(PortId(3));

        for i in 0..len {
            let dry_l = in_l[i];
            let dry_r = if in_r[i] == 0.0 { dry_l } else { in_r[i] };

            let rate = (self.rate_hz + rate_cv[i] * 2.0).clamp(0.02, 10.0);
            let depth = (self.depth + depth_cv[i]).clamp(0.0, 1.0);

            // Quadrature stereo LFO (90 deg L/R offset for wide analog sweep)
            let lfo_l = libm::sinf(self.lfo_phase * TAU);
            let lfo_r = libm::cosf(self.lfo_phase * TAU);
            self.lfo_phase += rate / sr;
            if self.lfo_phase >= 1.0 {
                self.lfo_phase -= 1.0;
            }

            let freq_l = (self.center_hz * libm::powf(2.0, lfo_l * depth * 2.2)).clamp(80.0, sr * 0.35);
            let freq_r = (self.center_hz * libm::powf(2.0, lfo_r * depth * 2.2)).clamp(80.0, sr * 0.35);

            let t_l = libm::tanf(PI * freq_l / sr);
            let a_l = (1.0 - t_l) / (1.0 + t_l);
            let t_r = libm::tanf(PI * freq_r / sr);
            let a_r = (1.0 - t_r) / (1.0 + t_r);

            let wet_l = Self::tick_allpass_chain(&mut self.ap_l, dry_l + self.fb_l * self.feedback, a_l);
            let wet_r = Self::tick_allpass_chain(&mut self.ap_r, dry_r + self.fb_r * self.feedback, a_r);
            self.fb_l = libm::tanhf(wet_l);
            self.fb_r = libm::tanhf(wet_r);

            outputs.port_mut(PortId(4))[i] = dry_l * (1.0 - self.mix * 0.5) + wet_l * (self.mix * 0.65);
            outputs.port_mut(PortId(5))[i] = dry_r * (1.0 - self.mix * 0.5) + wet_r * (self.mix * 0.65);
        }
    }
}
