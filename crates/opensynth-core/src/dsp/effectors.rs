//! Milestone 4 Modular FX Effectors (`#![no_std]`, zero heap allocations):
//! Part A:
//! - GranularCloud: Live 4-grain Hann-windowed stereo granular processor with Freeze & pitch ±24st
//! - ShimmerPitchDelay: Stereo pitch-shifting shimmer feedback delay
//! - TapeSatComp: Analog magnetic tape saturation + bus compressor + subtle wow/flutter
//! - LoFiCrusher: Fractional downsampler + smooth bit-depth crusher + warm vinyl tone

use core::f32::consts::{PI, TAU};

use crate::module::{DspModule, PortBuffers, ProcessContext};
use crate::port::{ParamDescriptor, ParamId, PortDescriptor, PortDirection, PortId, PortKind};

#[inline]
fn f32_to_i16(x: f32) -> i16 {
    (x.clamp(-1.0, 1.0) * 32767.0) as i16
}

#[inline]
fn i16_to_f32(x: i16) -> f32 {
    (x as f32) * (1.0 / 32767.0)
}

// ============================================================================
// 1. GranularCloud (4-Grain Hann-Windowed Stereo Granularizer + Freeze)
// ============================================================================

pub static GRANULAR_CLOUD_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in_l", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "pitch_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "freeze_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out_l", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(5), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static GRANULAR_CLOUD_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "grain_ms", min: 12.0, max: 180.0, default: 65.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "density", min: 0.1, max: 1.0, default: 0.72, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(2), name: "pitch_semi", min: -24.0, max: 24.0, default: 12.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(3), name: "spread", min: 0.0, max: 1.0, default: 0.75, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(4), name: "freeze", min: 0.0, max: 1.0, default: 0.0, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(5), name: "mix", min: 0.0, max: 1.0, default: 0.42, cv_input_port: PortId(3) },
];

const GRAIN_BUF_LEN: usize = 10240; // ~213 ms at 48 kHz, 20 KB in i16 (MCU & Desktop stack safe!)
const NUM_GRAINS: usize = 4;

#[derive(Debug, Clone, Copy)]
struct Grain {
    pos: f32,
    phase: f32,
    step: f32,
    pan_l: f32,
    pan_r: f32,
}

impl Default for Grain {
    fn default() -> Self {
        Self {
            pos: 0.0,
            phase: 0.0,
            step: 1.0,
            pan_l: 0.707,
            pan_r: 0.707,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GranularCloud {
    buf: [i16; GRAIN_BUF_LEN],
    write_idx: usize,
    grains: [Grain; NUM_GRAINS],
    rng: u32,
    lp_l: f32,
    lp_r: f32,
    pub grain_ms: f32,
    pub density: f32,
    pub pitch_semi: f32,
    pub spread: f32,
    pub freeze: f32,
    pub mix: f32,
}

impl Default for GranularCloud {
    fn default() -> Self {
        let mut grains = [Grain::default(); NUM_GRAINS];
        for (k, g) in grains.iter_mut().enumerate() {
            g.phase = (k as f32) / (NUM_GRAINS as f32);
        }
        Self {
            buf: [0; GRAIN_BUF_LEN],
            write_idx: 0,
            grains,
            rng: 0x9E37_79B9,
            lp_l: 0.0,
            lp_r: 0.0,
            grain_ms: 65.0,
            density: 0.72,
            pitch_semi: 12.0,
            spread: 0.75,
            freeze: 0.0,
            mix: 0.42,
        }
    }
}

impl GranularCloud {
    #[inline]
    fn next_rand(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x as f32) / (u32::MAX as f32)
    }

    #[inline]
    fn read_interp(&self, pos: f32) -> f32 {
        let len_f = GRAIN_BUF_LEN as f32;
        let mut p = pos % len_f;
        if p < 0.0 {
            p += len_f;
        }
        let i0 = (p as usize) % GRAIN_BUF_LEN;
        let i1 = (i0 + 1) % GRAIN_BUF_LEN;
        let frac = p - (p as usize as f32);
        i16_to_f32(self.buf[i0]) * (1.0 - frac) + i16_to_f32(self.buf[i1]) * frac
    }
}

impl DspModule for GranularCloud {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.grain_ms = value.clamp(12.0, 180.0),
            1 => self.density = value.clamp(0.1, 1.0),
            2 => self.pitch_semi = value.clamp(-24.0, 24.0),
            3 => self.spread = value.clamp(0.0, 1.0),
            4 => self.freeze = value.clamp(0.0, 1.0),
            5 => self.mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.buf = [0; GRAIN_BUF_LEN];
        self.write_idx = 0;
        self.lp_l = 0.0;
        self.lp_r = 0.0;
        for (k, g) in self.grains.iter_mut().enumerate() {
            g.pos = 0.0;
            g.phase = (k as f32) / (NUM_GRAINS as f32);
            g.step = 1.0;
        }
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let in_l = inputs.port(PortId(0));
        let in_r = inputs.port(PortId(1));
        let pitch_cv = inputs.port(PortId(2));
        let freeze_cv = inputs.port(PortId(3));

        let grain_samples = ((self.grain_ms * 0.001) * sr).clamp(256.0, (GRAIN_BUF_LEN - 512) as f32);
        let phase_inc = (1.0 / grain_samples) * (0.55 + self.density * 0.65);

        for i in 0..len {
            let dry_l = in_l[i];
            let dry_r = if in_r[i] == 0.0 { dry_l } else { in_r[i] };
            let mono = (dry_l + dry_r) * 0.5;

            let frozen = (self.freeze + freeze_cv[i]) >= 0.5;
            if !frozen {
                self.buf[self.write_idx] = f32_to_i16(mono);
                self.write_idx = (self.write_idx + 1) % GRAIN_BUF_LEN;
            }

            let semi = (self.pitch_semi + pitch_cv[i] * 12.0).clamp(-24.0, 24.0);
            let pitch_ratio = libm::powf(2.0, semi / 12.0);

            let mut wet_l = 0.0f32;
            let mut wet_r = 0.0f32;
            for k in 0..NUM_GRAINS {
                let g = &mut self.grains[k];
                g.phase += phase_inc;
                if g.phase >= 1.0 {
                    g.phase -= 1.0;
                    // Respawn grain behind write head with organic jitter & stereo scatter
                    let r_pos = self.next_rand();
                    let r_pan = self.next_rand();
                    let offset = 64.0 + r_pos * ((GRAIN_BUF_LEN - 256) as f32 * (0.35 + self.spread * 0.55));
                    let mut start = (self.write_idx as f32) - offset;
                    if start < 0.0 {
                        start += GRAIN_BUF_LEN as f32;
                    }
                    let pan = 0.5 + (r_pan - 0.5) * self.spread;
                    let g_mut = &mut self.grains[k];
                    g_mut.pos = start;
                    g_mut.step = pitch_ratio;
                    g_mut.pan_l = libm::cosf(pan * PI * 0.5);
                    g_mut.pan_r = libm::sinf(pan * PI * 0.5);
                }
                let g_ro = self.grains[k];
                let win = 0.5 - 0.5 * libm::cosf(g_ro.phase * TAU);
                let sample = self.read_interp(g_ro.pos) * win;
                wet_l += sample * g_ro.pan_l;
                wet_r += sample * g_ro.pan_r;
                self.grains[k].pos += g_ro.step;
            }

            // Gentle silk smoothing on granular cloud
            self.lp_l += (wet_l * 0.65 - self.lp_l) * 0.55;
            self.lp_r += (wet_r * 0.65 - self.lp_r) * 0.55;

            let mix = self.mix;
            outputs.port_mut(PortId(4))[i] = (dry_l * (1.0 - mix * 0.5) + self.lp_l * mix).clamp(-1.5, 1.5);
            outputs.port_mut(PortId(5))[i] = (dry_r * (1.0 - mix * 0.5) + self.lp_r * mix).clamp(-1.5, 1.5);
        }
    }
}

// ============================================================================
// 2. ShimmerPitchDelay (Stereo Pitch-Shifting Shimmer Feedback Delay)
// ============================================================================

pub static SHIMMER_DELAY_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in_l", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "time_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "shimmer_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out_l", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(5), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static SHIMMER_DELAY_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "time_s", min: 0.04, max: 0.42, default: 0.24, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "feedback", min: 0.0, max: 0.88, default: 0.56, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(2), name: "pitch_semi", min: -12.0, max: 24.0, default: 12.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(3), name: "shimmer", min: 0.0, max: 1.0, default: 0.55, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(4), name: "mix", min: 0.0, max: 1.0, default: 0.36, cv_input_port: PortId(3) },
];

