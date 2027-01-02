//! Non-linear Zero-Delay Feedback (ZDF / TPT) filters with adaptive 1x/2x/4x/8x (384 kHz) oversampling.
//! - MoogLadderFilter: 24 dB/oct classic Moog transistor ladder with drive & self-oscillation.
//! - SvfFilter: TPT State Variable Filter (LP/BP/HP/Notch) with soft saturation, arbitrarily chainable.

use core::f32::consts::PI;

use crate::module::{DspModule, PortBuffers, ProcessContext};
use crate::port::{ParamDescriptor, ParamId, PortDescriptor, PortDirection, PortId, PortKind};

// ============================================================================
// 1. MoogLadderFilter (24 dB/oct non-linear ladder + adaptive oversampling)
// ============================================================================

pub static MOOG_LADDER_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "cutoff_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "res_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "drive_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(5), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(6), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static MOOG_LADDER_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "cutoff_hz", min: 20.0, max: 18000.0, default: 1200.0, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(1), name: "resonance", min: 0.0, max: 1.0, default: 0.3, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(2), name: "drive", min: 0.5, max: 6.0, default: 1.4, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(3), name: "keytrack", min: 0.0, max: 1.0, default: 0.35, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(4), name: "poles", min: 0.0, max: 1.0, default: 1.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(5), name: "warmth", min: 0.0, max: 1.0, default: 0.30, cv_input_port: PortId(3) },
];

#[derive(Debug, Clone)]
pub struct MoogLadderFilter {
    s: [f32; 4],
    s_r: [f32; 4],
    sm_cutoff: f32,
    sm_res: f32,
    sm_drive: f32,
    pub cutoff_hz: f32,
    pub resonance: f32,
    pub drive: f32,
    pub keytrack: f32, // 0..1 keyboard tracking anchored at C4 (261.63 Hz)
    pub poles: f32,    // 0 = 12 dB/oct (2-pole silky), 1 = 24 dB/oct (4-pole thick Minimoog)
    pub warmth: f32,   // Asymmetric discrete transistor saturation (2nd harmonic warmth)
}

impl Default for MoogLadderFilter {
    fn default() -> Self {
        Self {
            s: [0.0; 4],
            s_r: [0.0; 4],
            sm_cutoff: 1200.0,
            sm_res: 0.3,
            sm_drive: 1.4,
            cutoff_hz: 1200.0,
            resonance: 0.3,
            drive: 1.4,
            keytrack: 0.35,
            poles: 1.0,
            warmth: 0.30,
        }
    }
}

impl MoogLadderFilter {
    #[inline]
    fn tick_channel(state: &mut [f32; 4], x: f32, g: f32, k: f32, drive: f32, warmth: f32, poles: f32) -> f32 {
        let g1 = g / (1.0 + g);
        let g2 = g1 * g1;
        let g3 = g2 * g1;
        let g4 = g2 * g2;

        let s_sum = g3 * state[0] + g2 * state[1] + g1 * state[2] + state[3];
        let comp = 1.0 + k * 0.45;
        let bias = warmth * 0.22;
        let driven_in = libm::tanhf(x * drive + bias) - libm::tanhf(bias);
        let u = libm::tanhf((driven_in * comp - k * libm::tanhf(s_sum)) / (1.0 + k * g4));

        let mut sig = u;
        let mut pole2 = 0.0f32;
        for (idx, stage) in state.iter_mut().enumerate() {
            let v = (sig - *stage) * g1;
            let y = v + *stage;
            *stage = (y + v).clamp(-2.5, 2.5);
            sig = y;
            if idx == 1 {
                pole2 = y;
            }
        }
        let blended = pole2 * (1.0 - poles) + sig * poles;
        blended.clamp(-1.8, 1.8)
    }
}

impl DspModule for MoogLadderFilter {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.cutoff_hz = value.clamp(20.0, 18_000.0),
            1 => self.resonance = value.clamp(0.0, 1.0),
            2 => self.drive = value.clamp(0.5, 6.0),
            3 => self.keytrack = value.clamp(0.0, 1.0),
            4 => self.poles = value.clamp(0.0, 1.0),
            5 => self.warmth = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.s = [0.0; 4];
        self.s_r = [0.0; 4];
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let os = (ctx.oversampling.max(1).min(8)) as usize;
        let eff_sr = ctx.sample_rate.max(1000.0) * (os as f32);
        let ain = inputs.port(PortId(0));
        let ain_r = inputs.port(PortId(5));
        let cut_cv = inputs.port(PortId(1));
        let res_cv = inputs.port(PortId(2));
        let drv_cv = inputs.port(PortId(3));

        let mut has_r = false;
        for i in 0..len {
            if ain_r[i] != 0.0 {
                has_r = true;
                break;
            }
        }

        // Keyboard tracking offset in octaves relative to C4 (MIDI 60)
        let key_oct = ((ctx.expression.midi_note - 60.0) / 12.0).clamp(-3.0, 4.0) * self.keytrack;
        let smooth = (140.0 / ctx.sample_rate.max(1000.0)).min(0.25);
        let warmth = self.warmth;
        let poles = self.poles;

