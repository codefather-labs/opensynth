//! Multi-Physics `ModalResonator` Module (`#![no_std]`, zero heap allocations).
//!
//! Parallel bank of up to 24 damped 2-pole coupled-form complex resonators modeling
//! 4 real physical acoustic bodies:
//! - `0 = String`: Coupled-mass stiff string ($f_k = f_0 k \sqrt{1 + B k^2}$)
//! - `1 = AirColumn`: Acoustic wind/brass standing-wave bore (odd/even cylinder-to-cone morph)
//! - `2 = Membrane`: Circular drum membrane / Chladni plate (true inharmonic Bessel zeros)
//! - `3 = SolidBody`: Metal bell / crystal glass / marimba bar (Euler-Bernoulli + bronze bell modes)

use core::f32::consts::{PI, TAU};

use crate::module::{DspModule, PortBuffers, ProcessContext};
use crate::port::{ParamDescriptor, ParamId, PortDescriptor, PortDirection, PortId, PortKind};

pub const MAX_MODAL_MODES: usize = 24;

/// True circular membrane Bessel function zeros $j_{m,n} / j_{0,1}$ (first 24 eigenmodes).
const MEMBRANE_BESSEL_RATIOS: [f32; MAX_MODAL_MODES] = [
    1.000, 1.593, 2.136, 2.295, 2.653, 2.917, 3.155, 3.500, 3.600, 3.652, 4.059, 4.154,
    4.230, 4.601, 4.710, 4.832, 5.060, 5.190, 5.380, 5.540, 5.720, 5.910, 6.120, 6.340,
];

/// Bronze church bell & struck metal/glass solid-body eigenfrequency ratios.
const BELL_SOLID_RATIOS: [f32; MAX_MODAL_MODES] = [
    0.500, 1.000, 1.183, 1.506, 2.000, 2.514, 2.662, 3.011, 3.620, 4.166, 4.530, 5.120,
    5.433, 6.080, 6.796, 7.420, 8.215, 8.950, 9.720, 10.480, 11.310, 12.140, 13.020, 13.950,
];

/// Free-free Euler-Bernoulli bar ratios (marimba / xylophone / crystal bar).
const BAR_SOLID_RATIOS: [f32; MAX_MODAL_MODES] = [
    1.000, 2.756, 5.404, 8.933, 13.344, 18.637, 24.812, 31.869, 39.808, 48.629, 58.332, 68.917,
    80.384, 92.733, 105.964, 120.077, 135.072, 150.949, 167.708, 185.349, 203.872, 223.277,
    243.564, 264.733,
];

pub static MODAL_RESONATOR_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "pitch_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "material_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "damping_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(5), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static MODAL_RESONATOR_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "body_type", min: 0.0, max: 3.0, default: 0.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "material", min: 0.0, max: 1.0, default: 0.35, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(2), name: "damping", min: 0.0, max: 1.0, default: 0.42, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(3), name: "brightness", min: 0.0, max: 1.0, default: 0.65, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(4), name: "exciter", min: 0.0, max: 1.0, default: 0.35, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(5), name: "position", min: 0.05, max: 0.95, default: 0.27, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(6), name: "stereo_spread", min: 0.0, max: 1.0, default: 0.55, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(7), name: "mix", min: 0.0, max: 1.0, default: 1.0, cv_input_port: PortId(3) },
];