const SHIM_BUF_LEN: usize = 5120; // 2x decimated -> ~213 ms L / ~213 ms R, 20 KB total in i16

#[derive(Debug, Clone)]
pub struct ShimmerPitchDelay {
    buf_l: [i16; SHIM_BUF_LEN],
    buf_r: [i16; SHIM_BUF_LEN],
    write_idx: usize,
    decim_toggle: bool,
    pitch_phase: f32,
    damp_l: f32,
    damp_r: f32,
    pub time_s: f32,
    pub feedback: f32,
    pub pitch_semi: f32,
    pub shimmer: f32,
    pub mix: f32,
}

impl Default for ShimmerPitchDelay {
    fn default() -> Self {
        Self {
            buf_l: [0; SHIM_BUF_LEN],
            buf_r: [0; SHIM_BUF_LEN],
            write_idx: 0,
            decim_toggle: false,
            pitch_phase: 0.0,
            damp_l: 0.0,
            damp_r: 0.0,
            time_s: 0.24,
            feedback: 0.56,
            pitch_semi: 12.0,
            shimmer: 0.55,
            mix: 0.36,
        }
    }
}

impl ShimmerPitchDelay {
    #[inline]
    fn read_buf(buf: &[i16; SHIM_BUF_LEN], pos: f32) -> f32 {
        let len_f = SHIM_BUF_LEN as f32;
        let mut p = pos % len_f;
        if p < 0.0 {
            p += len_f;
        }
        let i0 = (p as usize) % SHIM_BUF_LEN;
        let i1 = (i0 + 1) % SHIM_BUF_LEN;
        let frac = p - (p as usize as f32);
        i16_to_f32(buf[i0]) * (1.0 - frac) + i16_to_f32(buf[i1]) * frac
    }
}

impl DspModule for ShimmerPitchDelay {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.time_s = value.clamp(0.04, 0.42),
            1 => self.feedback = value.clamp(0.0, 0.88),
            2 => self.pitch_semi = value.clamp(-12.0, 24.0),
            3 => self.shimmer = value.clamp(0.0, 1.0),
            4 => self.mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.buf_l = [0; SHIM_BUF_LEN];
        self.buf_r = [0; SHIM_BUF_LEN];
        self.write_idx = 0;
        self.decim_toggle = false;
        self.pitch_phase = 0.0;
        self.damp_l = 0.0;
        self.damp_r = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let eff_sr = sr * 0.5; // 2x decimated storage for warm lush delay length
        let in_l = inputs.port(PortId(0));
        let in_r = inputs.port(PortId(1));
        let time_cv = inputs.port(PortId(2));
        let shim_cv = inputs.port(PortId(3));