        for i in 0..len {
            self.sm_cutoff += (self.cutoff_hz - self.sm_cutoff) * smooth;
            self.sm_res += (self.resonance - self.sm_res) * smooth;
            self.sm_drive += (self.drive - self.sm_drive) * smooth;

            let cutoff = (self.sm_cutoff * libm::powf(2.0, (cut_cv[i].clamp(-4.0, 6.0) * 2.5) + key_oct))
                .clamp(20.0, eff_sr * 0.35);
            let res = (self.sm_res + res_cv[i]).clamp(0.0, 1.0);
            let k = res * 3.85;
            let drive = (self.sm_drive + drv_cv[i] * 2.0).clamp(0.5, 8.0);
            let g = libm::tanf((PI * cutoff / eff_sr).min(1.1));

            let mut acc_l = 0.0f32;
            for _ in 0..os {
                acc_l += Self::tick_channel(&mut self.s, ain[i], g, k, drive, warmth, poles);
            }
            let yl = acc_l / (os as f32);
            outputs.port_mut(PortId(4))[i] = yl;

            if has_r {
                let mut acc_r = 0.0f32;
                for _ in 0..os {
                    acc_r += Self::tick_channel(&mut self.s_r, ain_r[i], g, k, drive, warmth, poles);
                }
                outputs.port_mut(PortId(6))[i] = acc_r / (os as f32);
            } else {
                outputs.port_mut(PortId(6))[i] = yl;
            }
        }
    }
}

// ============================================================================
// 2. SvfFilter (TPT Zero-Delay Feedback State Variable Filter: LP/BP/HP/Notch)
// ============================================================================

pub static SVF_FILTER_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "cutoff_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "res_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "drive_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(5), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(6), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static SVF_FILTER_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "cutoff_hz", min: 20.0, max: 18000.0, default: 2400.0, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(1), name: "resonance", min: 0.0, max: 1.0, default: 0.25, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(2), name: "drive", min: 0.5, max: 5.0, default: 1.0, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(3), name: "mode", min: 0.0, max: 3.0, default: 0.0, cv_input_port: PortId(1) },
];

#[derive(Debug, Clone)]
pub struct SvfFilter {
    ic1eq: f32,
    ic2eq: f32,
    ic1eq_r: f32,
    ic2eq_r: f32,
    pub cutoff_hz: f32,
    pub resonance: f32,
    pub drive: f32,
    pub mode: u8, // 0=LP, 1=BP, 2=HP, 3=Notch
}

impl Default for SvfFilter {
    fn default() -> Self {
        Self {
            ic1eq: 0.0,
            ic2eq: 0.0,
            ic1eq_r: 0.0,
            ic2eq_r: 0.0,
            cutoff_hz: 2400.0,
            resonance: 0.25,
            drive: 1.0,
            mode: 0,
        }
    }
}

impl SvfFilter {
    #[inline]
    fn tick_channel(ic1: &mut f32, ic2: &mut f32, v0: f32, g: f32, k: f32, drive: f32, mode: u8) -> f32 {
        let driven = if drive > 1.02 { libm::tanhf(v0 * drive) } else { v0 * drive };
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;

        let v3 = driven - *ic2;
        let v1 = a1 * *ic1 + a2 * v3;
        let v2 = *ic2 + a2 * *ic1 + a3 * v3;
        *ic1 = 2.0 * v1 - *ic1;
        *ic2 = 2.0 * v2 - *ic2;

        match mode {
            0 => v2,                           // Lowpass
            1 => v1,                           // Bandpass
            2 => driven - k * v1 - v2,         // Highpass
            _ => driven - k * v1,              // Notch
        }
    }
}

impl DspModule for SvfFilter {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.cutoff_hz = value.clamp(20.0, 18_000.0),
            1 => self.resonance = value.clamp(0.0, 1.0),
            2 => self.drive = value.clamp(0.5, 5.0),
            3 => self.mode = (value.clamp(0.0, 3.0) + 0.5) as u8,
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.ic1eq = 0.0;
        self.ic2eq = 0.0;
        self.ic1eq_r = 0.0;
        self.ic2eq_r = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let os = (ctx.oversampling.max(1).min(8)) as usize;
        let eff_sr = ctx.sample_rate.max(1000.0) * (os as f32);
        let ain = inputs.port(PortId(0));
        let ain_r = inputs.port(PortId(5));
        let cut_cv = inputs.port(PortId(1));
        let res_cv = inputs.port(PortId(2));
        let drv_cv = inputs.port(PortId(3));

        let mut has_r = false;
        for i in 0..len {
            if ain_r[i] != 0.0 {
                has_r = true;
                break;
            }
        }
        let mode = self.mode;

        for i in 0..len {
            let cutoff = (self.cutoff_hz * libm::powf(2.0, cut_cv[i].clamp(-4.0, 6.0) * 2.5))
                .clamp(20.0, eff_sr * 0.42);
            let res = (self.resonance + res_cv[i]).clamp(0.0, 0.98);
            let k = 2.0 - 1.92 * res;
            let drive = (self.drive + drv_cv[i] * 1.5).clamp(0.5, 6.0);
            let g = libm::tanf((PI * cutoff / eff_sr).min(1.35));

            let mut acc_l = 0.0f32;
            for _ in 0..os {
                acc_l += Self::tick_channel(&mut self.ic1eq, &mut self.ic2eq, ain[i], g, k, drive, mode);
            }
            let yl = acc_l / (os as f32);
            outputs.port_mut(PortId(4))[i] = yl;

            if has_r {
                let mut acc_r = 0.0f32;
                for _ in 0..os {
                    acc_r += Self::tick_channel(&mut self.ic1eq_r, &mut self.ic2eq_r, ain_r[i], g, k, drive, mode);
                }
                outputs.port_mut(PortId(6))[i] = acc_r / (os as f32);
            } else {
                outputs.port_mut(PortId(6))[i] = yl;
            }
        }
    }
}