/// Compute frequency ratio and normalized modal amplitude for mode `k` (`0..24`)
/// of a given physical body. Shared by DSP and UI spectrum visualizer (zero duplicated logic!).
#[inline]
pub fn modal_mode_params(
    body_type: u8,
    k: usize,
    material: f32,
    brightness: f32,
    position: f32,
) -> (f32, f32) {
    let kf = (k + 1) as f32;
    let mat = material.clamp(0.0, 1.0);
    let brt = brightness.clamp(0.0, 1.0);
    let pos = position.clamp(0.05, 0.95);

    let (ratio, base_amp) = match body_type {
        0 => {
            // Coupled-mass stiff string: f_k = f0 * k * sqrt(1 + B * k^2)
            let b = 0.00015 + mat * mat * 0.0075;
            let r = kf * libm::sqrtf(1.0 + b * kf * kf);
            // Pluck/bow strike-point comb nulls: sin(pi * k * position)
            let strike = libm::fabsf(libm::sinf(PI * kf * pos)).max(0.12);
            let rolloff = 1.0 / libm::powf(kf, 1.35 - brt * 0.80);
            (r, strike * rolloff)
        }
        1 => {
            // Acoustic wind/brass air column: odd-harmonic cylinder <-> full-harmonic cone
            let r = kf * (1.0 + mat * 0.004 * kf);
            let is_even = (k + 1) % 2 == 0;
            let bore_weight = if is_even { 0.15 + mat * 0.85 } else { 1.0 };
            // Formant emphasis around modes 2..5 (woodwind/brass resonance body)
            let formant = 1.0 + 0.55 * libm::expf(-0.18 * (kf - (2.5 + pos * 4.0)) * (kf - (2.5 + pos * 4.0)));
            let rolloff = 1.0 / libm::powf(kf, 1.45 - brt * 0.75);
            (r, bore_weight * formant * rolloff)
        }
        2 => {
            // Circular drum membrane / Chladni plate (inharmonic Bessel zeros)
            let base_r = MEMBRANE_BESSEL_RATIOS[k.min(MAX_MODAL_MODES - 1)];
            // Material warps membrane stiffness (loose tom skin -> tight tabla / steel pan)
            let r = libm::powf(base_r, 0.90 + mat * 0.28);
            // Center strike emphasizes radial modes; edge strike excites higher azimuthal modes
            let strike = 0.35 + 0.65 * libm::fabsf(libm::cosf(PI * kf * pos * 0.7));
            let rolloff = 1.0 / libm::powf(base_r, 1.20 - brt * 0.68);
            (r, strike * rolloff)
        }
        _ => {
            // Solid body: morphs smoothly between Wood/Glass Marimba Bar (mat=0) and Bronze Bell (mat=1)
            let r_bar = BAR_SOLID_RATIOS[k.min(MAX_MODAL_MODES - 1)];
            let r_bell = BELL_SOLID_RATIOS[k.min(MAX_MODAL_MODES - 1)];
            let r = r_bar * (1.0 - mat) + r_bell * mat;
            let strike = libm::fabsf(libm::sinf(PI * (kf + 0.25) * pos)).max(0.18);
            let rolloff = 1.0 / libm::powf(kf, 1.10 - brt * 0.65);
            (r, strike * rolloff)
        }
    };

    (ratio, base_amp)
}

/// Export normalized 24-mode amplitude spectrum for live UI visualization (zero duplicated math).
pub fn modal_mode_spectrum(
    body_type: u8,
    material: f32,
    brightness: f32,
    position: f32,
) -> [f32; MAX_MODAL_MODES] {
    let mut spec = [0.0f32; MAX_MODAL_MODES];
    let mut max_v = 1e-4f32;
    for k in 0..MAX_MODAL_MODES {
        let (_, a) = modal_mode_params(body_type, k, material, brightness, position);
        spec[k] = a;
        if a > max_v {
            max_v = a;
        }
    }
    let inv = 1.0 / max_v;
    for v in &mut spec {
        *v = (*v * inv).clamp(0.0, 1.0);
    }
    spec
}

#[derive(Debug, Clone)]
pub struct ModalResonator {
    re: [f32; MAX_MODAL_MODES],
    im: [f32; MAX_MODAL_MODES],
    prev_gate: bool,
    mallet_env: f32,
    exc_lp: f32,
    rng: u32,
    pub body_type: u8,
    pub material: f32,
    pub damping: f32,
    pub brightness: f32,
    pub exciter: f32,
    pub position: f32,
    pub stereo_spread: f32,
    pub mix: f32,
}

impl Default for ModalResonator {
    fn default() -> Self {
        Self {
            re: [0.0; MAX_MODAL_MODES],
            im: [0.0; MAX_MODAL_MODES],
            prev_gate: false,
            mallet_env: 0.0,
            exc_lp: 0.0,
            rng: 0x6C8E_9CF5,
            body_type: 0,
            material: 0.35,
            damping: 0.42,
            brightness: 0.65,
            exciter: 0.35,
            position: 0.27,
            stereo_spread: 0.55,
            mix: 1.0,
        }
    }
}

impl ModalResonator {
    #[inline]
    fn next_noise(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        ((x as f32) / (u32::MAX as f32)) * 2.0 - 1.0
    }
}

impl DspModule for ModalResonator {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.body_type = (value.clamp(0.0, 3.0) + 0.5) as u8,
            1 => self.material = value.clamp(0.0, 1.0),
            2 => self.damping = value.clamp(0.0, 1.0),
            3 => self.brightness = value.clamp(0.0, 1.0),
            4 => self.exciter = value.clamp(0.0, 1.0),
            5 => self.position = value.clamp(0.05, 0.95),
            6 => self.stereo_spread = value.clamp(0.0, 1.0),
            7 => self.mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.re = [0.0; MAX_MODAL_MODES];
        self.im = [0.0; MAX_MODAL_MODES];
        self.prev_gate = false;
        self.mallet_env = 0.0;
        self.exc_lp = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let ain = inputs.port(PortId(0));
        let pitch_cv = inputs.port(PortId(1));
        let mat_cv = inputs.port(PortId(2));
        let damp_cv = inputs.port(PortId(3));

        // Adaptive mode count by performance tier (MCU=8, Android=16, Desktop Unleashed=24)
        let active_modes: usize = match ctx.oversampling {
            0..=1 => 8,
            2..=3 => 16,
            _ => MAX_MODAL_MODES,
        };

        // Detect gate rising edge for velocity-sensitive physical mallet/pluck strike
        let gate = ctx.expression.gate;
        if gate && !self.prev_gate {
            self.mallet_env = (0.35 + 0.65 * ctx.expression.velocity).clamp(0.2, 1.0);
        }
        self.prev_gate = gate;

