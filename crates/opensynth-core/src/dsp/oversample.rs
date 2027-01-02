//! Per-Voice Extreme Oversampling (1x / 2x / 4x / 8x — up to 384 kHz) & `TubeSaturator8x`.
//! Strictly `#![no_std]`, zero heap allocations.
//!
//! Analog "fatness" comes from per-voice micro-nonlinearities processed individually
//! at extreme oversampling BEFORE voices sum into the polyphonic mix.

use core::f32::consts::PI;

use crate::module::{DspModule, PortBuffers, ProcessContext};
use crate::port::{ParamDescriptor, ParamId, PortDescriptor, PortDirection, PortId, PortKind};

/// Normalize any requested oversampling factor to a valid power-of-two tier (`1, 2, 4, 8`).
#[inline]
pub const fn sanitize_oversampling(os: u8) -> u8 {
    match os {
        0..=1 => 1,
        2..=3 => 2,
        4..=6 => 4,
        _ => 8,
    }
}

/// 1st-order all-pass section for HIIR polyphase half-band filtering.
#[derive(Debug, Clone, Copy, Default)]
struct AllPass1 {
    x1: f32,
    y1: f32,
}

impl AllPass1 {
    #[inline]
    fn reset(&mut self) {
        self.x1 = 0.0;
        self.y1 = 0.0;
    }

    #[inline]
    fn tick(&mut self, x: f32, a: f32) -> f32 {
        let y = a * (x - self.y1) + self.x1;
        self.x1 = x;
        self.y1 = y;
        y
    }
}

/// 4-stage HIIR polyphase all-pass branch (>75 dB stopband attenuation).
const HIIR_COEFFS_A: [f32; 4] = [0.036_681_5, 0.274_631_77, 0.561_099, 0.769_741_83];
const HIIR_COEFFS_B: [f32; 4] = [0.136_547_63, 0.423_138_62, 0.677_540_06, 0.858_893_75];

/// Single 2x HIIR polyphase half-band up/down-sampling stage.
#[derive(Debug, Clone, Copy, Default)]
struct HalfBand2x {
    up_a: [AllPass1; 4],
    up_b: [AllPass1; 4],
    dn_a: [AllPass1; 4],
    dn_b: [AllPass1; 4],
    dn_delay: f32,
}

impl HalfBand2x {
    fn reset(&mut self) {
        for s in &mut self.up_a { s.reset(); }
        for s in &mut self.up_b { s.reset(); }
        for s in &mut self.dn_a { s.reset(); }
        for s in &mut self.dn_b { s.reset(); }
        self.dn_delay = 0.0;
    }

    #[inline]
    fn upsample(&mut self, x: f32) -> [f32; 2] {
        let mut a = x;
        let mut b = x;
        for i in 0..4 {
            a = self.up_a[i].tick(a, HIIR_COEFFS_A[i]);
            b = self.up_b[i].tick(b, HIIR_COEFFS_B[i]);
        }
        [a, b]
    }

    #[inline]
    fn downsample(&mut self, s0: f32, s1: f32) -> f32 {
        let mut a = s0;
        let mut b = self.dn_delay;
        self.dn_delay = s1;
        for i in 0..4 {
            a = self.dn_a[i].tick(a, HIIR_COEFFS_A[i]);
            b = self.dn_b[i].tick(b, HIIR_COEFFS_B[i]);
        }
        0.5 * (a + b)
    }
}

/// Zero-alloc per-voice 1x/2x/4x/8x oversampler using cascaded 2x HIIR polyphase
/// all-pass half-band filters (>75 dB imaging & foldback aliasing rejection).
#[derive(Debug, Clone, Copy, Default)]
pub struct PerVoiceOversampler {
    s2: HalfBand2x,
    s4: HalfBand2x,
    s8: HalfBand2x,
}

impl PerVoiceOversampler {
    pub fn reset(&mut self) {
        self.s2.reset();
        self.s4.reset();
        self.s8.reset();
    }