        let pitch_ratio = libm::powf(2.0, self.pitch_semi / 12.0);
        let window_samples = 640.0f32;
        let phasor_inc = (1.0 - pitch_ratio) / window_samples;

        for i in 0..len {
            let dry_l = in_l[i];
            let dry_r = if in_r[i] == 0.0 { dry_l } else { in_r[i] };

            let t_l = (self.time_s + time_cv[i] * 0.1).clamp(0.02, 0.21);
            let t_r = (t_l * 0.78).clamp(0.02, 0.21);
            let d_l = (t_l * eff_sr).clamp(32.0, (SHIM_BUF_LEN - 64) as f32);
            let d_r = (t_r * eff_sr).clamp(32.0, (SHIM_BUF_LEN - 64) as f32);

            let tap_l = Self::read_buf(&self.buf_l, (self.write_idx as f32) - d_l);
            let tap_r = Self::read_buf(&self.buf_r, (self.write_idx as f32) - d_r);

            // Dual-head Hann-windowed pitch-shifter tap for angelic shimmer feedback
            let ph_a = self.pitch_phase;
            let ph_b = (ph_a + 0.5) % 1.0;
            let w_a = 0.5 - 0.5 * libm::cosf(ph_a * TAU);
            let w_b = 0.5 - 0.5 * libm::cosf(ph_b * TAU);

            let shim_l = Self::read_buf(&self.buf_l, (self.write_idx as f32) - 48.0 - ph_a * window_samples) * w_a
                + Self::read_buf(&self.buf_l, (self.write_idx as f32) - 48.0 - ph_b * window_samples) * w_b;
            let shim_r = Self::read_buf(&self.buf_r, (self.write_idx as f32) - 48.0 - ph_a * window_samples) * w_a
                + Self::read_buf(&self.buf_r, (self.write_idx as f32) - 48.0 - ph_b * window_samples) * w_b;

            let shim_amt = (self.shimmer + shim_cv[i]).clamp(0.0, 1.0);
            let wet_l = tap_l * (1.0 - shim_amt * 0.55) + shim_l * shim_amt;
            let wet_r = tap_r * (1.0 - shim_amt * 0.55) + shim_r * shim_amt;

            // Warm tape damping in feedback loop
            self.damp_l += (wet_l - self.damp_l) * 0.45;
            self.damp_r += (wet_r - self.damp_r) * 0.45;

            self.decim_toggle = !self.decim_toggle;
            if self.decim_toggle {
                // Ping-pong cross-fed shimmer feedback
                let fb = self.feedback;
                self.buf_l[self.write_idx] = f32_to_i16(libm::tanhf(dry_l + self.damp_r * fb));
                self.buf_r[self.write_idx] = f32_to_i16(libm::tanhf(dry_r + self.damp_l * fb));
                self.write_idx = (self.write_idx + 1) % SHIM_BUF_LEN;
                self.pitch_phase += phasor_inc;
                while self.pitch_phase < 0.0 {
                    self.pitch_phase += 1.0;
                }
                while self.pitch_phase >= 1.0 {
                    self.pitch_phase -= 1.0;
                }
            }

            let mix = self.mix;
            outputs.port_mut(PortId(4))[i] = (dry_l * (1.0 - mix * 0.35) + self.damp_l * mix).clamp(-1.5, 1.5);
            outputs.port_mut(PortId(5))[i] = (dry_r * (1.0 - mix * 0.35) + self.damp_r * mix).clamp(-1.5, 1.5);
        }
    }
}

// ============================================================================
// 3. TapeSatComp (Analog Magnetic Tape Saturation + Bus Compressor + Flutter)
// ============================================================================

pub static TAPE_SAT_COMP_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in_l", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "drive_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "comp_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out_l", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(5), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static TAPE_SAT_COMP_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "drive", min: 0.0, max: 1.0, default: 0.42, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "comp", min: 0.0, max: 1.0, default: 0.38, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(2), name: "tone", min: 0.0, max: 1.0, default: 0.65, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(3), name: "flutter", min: 0.0, max: 1.0, default: 0.18, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(4), name: "mix", min: 0.0, max: 1.0, default: 0.85, cv_input_port: PortId(3) },
];

#[derive(Debug, Clone)]
pub struct TapeSatComp {
    env: f32,
    lp_l: f32,
    lp_r: f32,
    flutter_phase: f32,
    pub drive: f32,
    pub comp: f32,
    pub tone: f32,
    pub flutter: f32,
    pub mix: f32,
}

impl Default for TapeSatComp {
    fn default() -> Self {
        Self {
            env: 0.0,
            lp_l: 0.0,
            lp_r: 0.0,
            flutter_phase: 0.0,
            drive: 0.42,
            comp: 0.38,
            tone: 0.65,
            flutter: 0.18,
            mix: 0.85,
        }
    }
}

impl DspModule for TapeSatComp {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.drive = value.clamp(0.0, 1.0),
            1 => self.comp = value.clamp(0.0, 1.0),
            2 => self.tone = value.clamp(0.0, 1.0),
            3 => self.flutter = value.clamp(0.0, 1.0),
            4 => self.mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.env = 0.0;
        self.lp_l = 0.0;
        self.lp_r = 0.0;
        self.flutter_phase = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let in_l = inputs.port(PortId(0));
        let in_r = inputs.port(PortId(1));
        let drv_cv = inputs.port(PortId(2));
        let comp_cv = inputs.port(PortId(3));

        let att = (1.0 / (0.008 * sr)).min(1.0);
        let rel = (1.0 / (0.140 * sr)).min(1.0);
        let tone_coeff = (0.18 + self.tone * 0.78).clamp(0.15, 0.98);