        // Block-rate mode coefficient computation (immune to blow-up because |r_k| < 0.99985)
        let base_midi = ctx.expression.midi_note + ctx.expression.pitch_bend_semitones;
        let pitch_mod = pitch_cv[0].clamp(-4.0, 4.0);
        let f0 = (440.0 * libm::powf(2.0, (base_midi - 69.0) / 12.0 + pitch_mod)).clamp(24.0, 4200.0);
        let mat = (self.material + mat_cv[0] * 0.5).clamp(0.0, 1.0);
        let damp = (self.damping + damp_cv[0] * 0.5).clamp(0.0, 1.0);
        let brt = (self.brightness + ctx.expression.slide_y * 0.25 - 0.125).clamp(0.0, 1.0);
        let pos = self.position;
        let spread = self.stereo_spread;
        let body = self.body_type;

        // Base decay time: 0.08 s (heavily damped) .. 4.2 s (ringing cathedral bell/string)
        let base_t60 = 0.08 + (1.0 - damp) * (1.0 - damp) * 4.1;
        let nyquist = sr * 0.45;

        let mut cos_w = [0.0f32; MAX_MODAL_MODES];
        let mut sin_w = [0.0f32; MAX_MODAL_MODES];
        let mut gain_k = [0.0f32; MAX_MODAL_MODES];
        let mut pan_l = [0.707f32; MAX_MODAL_MODES];
        let mut pan_r = [0.707f32; MAX_MODAL_MODES];

        for k in 0..active_modes {
            let (ratio, amp) = modal_mode_params(body, k, mat, brt, pos);
            let fk = f0 * ratio;
            if fk >= nyquist || fk < 18.0 {
                cos_w[k] = 0.0;
                sin_w[k] = 0.0;
                gain_k[k] = 0.0;
                continue;
            }
            // High modes decay faster in real physical materials (controlled by brightness)
            let freq_damp = 1.0 + (fk / 1200.0) * (1.6 - brt * 1.25);
            let t60_k = (base_t60 / freq_damp).max(0.015);
            let r = libm::expf(-6.907_755 / (t60_k * sr)).clamp(0.80, 0.999_85);
            let w = TAU * fk / sr;
            cos_w[k] = r * libm::cosf(w);
            sin_w[k] = r * libm::sinf(w);
            // Compensate gain so ringing energy stays consistent across damping/SR
            gain_k[k] = amp * libm::sqrtf(1.0 - r) * 2.4;

            // Alternate odd/even modes slightly left/right for rich physical stereo field
            let side = if k % 2 == 0 { -1.0f32 } else { 1.0f32 };
            let pan = 0.5 + side * spread * 0.42 * ((k as f32 + 1.0) / (active_modes as f32));
            pan_l[k] = libm::cosf(pan * PI * 0.5);
            pan_r[k] = libm::sinf(pan * PI * 0.5);
        }

        // Mallet strike decays over ~4..14 ms depending on brightness (harder mallet = shorter brighter click)
        let mallet_decay = libm::expf(-1.0 / ((0.004 + (1.0 - brt) * 0.010) * sr));
        let exc_lp_a = (0.06 + brt * 0.65).clamp(0.04, 0.85);
        let bow_level = if gate {
            self.exciter * (0.25 + 0.75 * ctx.expression.pressure_z.max(0.35)) * 0.16
        } else {
            0.0
        };
        let norm = 1.0 / libm::sqrtf(active_modes as f32);
        let mix = self.mix;

        for i in 0..len {
            let white = self.next_noise();
            self.exc_lp += (white - self.exc_lp) * exc_lp_a;
            let mallet = self.mallet_env * (0.45 + 0.55 * self.exc_lp);
            self.mallet_env *= mallet_decay;

            let ext = ain[i];
            let excitation = (ext * 0.75 + mallet * 1.15 + self.exc_lp * bow_level).clamp(-2.0, 2.0);

            let mut sum_l = 0.0f32;
            let mut sum_r = 0.0f32;
            for k in 0..active_modes {
                let g = gain_k[k];
                if g <= 0.0 {
                    continue;
                }
                let re = self.re[k];
                let im = self.im[k];
                let new_re = cos_w[k] * re - sin_w[k] * im + g * excitation;
                let new_im = sin_w[k] * re + cos_w[k] * im;
                self.re[k] = new_re;
                self.im[k] = new_im;
                sum_l += new_im * pan_l[k];
                sum_r += new_im * pan_r[k];
            }

            let wet_l = libm::tanhf(sum_l * norm * 1.45);
            let wet_r = libm::tanhf(sum_r * norm * 1.45);
            outputs.port_mut(PortId(4))[i] = ext * (1.0 - mix) + wet_l * mix;
            outputs.port_mut(PortId(5))[i] = ext * (1.0 - mix) + wet_r * mix;
        }
    }
}