    /// Process one base-rate sample through nonlinear closure `f` at `os`x (`1, 2, 4, or 8`) oversampling.
    #[inline]
    pub fn process_sample<F: FnMut(f32) -> f32>(&mut self, x: f32, os: u8, mut f: F) -> f32 {
        match sanitize_oversampling(os) {
            1 => f(x),
            2 => {
                let u2 = self.s2.upsample(x);
                let y0 = f(u2[0]);
                let y1 = f(u2[1]);
                self.s2.downsample(y0, y1)
            }
            4 => {
                let u2 = self.s2.upsample(x);
                let mut d2 = [0.0f32; 2];
                for i in 0..2 {
                    let u4 = self.s4.upsample(u2[i]);
                    let y0 = f(u4[0]);
                    let y1 = f(u4[1]);
                    d2[i] = self.s4.downsample(y0, y1);
                }
                self.s2.downsample(d2[0], d2[1])
            }
            _ => {
                let u2 = self.s2.upsample(x);
                let mut d2 = [0.0f32; 2];
                for i in 0..2 {
                    let u4 = self.s4.upsample(u2[i]);
                    let mut d4 = [0.0f32; 2];
                    for j in 0..2 {
                        let u8 = self.s8.upsample(u4[j]);
                        let y0 = f(u8[0]);
                        let y1 = f(u8[1]);
                        d4[j] = self.s8.downsample(y0, y1);
                    }
                    d2[i] = self.s4.downsample(d4[0], d4[1]);
                }
                self.s2.downsample(d2[0], d2[1])
            }
        }
    }
}

// ============================================================================
// Module #28: TubeSaturator8x (Per-Voice 8x / 384 kHz Analog Nonlinear Core)
// ============================================================================

pub static TUBE_SATURATOR_8X_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "drive_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "bias_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "tone_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(5), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(6), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static TUBE_SATURATOR_8X_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "drive", min: 1.0, max: 16.0, default: 3.2, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(1), name: "bias", min: 0.0, max: 1.0, default: 0.35, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(2), name: "topology", min: 0.0, max: 3.0, default: 0.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(3), name: "tone", min: 0.0, max: 1.0, default: 0.68, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(4), name: "mix", min: 0.0, max: 1.0, default: 1.0, cv_input_port: PortId(3) },
];

/// Evaluate the analog nonlinear transfer curve for a single oversampled point.
/// Topologies:
/// - `0`: Vacuum Tube Triode (asymmetric soft knee + rich 2nd harmonic warmth)
/// - `1`: Discrete Transistor (tighter odd-harmonic punch + collector soft clip)
/// - `2`: Analog Tape Bias (smooth hysteresis-like saturation with warm low-mid body)
/// - `3`: West-Coast Analog Wavefolder (smooth trigonometric fold with harmonic sheen)
#[inline]
pub fn tube_saturator_transfer(x: f32, drive: f32, bias: f32, topology: u8) -> f32 {
    let b = bias * 0.42;
    match topology {
        0 => {
            // Asymmetric 12AX7-style triode curve with DC zero-centering
            let u = x * drive + b;
            let pos = if u >= 0.0 {
                libm::tanhf(u * 0.92) + 0.08 * libm::tanhf(u * 2.1)
            } else {
                libm::tanhf(u * 1.18) * 0.88
            };
            let dc = libm::tanhf(b * 0.92) + 0.08 * libm::tanhf(b * 2.1);
            (pos - dc) * 0.95
        }
        1 => {
            // Discrete transistor stage: crisp odd harmonics + subtle emitter asymmetry
            let u = x * drive;
            let y = (u + b * 0.35 * u * u) / (1.0 + libm::fabsf(u) * 0.72 + 0.28 * u * u);
            libm::tanhf(y * 1.35)
        }
        2 => {
            // Analog magnetic tape saturation (soft cubic/atan knee)
            let u = x * drive * 0.85 + b * 0.35;
            let dc = (2.0 / PI) * libm::atanf(b * 0.35 * 1.45);
            ((2.0 / PI) * libm::atanf(u * 1.45) - dc) * 1.05
        }
        _ => {
            // Smooth analog wavefolder (aliased badly at 1x, silky clean at 8x / 384 kHz!)
            let u = x * drive * 0.75;
            let fold = libm::sinf(u * (1.2 + bias * 2.6));
            let base = libm::tanhf(u);
            0.55 * fold + 0.45 * base
        }
    }
}