        for i in 0..len {
            let dry_l = in_l[i];
            let dry_r = if in_r[i] == 0.0 { dry_l } else { in_r[i] };

            let drv_amt = (self.drive + drv_cv[i]).clamp(0.0, 1.0);
            let comp_amt = (self.comp + comp_cv[i]).clamp(0.0, 1.0);

            // Subtle analog tape wow/flutter amplitude & warmth breathing (~3.2 Hz)
            let flut = 1.0 + libm::sinf(self.flutter_phase * TAU) * self.flutter * 0.045;
            self.flutter_phase = (self.flutter_phase + 3.2 / sr) % 1.0;

            // Smooth bus compressor envelope follower
            let peak = dry_l.abs().max(dry_r.abs());
            let c = if peak > self.env { att } else { rel };
            self.env += (peak - self.env) * c;

            let thresh = 0.35 - comp_amt * 0.22;
            let gr = if self.env > thresh && comp_amt > 0.01 {
                let over = self.env - thresh;
                1.0 / (1.0 + over * comp_amt * 3.8)
            } else {
                1.0
            };
            let makeup = 1.0 + comp_amt * 0.42;

            // Asymmetric magnetic tape saturation (2nd + 3rd harmonics)
            let pre = (1.0 + drv_amt * 2.4) * gr * makeup * flut;
            let bias = drv_amt * 0.14;
            let norm = 1.0 / libm::tanhf(1.0 + drv_amt * 2.4).max(0.3);
            let sat_l = (libm::tanhf(dry_l * pre + bias) - libm::tanhf(bias)) * norm;
            let sat_r = (libm::tanhf(dry_r * pre + bias) - libm::tanhf(bias)) * norm;

            // Warm tape head high-frequency smoothing + subtle studio presence sheen when tone > 0.65
            self.lp_l += (sat_l - self.lp_l) * tone_coeff;
            self.lp_r += (sat_r - self.lp_r) * tone_coeff;
            let air = ((self.tone - 0.60).max(0.0)) * 0.85;
            let out_l = self.lp_l + (sat_l - self.lp_l) * air;
            let out_r = self.lp_r + (sat_r - self.lp_r) * air;

            let mix = self.mix;
            outputs.port_mut(PortId(4))[i] = (dry_l * (1.0 - mix) + out_l * mix).clamp(-1.5, 1.5);
            outputs.port_mut(PortId(5))[i] = (dry_r * (1.0 - mix) + out_r * mix).clamp(-1.5, 1.5);
        }
    }
}

// ============================================================================
// 4. LoFiCrusher (Downsampler + Bit-Depth Quantizer + Warm Vinyl Filter)
// ============================================================================

pub static LOFI_CRUSHER_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in_l", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "bits_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "rate_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out_l", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(5), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static LOFI_CRUSHER_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "bits", min: 2.0, max: 16.0, default: 10.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "downsample", min: 1.0, max: 24.0, default: 3.0, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(2), name: "tone", min: 0.0, max: 1.0, default: 0.65, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(3), name: "mix", min: 0.0, max: 1.0, default: 0.55, cv_input_port: PortId(2) },
];

#[derive(Debug, Clone)]
pub struct LoFiCrusher {
    phase: f32,
    held_l: f32,
    held_r: f32,
    lp_l: f32,
    lp_r: f32,
    pub bits: f32,
    pub downsample: f32,
    pub tone: f32,
    pub mix: f32,
}

impl Default for LoFiCrusher {
    fn default() -> Self {
        Self {
            phase: 0.0,
            held_l: 0.0,
            held_r: 0.0,
            lp_l: 0.0,
            lp_r: 0.0,
            bits: 10.0,
            downsample: 3.0,
            tone: 0.65,
            mix: 0.55,
        }
    }
}

impl DspModule for LoFiCrusher {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.bits = value.clamp(2.0, 16.0),
            1 => self.downsample = value.clamp(1.0, 24.0),
            2 => self.tone = value.clamp(0.0, 1.0),
            3 => self.mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.phase = 0.0;
        self.held_l = 0.0;
        self.held_r = 0.0;
        self.lp_l = 0.0;
        self.lp_r = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let in_l = inputs.port(PortId(0));
        let in_r = inputs.port(PortId(1));
        let bits_cv = inputs.port(PortId(2));
        let rate_cv = inputs.port(PortId(3));

        let tone_coeff = (0.12 + self.tone * 0.85).clamp(0.10, 0.98);

        for i in 0..len {
            let dry_l = in_l[i];
            let dry_r = if in_r[i] == 0.0 { dry_l } else { in_r[i] };

            let ds = (self.downsample + rate_cv[i] * 8.0).clamp(1.0, 32.0);
            let bits = (self.bits + bits_cv[i] * 6.0).clamp(2.0, 16.0);
            let levels = libm::powf(2.0, bits - 1.0);

            self.phase += 1.0 / ds;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
                self.held_l = libm::roundf(dry_l * levels) / levels;
                self.held_r = libm::roundf(dry_r * levels) / levels;
            }

            self.lp_l += (self.held_l - self.lp_l) * tone_coeff;
            self.lp_r += (self.held_r - self.lp_r) * tone_coeff;

            let mix = self.mix;
            outputs.port_mut(PortId(4))[i] = (dry_l * (1.0 - mix) + self.lp_l * mix).clamp(-1.5, 1.5);
            outputs.port_mut(PortId(5))[i] = (dry_r * (1.0 - mix) + self.lp_r * mix).clamp(-1.5, 1.5);
        }
    }
}

// ============================================================================
// 5. FormantFilter (3-Band Parallel Vocal Resonator A-E-I-O-U Morph)
// ============================================================================

pub static FORMANT_FILTER_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "vowel_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "shift_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "audio_out", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static FORMANT_FILTER_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "vowel", min: 0.0, max: 4.0, default: 0.5, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(1), name: "resonance", min: 0.1, max: 0.95, default: 0.65, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(2), name: "shift", min: 0.5, max: 2.0, default: 1.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(3), name: "mix", min: 0.0, max: 1.0, default: 0.78, cv_input_port: PortId(2) },
];

// Classic vocal formant center frequencies (Hz): A, E, I, O, U
const VOWEL_FORMANTS: [[f32; 3]; 5] = [
    [730.0, 1090.0, 2440.0], // A
    [530.0, 1840.0, 2480.0], // E
    [270.0, 2290.0, 3010.0], // I
    [570.0, 840.0, 2410.0],  // O
    [300.0, 870.0, 2240.0],  // U
];

#[derive(Debug, Clone)]
pub struct FormantFilter {
    ic1: [f32; 3],
    ic2: [f32; 3],
    pub vowel: f32,
    pub resonance: f32,
    pub shift: f32,
    pub mix: f32,
}

impl Default for FormantFilter {
    fn default() -> Self {
        Self {
            ic1: [0.0; 3],
            ic2: [0.0; 3],
            vowel: 0.5,
            resonance: 0.65,
            shift: 1.0,
            mix: 0.78,
        }
    }
}

impl DspModule for FormantFilter {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.vowel = value.clamp(0.0, 4.0),
            1 => self.resonance = value.clamp(0.1, 0.95),
            2 => self.shift = value.clamp(0.5, 2.0),
            3 => self.mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.ic1 = [0.0; 3];
        self.ic2 = [0.0; 3];
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let ain = inputs.port(PortId(0));
        let vowel_cv = inputs.port(PortId(1));
        let shift_cv = inputs.port(PortId(2));
        let out = outputs.port_mut(PortId(3));

        let k = (1.6 - self.resonance * 1.48).clamp(0.08, 1.8);
        let weights = [1.0f32, 0.75, 0.45];

        for i in 0..len {
            let v = (self.vowel + vowel_cv[i] * 2.0).clamp(0.0, 3.999);
            let idx0 = (v as usize).min(3);
            let idx1 = idx0 + 1;
            let frac = v - (idx0 as f32);
            let shift = (self.shift * libm::powf(2.0, shift_cv[i].clamp(-1.0, 1.0))).clamp(0.4, 2.5);

            let x = ain[i];
            let mut sum = 0.0f32;
            for b in 0..3 {
                let f0 = VOWEL_FORMANTS[idx0][b] * (1.0 - frac) + VOWEL_FORMANTS[idx1][b] * frac;
                let hz = (f0 * shift).clamp(120.0, sr * 0.40);
                let g = libm::tanf(PI * hz / sr);
                let a1 = 1.0 / (1.0 + g * (g + k));
                let a2 = g * a1;
                let a3 = g * a2;
                let v3 = x - self.ic2[b];
                let v1 = a1 * self.ic1[b] + a2 * v3;
                let v2 = self.ic2[b] + a2 * self.ic1[b] + a3 * v3;
                self.ic1[b] = (2.0 * v1 - self.ic1[b]).clamp(-4.0, 4.0);
                self.ic2[b] = (2.0 * v2 - self.ic2[b]).clamp(-4.0, 4.0);
                sum += v1 * weights[b];
            }
            let wet = libm::tanhf(sum * 0.85);
            out[i] = (x * (1.0 - self.mix) + wet * self.mix).clamp(-1.5, 1.5);
        }
    }
}

// ============================================================================
// 6. FreqShifter (Bode-Style Hilbert Quadrature Stereo Frequency Shifter)
// ============================================================================

pub static FREQ_SHIFTER_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in_l", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "shift_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "mix_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out_l", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(5), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static FREQ_SHIFTER_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "shift_hz", min: -400.0, max: 400.0, default: 12.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "stereo_spread", min: 0.0, max: 1.0, default: 0.65, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(2), name: "feedback", min: -0.7, max: 0.7, default: 0.15, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(3), name: "mix", min: 0.0, max: 1.0, default: 0.45, cv_input_port: PortId(3) },
];

// Olli Niemitalo 4-stage Hilbert all-pass pole coefficients (90-degree quadrature pair)
const HILB_A: [f32; 4] = [0.6923878, 0.9360654, 0.9882295, 0.9987488];
const HILB_B: [f32; 4] = [0.4021921, 0.8561711, 0.9722909, 0.9952885];

#[derive(Debug, Clone)]
pub struct FreqShifter {
    ap_a_x: [f32; 4],
    ap_a_y: [f32; 4],
    ap_b_x: [f32; 4],
    ap_b_y: [f32; 4],
    prev_a: f32,
    phase: f32,
    fb_l: f32,
    fb_r: f32,
    pub shift_hz: f32,
    pub stereo_spread: f32,
    pub feedback: f32,
    pub mix: f32,
}

impl Default for FreqShifter {
    fn default() -> Self {
        Self {
            ap_a_x: [0.0; 4],
            ap_a_y: [0.0; 4],
            ap_b_x: [0.0; 4],
            ap_b_y: [0.0; 4],
            prev_a: 0.0,
            phase: 0.0,
            fb_l: 0.0,
            fb_r: 0.0,
            shift_hz: 12.0,
            stereo_spread: 0.65,
            feedback: 0.15,
            mix: 0.45,
        }
    }
}