#[derive(Debug, Clone)]
pub struct TubeSaturator8x {
    os_l: PerVoiceOversampler,
    os_r: PerVoiceOversampler,
    dc_x_l: f32,
    dc_y_l: f32,
    dc_x_r: f32,
    dc_y_r: f32,
    tone_lp_l: f32,
    tone_lp_r: f32,
    pub drive: f32,
    pub bias: f32,
    pub topology: u8,
    pub tone: f32,
    pub mix: f32,
}

impl Default for TubeSaturator8x {
    fn default() -> Self {
        Self {
            os_l: PerVoiceOversampler::default(),
            os_r: PerVoiceOversampler::default(),
            dc_x_l: 0.0,
            dc_y_l: 0.0,
            dc_x_r: 0.0,
            dc_y_r: 0.0,
            tone_lp_l: 0.0,
            tone_lp_r: 0.0,
            drive: 3.2,
            bias: 0.35,
            topology: 0,
            tone: 0.68,
            mix: 1.0,
        }
    }
}

impl DspModule for TubeSaturator8x {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.drive = value.clamp(1.0, 16.0),
            1 => self.bias = value.clamp(0.0, 1.0),
            2 => self.topology = (value.clamp(0.0, 3.0) + 0.5) as u8,
            3 => self.tone = value.clamp(0.0, 1.0),
            4 => self.mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.os_l.reset();
        self.os_r.reset();
        self.dc_x_l = 0.0;
        self.dc_y_l = 0.0;
        self.dc_x_r = 0.0;
        self.dc_y_r = 0.0;
        self.tone_lp_l = 0.0;
        self.tone_lp_r = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let os = sanitize_oversampling(ctx.oversampling);
        let ain_l = inputs.port(PortId(0));
        let ain_r = inputs.port(PortId(5));
        let drv_cv = inputs.port(PortId(1));
        let bias_cv = inputs.port(PortId(2));
        let tone_cv = inputs.port(PortId(3));

        let mut has_r = false;
        for i in 0..len {
            if ain_r[i] != 0.0 {
                has_r = true;
                break;
            }
        }

        let dc_r = (1.0 - (core::f32::consts::TAU * 18.0 / sr)).clamp(0.95, 0.9995);
        let topo = self.topology;
        let mix = self.mix;

        for i in 0..len {
            let drive = (self.drive + drv_cv[i] * 5.0).clamp(1.0, 20.0);
            let bias = (self.bias + bias_cv[i] * 0.5).clamp(0.0, 1.0);
            let tone = (self.tone + tone_cv[i] * 0.5).clamp(0.0, 1.0);
            let lp_cut = 1200.0 + tone * tone * 16_500.0;
            let lp_a = (core::f32::consts::TAU * lp_cut / sr).clamp(0.02, 0.95);

            // Level-compensated per-voice oversampled nonlinear processing
            let comp = 1.0 / (1.0 + 0.14 * libm::sqrtf(drive - 1.0));
            let xl = ain_l[i];
            let sat_l = self
                .os_l
                .process_sample(xl, os, |u| tube_saturator_transfer(u, drive, bias, topo))
                * comp;
            let dc_l = sat_l - self.dc_x_l + dc_r * self.dc_y_l;
            self.dc_x_l = sat_l;
            self.dc_y_l = dc_l;
            self.tone_lp_l += (dc_l - self.tone_lp_l) * lp_a;
            let wet_l = self.tone_lp_l;
            let out_l = (xl * (1.0 - mix) + wet_l * mix).clamp(-1.8, 1.8);
            outputs.port_mut(PortId(4))[i] = out_l;

            if has_r {
                let xr = ain_r[i];
                let sat_r = self
                    .os_r
                    .process_sample(xr, os, |u| tube_saturator_transfer(u, drive, bias, topo))
                    * comp;
                let dc_r_out = sat_r - self.dc_x_r + dc_r * self.dc_y_r;
                self.dc_x_r = sat_r;
                self.dc_y_r = dc_r_out;
                self.tone_lp_r += (dc_r_out - self.tone_lp_r) * lp_a;
                let wet_r = self.tone_lp_r;
                outputs.port_mut(PortId(6))[i] = (xr * (1.0 - mix) + wet_r * mix).clamp(-1.8, 1.8);
            } else {
                outputs.port_mut(PortId(6))[i] = out_l;
            }
        }
    }
}