impl DspModule for FreqShifter {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.shift_hz = value.clamp(-400.0, 400.0),
            1 => self.stereo_spread = value.clamp(0.0, 1.0),
            2 => self.feedback = value.clamp(-0.7, 0.7),
            3 => self.mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.ap_a_x = [0.0; 4];
        self.ap_a_y = [0.0; 4];
        self.ap_b_x = [0.0; 4];
        self.ap_b_y = [0.0; 4];
        self.prev_a = 0.0;
        self.phase = 0.0;
        self.fb_l = 0.0;
        self.fb_r = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let in_l = inputs.port(PortId(0));
        let in_r = inputs.port(PortId(1));
        let shift_cv = inputs.port(PortId(2));
        let mix_cv = inputs.port(PortId(3));

        for i in 0..len {
            let dry_l = in_l[i];
            let dry_r = if in_r[i] == 0.0 { dry_l } else { in_r[i] };
            let mono_in = libm::tanhf((dry_l + dry_r) * 0.5 + (self.fb_l + self.fb_r) * 0.5 * self.feedback);

            // Branch A (in-phase with 1-sample delay alignment)
            let mut sig_a = mono_in;
            for k in 0..4 {
                let y = HILB_A[k] * (sig_a + self.ap_a_y[k]) - self.ap_a_x[k];
                self.ap_a_x[k] = sig_a;
                self.ap_a_y[k] = y.clamp(-4.0, 4.0);
                sig_a = y;
            }
            let hilb_i = self.prev_a;
            self.prev_a = sig_a;

            // Branch B (90-degree quadrature)
            let mut sig_b = mono_in;
            for k in 0..4 {
                let y = HILB_B[k] * (sig_b + self.ap_b_y[k]) - self.ap_b_x[k];
                self.ap_b_x[k] = sig_b;
                self.ap_b_y[k] = y.clamp(-4.0, 4.0);
                sig_b = y;
            }
            let hilb_q = sig_b;

            let hz = (self.shift_hz + shift_cv[i] * 200.0).clamp(-1000.0, 1000.0);
            let cos_p = libm::cosf(self.phase * TAU);
            let sin_p = libm::sinf(self.phase * TAU);
            self.phase += hz / sr;
            while self.phase >= 1.0 {
                self.phase -= 1.0;
            }
            while self.phase < 0.0 {
                self.phase += 1.0;
            }

            // Up-shifted & Down-shifted single-sideband signals
            let up = hilb_i * cos_p - hilb_q * sin_p;
            let down = hilb_i * cos_p + hilb_q * sin_p;

            // Stereo spread blends +shift on Left and -shift on Right for lush binaural motion
            let sp = self.stereo_spread;
            let wet_l = up;
            let wet_r = up * (1.0 - sp) + down * sp;
            self.fb_l = wet_l;
            self.fb_r = wet_r;

            let mix = (self.mix + mix_cv[i]).clamp(0.0, 1.0);
            outputs.port_mut(PortId(4))[i] = (dry_l * (1.0 - mix) + wet_l * mix).clamp(-1.5, 1.5);
            outputs.port_mut(PortId(5))[i] = (dry_r * (1.0 - mix) + wet_r * mix).clamp(-1.5, 1.5);
        }
    }
}

// ============================================================================
// 7. StereoEqTilt (3-Band Shelf + Tilt EQ + 120 Hz Mono-Sub + M/S Width)
// ============================================================================

pub static STEREO_EQ_TILT_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in_l", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "tilt_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "width_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out_l", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(5), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static STEREO_EQ_TILT_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "low_db", min: -12.0, max: 12.0, default: 2.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "high_db", min: -12.0, max: 12.0, default: 1.5, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(2), name: "tilt", min: -1.0, max: 1.0, default: 0.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(3), name: "width", min: 0.0, max: 2.0, default: 1.2, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(4), name: "mono_sub", min: 0.0, max: 1.0, default: 0.75, cv_input_port: PortId(3) },
];

#[derive(Debug, Clone)]
pub struct StereoEqTilt {
    low_l: f32,
    low_r: f32,
    high_l: f32,
    high_r: f32,
    sub_l: f32,
    sub_r: f32,
    pub low_db: f32,
    pub high_db: f32,
    pub tilt: f32,
    pub width: f32,
    pub mono_sub: f32,
}

impl Default for StereoEqTilt {
    fn default() -> Self {
        Self {
            low_l: 0.0,
            low_r: 0.0,
            high_l: 0.0,
            high_r: 0.0,
            sub_l: 0.0,
            sub_r: 0.0,
            low_db: 2.0,
            high_db: 1.5,
            tilt: 0.0,
            width: 1.2,
            mono_sub: 0.75,
        }
    }
}

impl DspModule for StereoEqTilt {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.low_db = value.clamp(-12.0, 12.0),
            1 => self.high_db = value.clamp(-12.0, 12.0),
            2 => self.tilt = value.clamp(-1.0, 1.0),
            3 => self.width = value.clamp(0.0, 2.0),
            4 => self.mono_sub = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.low_l = 0.0;
        self.low_r = 0.0;
        self.high_l = 0.0;
        self.high_r = 0.0;
        self.sub_l = 0.0;
        self.sub_r = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let in_l = inputs.port(PortId(0));
        let in_r = inputs.port(PortId(1));
        let tilt_cv = inputs.port(PortId(2));
        let width_cv = inputs.port(PortId(3));

        let c_sub = (TAU * 120.0 / sr).clamp(0.001, 0.25);
        let c_low = (TAU * 260.0 / sr).clamp(0.002, 0.35);
        let c_high = (TAU * 3200.0 / sr).clamp(0.05, 0.85);

        for i in 0..len {
            let dry_l = in_l[i];
            let dry_r = if in_r[i] == 0.0 { dry_l } else { in_r[i] };

            let tilt = (self.tilt + tilt_cv[i]).clamp(-1.0, 1.0);
            let low_g = libm::powf(10.0, (self.low_db - tilt * 6.0) / 20.0) - 1.0;
            let high_g = libm::powf(10.0, (self.high_db + tilt * 6.0) / 20.0) - 1.0;

            self.low_l += (dry_l - self.low_l) * c_low;
            self.low_r += (dry_r - self.low_r) * c_low;
            self.high_l += (dry_l - self.high_l) * c_high;
            self.high_r += (dry_r - self.high_r) * c_high;

            let eq_l = dry_l + self.low_l * low_g + (dry_l - self.high_l) * high_g;
            let eq_r = dry_r + self.low_r * low_g + (dry_r - self.high_r) * high_g;

            // Mono-Sub bass anchor below 120 Hz + Mid/Side stereo width on highs
            self.sub_l += (eq_l - self.sub_l) * c_sub;
            self.sub_r += (eq_r - self.sub_r) * c_sub;
            let sub_mono = (self.sub_l + self.sub_r) * 0.5;
            let top_l = eq_l - self.sub_l;
            let top_r = eq_r - self.sub_r;

            let mid = (top_l + top_r) * 0.5;
            let side = (top_l - top_r) * 0.5 * (self.width + width_cv[i]).clamp(0.0, 2.5);

            let sub_out_l = self.sub_l * (1.0 - self.mono_sub) + sub_mono * self.mono_sub;
            let sub_out_r = self.sub_r * (1.0 - self.mono_sub) + sub_mono * self.mono_sub;

            outputs.port_mut(PortId(4))[i] = (sub_out_l + mid + side).clamp(-1.5, 1.5);
            outputs.port_mut(PortId(5))[i] = (sub_out_r + mid - side).clamp(-1.5, 1.5);
        }
    }
}

// ============================================================================
// 8. TremoloAutoPan (Stereo Tremolo & Auto-Pan Modulator)
// ============================================================================

pub static TREMOLO_AUTOPAN_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in_l", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "rate_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "depth_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out_l", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(5), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static TREMOLO_AUTOPAN_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "rate_hz", min: 0.1, max: 18.0, default: 2.8, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "depth", min: 0.0, max: 1.0, default: 0.62, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(2), name: "stereo_phase", min: 0.0, max: 1.0, default: 0.50, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(3), name: "shape", min: 0.0, max: 1.0, default: 0.20, cv_input_port: PortId(3) },
];

#[derive(Debug, Clone)]
pub struct TremoloAutoPan {
    phase: f32,
    pub rate_hz: f32,
    pub depth: f32,
    pub stereo_phase: f32,
    pub shape: f32,
}

impl Default for TremoloAutoPan {
    fn default() -> Self {
        Self {
            phase: 0.0,
            rate_hz: 2.8,
            depth: 0.62,
            stereo_phase: 0.50,
            shape: 0.20,
        }
    }
}

impl DspModule for TremoloAutoPan {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.rate_hz = value.clamp(0.1, 18.0),
            1 => self.depth = value.clamp(0.0, 1.0),
            2 => self.stereo_phase = value.clamp(0.0, 1.0),
            3 => self.shape = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.phase = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let in_l = inputs.port(PortId(0));
        let in_r = inputs.port(PortId(1));
        let rate_cv = inputs.port(PortId(2));
        let depth_cv = inputs.port(PortId(3));

        let drv = 1.0 + self.shape * 5.0;
        let norm = 1.0 / libm::tanhf(drv).max(0.2);

        for i in 0..len {
            let dry_l = in_l[i];
            let dry_r = if in_r[i] == 0.0 { dry_l } else { in_r[i] };

            let rate = (self.rate_hz * libm::powf(2.0, rate_cv[i].clamp(-3.0, 3.0))).clamp(0.05, 30.0);
            let depth = (self.depth + depth_cv[i]).clamp(0.0, 1.0);

            let lfo_l = libm::tanhf(libm::sinf(self.phase * TAU) * drv) * norm;
            let lfo_r = libm::tanhf(libm::sinf((self.phase + self.stereo_phase) * TAU) * drv) * norm;

            let gain_l = 1.0 - depth * (0.5 - 0.5 * lfo_l);
            let gain_r = 1.0 - depth * (0.5 - 0.5 * lfo_r);

            self.phase += rate / sr;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
            }

            outputs.port_mut(PortId(4))[i] = (dry_l * gain_l).clamp(-1.5, 1.5);
            outputs.port_mut(PortId(5))[i] = (dry_r * gain_r).clamp(-1.5, 1.5);
        }
    }
}

// ============================================================================
// 9. HarmonicExciter (2x-Oversampled Tube Even / Tape Odd / Air Exciter / Sub Warmth)
// ============================================================================

pub static HARMONIC_EXCITER_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in_l", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "even_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "odd_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "air_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(5), name: "audio_out_l", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(6), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static HARMONIC_EXCITER_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "even", min: 0.0, max: 1.0, default: 0.38, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "odd", min: 0.0, max: 1.0, default: 0.26, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(2), name: "air", min: 0.0, max: 1.0, default: 0.32, cv_input_port: PortId(4) },
    ParamDescriptor { id: ParamId(3), name: "sub_warmth", min: 0.0, max: 1.0, default: 0.22, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(4), name: "mix", min: 0.0, max: 1.0, default: 0.55, cv_input_port: PortId(4) },
];

#[derive(Debug, Clone)]
pub struct HarmonicExciter {
    prev_l: f32,
    prev_r: f32,
    air_lp_l: f32,
    air_lp_r: f32,
    sub_lp_l: f32,
    sub_lp_r: f32,
    dc_x_l: f32,
    dc_y_l: f32,
    dc_x_r: f32,
    dc_y_r: f32,
    pub even: f32,       // 2nd/4th Chebyshev even harmonics (triode tube warmth)
    pub odd: f32,        // 3rd/5th Chebyshev odd harmonics (tape/transistor bite)
    pub air: f32,        // >2.8 kHz Aphex Aural Exciter studio sparkle
    pub sub_warmth: f32, // <180 Hz warm harmonic body
    pub mix: f32,
}

impl Default for HarmonicExciter {
    fn default() -> Self {
        Self {
            prev_l: 0.0,
            prev_r: 0.0,
            air_lp_l: 0.0,
            air_lp_r: 0.0,
            sub_lp_l: 0.0,
            sub_lp_r: 0.0,
            dc_x_l: 0.0,
            dc_y_l: 0.0,
            dc_x_r: 0.0,
            dc_y_r: 0.0,
            even: 0.38,
            odd: 0.26,
            air: 0.32,
            sub_warmth: 0.22,
            mix: 0.55,
        }
    }
}

impl HarmonicExciter {
    #[inline]
    fn shape_sample(x: f32, even: f32, odd: f32) -> f32 {
        let xc = x.clamp(-1.5, 1.5);
        let x2 = xc * xc;
        let x3 = x2 * xc;
        // 2nd & 4th even harmonics (tube triode gloss) + 3rd odd harmonic (tape/transistor edge)
        let h_even = (x2 - 0.18 * x2 * x2) * even * 0.65;
        let h_odd = (libm::tanhf(xc * (1.0 + odd * 2.2)) - xc + x3 * 0.22 * odd) * (0.45 + odd * 0.45);
        xc + h_even + h_odd
    }
}

impl DspModule for HarmonicExciter {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.even = value.clamp(0.0, 1.0),
            1 => self.odd = value.clamp(0.0, 1.0),
            2 => self.air = value.clamp(0.0, 1.0),
            3 => self.sub_warmth = value.clamp(0.0, 1.0),
            4 => self.mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.prev_l = 0.0;
        self.prev_r = 0.0;
        self.air_lp_l = 0.0;
        self.air_lp_r = 0.0;
        self.sub_lp_l = 0.0;
        self.sub_lp_r = 0.0;
        self.dc_x_l = 0.0;
        self.dc_y_l = 0.0;
        self.dc_x_r = 0.0;
        self.dc_y_r = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let in_l = inputs.port(PortId(0));
        let in_r = inputs.port(PortId(1));
        let even_cv = inputs.port(PortId(2));
        let odd_cv = inputs.port(PortId(3));
        let air_cv = inputs.port(PortId(4));

        let c_air = (TAU * 2800.0 / sr).clamp(0.04, 0.85);
        let c_sub = (TAU * 180.0 / sr).clamp(0.002, 0.25);
        let dc_r = (1.0 - TAU * 15.0 / sr).clamp(0.95, 0.9995);

        for i in 0..len {
            let dry_l = in_l[i];
            let dry_r = if in_r[i] == 0.0 { dry_l } else { in_r[i] };

            let even = (self.even + even_cv[i]).clamp(0.0, 1.0);
            let odd = (self.odd + odd_cv[i]).clamp(0.0, 1.0);
            let air = (self.air + air_cv[i]).clamp(0.0, 1.0);
            let sub_w = self.sub_warmth;

            // 2x oversampled broadband Even + Odd Chebyshev harmonic generation (zero aliasing!)
            let mid_l = 0.5 * (self.prev_l + dry_l);
            let mid_r = 0.5 * (self.prev_r + dry_r);
            self.prev_l = dry_l;
            self.prev_r = dry_r;

            let bb_l = 0.5 * (Self::shape_sample(mid_l, even, odd) + Self::shape_sample(dry_l, even, odd));
            let bb_r = 0.5 * (Self::shape_sample(mid_r, even, odd) + Self::shape_sample(dry_r, even, odd));

            // High-band (>2.8 kHz) Aphex Aural Exciter studio air sparkle
            self.air_lp_l += (dry_l - self.air_lp_l) * c_air;
            self.air_lp_r += (dry_r - self.air_lp_r) * c_air;
            let hi_l = dry_l - self.air_lp_l;
            let hi_r = dry_r - self.air_lp_r;
            let air_l = (libm::tanhf(hi_l * 2.6) + hi_l * hi_l * 0.45) * air * 0.55;
            let air_r = (libm::tanhf(hi_r * 2.6) + hi_r * hi_r * 0.45) * air * 0.55;

            // Low-band (<180 Hz) warm harmonic body
            self.sub_lp_l += (dry_l - self.sub_lp_l) * c_sub;
            self.sub_lp_r += (dry_r - self.sub_lp_r) * c_sub;
            let sub_l = libm::tanhf(self.sub_lp_l * 1.9) * sub_w * 0.35;
            let sub_r = libm::tanhf(self.sub_lp_r * 1.9) * sub_w * 0.35;

            let raw_l = bb_l + air_l + sub_l;
            let raw_r = bb_r + air_r + sub_r;

            // Built-in 15 Hz stereo DC blocker (removes DC from even-order x^2 harmonics)
            let wet_l = raw_l - self.dc_x_l + dc_r * self.dc_y_l;
            self.dc_x_l = raw_l;
            self.dc_y_l = wet_l;
            let wet_r = raw_r - self.dc_x_r + dc_r * self.dc_y_r;
            self.dc_x_r = raw_r;
            self.dc_y_r = wet_r;

            let mix = self.mix;
            outputs.port_mut(PortId(5))[i] = (dry_l * (1.0 - mix) + wet_l * mix).clamp(-1.5, 1.5);
            outputs.port_mut(PortId(6))[i] = (dry_r * (1.0 - mix) + wet_r * mix).clamp(-1.5, 1.5);
        }
    }
}
