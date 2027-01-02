//! Classic FX & Output modules (`#![no_std]` fixed-buffer):
//! - BbdChorus: Roland Juno/JP stereo modulated chorus
//! - OverdriveWavefolder: analog asymmetric saturation + wavefolder
//! - StereoDelay: ping-pong stereo delay
//! - OutputSink: final stereo master collector

use core::f32::consts::TAU;

use crate::dsp::oversample::{sanitize_oversampling, PerVoiceOversampler};
use crate::module::{DspModule, PortBuffers, ProcessContext};
use crate::port::{ParamDescriptor, ParamId, PortDescriptor, PortDirection, PortId, PortKind};

// ============================================================================
// 1. BbdChorus (Roland Juno/JP Stereo BBD Chorus)
// ============================================================================

pub static BBD_CHORUS_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in_l", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "rate_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "depth_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "mix_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(5), name: "audio_out_l", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(6), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static BBD_CHORUS_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "rate_hz", min: 0.1, max: 6.0, default: 0.55, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "depth", min: 0.0, max: 1.0, default: 0.6, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(2), name: "mix", min: 0.0, max: 1.0, default: 0.5, cv_input_port: PortId(4) },
];

const CHORUS_BUF_LEN: usize = 512;

#[derive(Debug, Clone)]
pub struct BbdChorus {
    buf_l: [f32; CHORUS_BUF_LEN],
    buf_r: [f32; CHORUS_BUF_LEN],
    write_idx: usize,
    lfo_phase: f32,
    pub rate_hz: f32,
    pub depth: f32,
    pub mix: f32,
}

impl Default for BbdChorus {
    fn default() -> Self {
        Self {
            buf_l: [0.0; CHORUS_BUF_LEN],
            buf_r: [0.0; CHORUS_BUF_LEN],
            write_idx: 0,
            lfo_phase: 0.0,
            rate_hz: 0.55,
            depth: 0.6,
            mix: 0.5,
        }
    }
}

impl BbdChorus {
    #[inline]
    fn read_interp(buf: &[f32; CHORUS_BUF_LEN], write_idx: usize, delay_samples: f32) -> f32 {
        let len = CHORUS_BUF_LEN as f32;
        let mut r = (write_idx as f32) - delay_samples;
        while r < 0.0 {
            r += len;
        }
        let idx0 = (r as usize) % CHORUS_BUF_LEN;
        let idx1 = (idx0 + 1) % CHORUS_BUF_LEN;
        let frac = r - (r as usize as f32);
        buf[idx0] * (1.0 - frac) + buf[idx1] * frac
    }
}

impl DspModule for BbdChorus {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.rate_hz = value.clamp(0.1, 6.0),
            1 => self.depth = value.clamp(0.0, 1.0),
            2 => self.mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.buf_l = [0.0; CHORUS_BUF_LEN];
        self.buf_r = [0.0; CHORUS_BUF_LEN];
        self.write_idx = 0;
        self.lfo_phase = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let in_l = inputs.port(PortId(0));
        let in_r = inputs.port(PortId(1));
        let rate_cv = inputs.port(PortId(2));
        let depth_cv = inputs.port(PortId(3));
        let mix_cv = inputs.port(PortId(4));

        for i in 0..len {
            let dry_l = in_l[i];
            let dry_r = if in_r[i] == 0.0 { dry_l } else { in_r[i] };

            self.buf_l[self.write_idx] = dry_l;
            self.buf_r[self.write_idx] = dry_r;

            let rate = (self.rate_hz + rate_cv[i] * 2.0).clamp(0.05, 8.0);
            let depth = (self.depth + depth_cv[i]).clamp(0.0, 1.0);
            let mix = (self.mix + mix_cv[i]).clamp(0.0, 1.0);

            // Dual-stage quadrature stereo LFO (Juno Chorus + Massive Dimension Expander width)
            let mod_l = libm::sinf(self.lfo_phase * TAU);
            let mod_r = libm::sinf((self.lfo_phase + 0.5) * TAU);
            let mod_q = libm::cosf(self.lfo_phase * TAU);

            let base_delay = (0.0065 * sr).min((CHORUS_BUF_LEN / 2) as f32);
            let mod_samples = depth * 0.0042 * sr;
            let tap_l1 = Self::read_interp(&self.buf_l, self.write_idx, (base_delay + mod_l * mod_samples).max(1.0));
            let tap_l2 = Self::read_interp(&self.buf_r, self.write_idx, (base_delay * 1.35 + mod_q * mod_samples * 0.7).max(1.0));
            let tap_r1 = Self::read_interp(&self.buf_r, self.write_idx, (base_delay + mod_r * mod_samples).max(1.0));
            let tap_r2 = Self::read_interp(&self.buf_l, self.write_idx, (base_delay * 1.35 - mod_q * mod_samples * 0.7).max(1.0));

            let wet_l = tap_l1 * 0.72 + tap_l2 * 0.42;
            let wet_r = tap_r1 * 0.72 - tap_r2 * 0.42; // Roland Juno-106 inverted-side stereo width

            outputs.port_mut(PortId(5))[i] = dry_l * (1.0 - mix * 0.40) + wet_l * mix * 0.85;
            outputs.port_mut(PortId(6))[i] = dry_r * (1.0 - mix * 0.40) + wet_r * mix * 0.85;

            self.write_idx = (self.write_idx + 1) % CHORUS_BUF_LEN;
            self.lfo_phase = (self.lfo_phase + rate / sr) % 1.0;
        }
    }
}

// ============================================================================
// 2. OverdriveWavefolder (Analog Drive + West-Coast Wavefolder)
// ============================================================================

pub static OVERDRIVE_WAVEFOLDER_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "drive_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "fold_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "audio_out", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static OVERDRIVE_WAVEFOLDER_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "drive", min: 1.0, max: 10.0, default: 2.0, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(1), name: "fold", min: 0.0, max: 1.0, default: 0.3, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(2), name: "mix", min: 0.0, max: 1.0, default: 1.0, cv_input_port: PortId(2) },
];

#[derive(Debug, Clone)]
pub struct OverdriveWavefolder {
    os: PerVoiceOversampler,
    pub drive: f32,
    pub fold: f32,
    pub mix: f32,
}

impl Default for OverdriveWavefolder {
    fn default() -> Self {
        Self {
            os: PerVoiceOversampler::default(),
            drive: 2.0,
            fold: 0.3,
            mix: 1.0,
        }
    }
}

impl DspModule for OverdriveWavefolder {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.drive = value.clamp(1.0, 10.0),
            1 => self.fold = value.clamp(0.0, 1.0),
            2 => self.mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.os.reset();
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let os = sanitize_oversampling(ctx.oversampling);
        let ain = inputs.port(PortId(0));
        let drv_cv = inputs.port(PortId(1));
        let fld_cv = inputs.port(PortId(2));
        let out = outputs.port_mut(PortId(3));
        let mix = self.mix;

        for i in 0..len {
            let x = ain[i];
            let drive = (self.drive + drv_cv[i] * 4.0).clamp(1.0, 14.0);
            let fold = (self.fold + fld_cv[i]).clamp(0.0, 1.0);

            let wet = self.os.process_sample(x, os, |u| {
                let sat = libm::tanhf(u * drive + 0.08 * u * u);
                let folded = libm::sinf(u * drive * (1.0 + fold * 3.5));
                sat * (1.0 - fold) + folded * fold
            });
            out[i] = x * (1.0 - mix) + wet * mix;
        }
    }
}

// ============================================================================
// 3. StereoDelay (Musical Analog Ping-Pong Delay, 16-bit `#![no_std]` ring buffer)
// ============================================================================

pub static STEREO_DELAY_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in_l", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "time_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "feedback_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out_l", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(5), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static STEREO_DELAY_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "time_s", min: 0.02, max: 0.34, default: 0.22, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "feedback", min: 0.0, max: 0.85, default: 0.42, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(2), name: "mix", min: 0.0, max: 1.0, default: 0.32, cv_input_port: PortId(3) },
];

// 4096 x 2 channels x i16 = 16 KB total; clocked at 1/4 sample rate (12 kHz tape BBD) -> up to 0.34s ping-pong!
const DELAY_BUF_LEN: usize = 4096;
const DELAY_DECIM: usize = 4;

#[inline]
fn f32_to_i16(x: f32) -> i16 {
    (x.clamp(-1.0, 1.0) * 32767.0) as i16
}

#[inline]
fn i16_to_f32(x: i16) -> f32 {
    (x as f32) * (1.0 / 32767.0)
}

#[derive(Debug, Clone)]
pub struct StereoDelay {
    buf_l: [i16; DELAY_BUF_LEN],
    buf_r: [i16; DELAY_BUF_LEN],
    write_idx: usize,
    sub_tick: usize,
    in_lp_l: f32,
    in_lp_r: f32,
    out_lp_l: f32,
    out_lp_r: f32,
    pub time_s: f32,
    pub feedback: f32,
    pub mix: f32,
}

impl Default for StereoDelay {
    fn default() -> Self {
        Self {
            buf_l: [0; DELAY_BUF_LEN],
            buf_r: [0; DELAY_BUF_LEN],
            write_idx: 0,
            sub_tick: 0,
            in_lp_l: 0.0,
            in_lp_r: 0.0,
            out_lp_l: 0.0,
            out_lp_r: 0.0,
            time_s: 0.22,
            feedback: 0.42,
            mix: 0.32,
        }
    }
}

impl DspModule for StereoDelay {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.time_s = value.clamp(0.02, 0.34),
            1 => self.feedback = value.clamp(0.0, 0.85),
            2 => self.mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.buf_l = [0; DELAY_BUF_LEN];
        self.buf_r = [0; DELAY_BUF_LEN];
        self.write_idx = 0;
        self.sub_tick = 0;
        self.in_lp_l = 0.0;
        self.in_lp_r = 0.0;
        self.out_lp_l = 0.0;
        self.out_lp_r = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let eff_sr = sr / (DELAY_DECIM as f32);
        let in_l = inputs.port(PortId(0));
        let in_r = inputs.port(PortId(1));
        let time_cv = inputs.port(PortId(2));
        let fb_cv = inputs.port(PortId(3));

        for i in 0..len {
            let dry_l = in_l[i];
            let dry_r = if in_r[i] == 0.0 { dry_l } else { in_r[i] };

            // Anti-alias warm tape pre-filter
            self.in_lp_l += (dry_l - self.in_lp_l) * 0.32;
            self.in_lp_r += (dry_r - self.in_lp_r) * 0.32;

            self.sub_tick += 1;
            if self.sub_tick >= DELAY_DECIM {
                self.sub_tick = 0;
                let t = (self.time_s + time_cv[i] * 0.1).clamp(0.02, 0.34);
                let fb = (self.feedback + fb_cv[i] * 0.35).clamp(0.0, 0.88);
                let delay_l = ((t * eff_sr) as usize).clamp(4, DELAY_BUF_LEN - 2);
                // Slight dotted stereo offset on R for wide ping-pong bounce
                let delay_r = ((t * 0.75 * eff_sr) as usize).clamp(4, DELAY_BUF_LEN - 2);
                let r_idx_l = (self.write_idx + DELAY_BUF_LEN - delay_l) % DELAY_BUF_LEN;
                let r_idx_r = (self.write_idx + DELAY_BUF_LEN - delay_r) % DELAY_BUF_LEN;

                let tap_l = i16_to_f32(self.buf_l[r_idx_l]);
                let tap_r = i16_to_f32(self.buf_r[r_idx_r]);

                // Ping-pong cross-feedback with warm analog saturation
                self.buf_l[self.write_idx] = f32_to_i16(libm::tanhf(self.in_lp_l * 0.85 + tap_r * fb));
                self.buf_r[self.write_idx] = f32_to_i16(libm::tanhf(self.in_lp_r * 0.85 + tap_l * fb));
                self.write_idx = (self.write_idx + 1) % DELAY_BUF_LEN;

                self.out_lp_l += (tap_l - self.out_lp_l) * 0.65;
                self.out_lp_r += (tap_r - self.out_lp_r) * 0.65;
            }

            outputs.port_mut(PortId(4))[i] = dry_l * (1.0 - self.mix * 0.5) + self.out_lp_l * self.mix;
            outputs.port_mut(PortId(5))[i] = dry_r * (1.0 - self.mix * 0.5) + self.out_lp_r * self.mix;
        }
    }
}

// ============================================================================
// 4. StereoReverb (Lush `#![no_std]` Schroeder/Freeverb Stereo FDN, 16-bit buffers)
// ============================================================================

pub static STEREO_REVERB_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in_l", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "decay_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "mix_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out_l", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(5), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static STEREO_REVERB_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "size", min: 0.2, max: 1.0, default: 0.72, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "decay", min: 0.1, max: 0.94, default: 0.78, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(2), name: "damping", min: 0.0, max: 0.9, default: 0.35, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(3), name: "mix", min: 0.0, max: 1.0, default: 0.34, cv_input_port: PortId(3) },
];

// Prime-length stereo-offset studio hall comb & allpass buffers (24–38 ms at 48 kHz, ~24 KB in i16 -> MCU & Desktop safe!)
const REV_COMB_L0: usize = 1117;
const REV_COMB_L1: usize = 1277;
const REV_COMB_L2: usize = 1427;
const REV_COMB_L3: usize = 1559;
const REV_COMB_R0: usize = 1151;
const REV_COMB_R1: usize = 1307;
const REV_COMB_R2: usize = 1453;
const REV_COMB_R3: usize = 1597;
const REV_AP_L0: usize = 241;
const REV_AP_L1: usize = 349;
const REV_AP_R0: usize = 263;
const REV_AP_R1: usize = 373;

#[derive(Debug, Clone)]
pub struct StereoReverb {
    cl0: [i16; REV_COMB_L0],
    cl1: [i16; REV_COMB_L1],
    cl2: [i16; REV_COMB_L2],
    cl3: [i16; REV_COMB_L3],
    cr0: [i16; REV_COMB_R0],
    cr1: [i16; REV_COMB_R1],
    cr2: [i16; REV_COMB_R2],
    cr3: [i16; REV_COMB_R3],
    apl0: [i16; REV_AP_L0],
    apl1: [i16; REV_AP_L1],
    apr0: [i16; REV_AP_R0],
    apr1: [i16; REV_AP_R1],
    idx_cl: [usize; 4],
    idx_cr: [usize; 4],
    idx_ap: [usize; 4],
    damp_l: [f32; 4],
    damp_r: [f32; 4],
    pre_lp_l: f32,
    pre_lp_r: f32,
    mod_phase: f32,
    pub size: f32,
    pub decay: f32,
    pub damping: f32,
    pub mix: f32,
}

impl Default for StereoReverb {
    fn default() -> Self {
        Self {
            cl0: [0; REV_COMB_L0],
            cl1: [0; REV_COMB_L1],
            cl2: [0; REV_COMB_L2],
            cl3: [0; REV_COMB_L3],
            cr0: [0; REV_COMB_R0],
            cr1: [0; REV_COMB_R1],
            cr2: [0; REV_COMB_R2],
            cr3: [0; REV_COMB_R3],
            apl0: [0; REV_AP_L0],
            apl1: [0; REV_AP_L1],
            apr0: [0; REV_AP_R0],
            apr1: [0; REV_AP_R1],
            idx_cl: [0; 4],
            idx_cr: [0; 4],
            idx_ap: [0; 4],
            damp_l: [0.0; 4],
            damp_r: [0.0; 4],
            pre_lp_l: 0.0,
            pre_lp_r: 0.0,
            mod_phase: 0.0,
            size: 0.80,
            decay: 0.78,
            damping: 0.45,
            mix: 0.30,
        }
    }
}

#[inline]
fn comb_tick_mod(
    buf: &mut [i16],
    idx: &mut usize,
    len: usize,
    mod_samples: f32,
    damp_state: &mut f32,
    input: f32,
    fb: f32,
    damp: f32,
) -> f32 {
    let eff_len = len.clamp(32, buf.len());
    if *idx >= eff_len {
        *idx = 0;
    }
    let out = if mod_samples.abs() > 1e-4 {
        let mut r = (*idx as f32) - mod_samples;
        if r < 0.0 {
            r += eff_len as f32;
        } else if r >= eff_len as f32 {
            r -= eff_len as f32;
        }
        let i0 = (r as usize) % eff_len;
        let i1 = (i0 + 1) % eff_len;
        let frac = r - (r as usize as f32);
        i16_to_f32(buf[i0]) * (1.0 - frac) + i16_to_f32(buf[i1]) * frac
    } else {
        i16_to_f32(buf[*idx])
    };
    *damp_state = out * (1.0 - damp) + *damp_state * damp;
    buf[*idx] = f32_to_i16(libm::tanhf(input + *damp_state * fb));
    *idx += 1;
    if *idx >= eff_len {
        *idx = 0;
    }
    out
}

#[inline]
fn allpass_tick(buf: &mut [i16], idx: &mut usize, input: f32) -> f32 {
    let delayed = i16_to_f32(buf[*idx]);
    let out = -input + delayed;
    buf[*idx] = f32_to_i16((input + delayed * 0.5).clamp(-1.0, 1.0));
    *idx += 1;
    if *idx >= buf.len() {
        *idx = 0;
    }
    out
}

impl DspModule for StereoReverb {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.size = value.clamp(0.2, 1.0),
            1 => self.decay = value.clamp(0.1, 0.94),
            2 => self.damping = value.clamp(0.0, 0.9),
            3 => self.mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.cl0 = [0; REV_COMB_L0];
        self.cl1 = [0; REV_COMB_L1];
        self.cl2 = [0; REV_COMB_L2];
        self.cl3 = [0; REV_COMB_L3];
        self.cr0 = [0; REV_COMB_R0];
        self.cr1 = [0; REV_COMB_R1];
        self.cr2 = [0; REV_COMB_R2];
        self.cr3 = [0; REV_COMB_R3];
        self.apl0 = [0; REV_AP_L0];
        self.apl1 = [0; REV_AP_L1];
        self.apr0 = [0; REV_AP_R0];
        self.apr1 = [0; REV_AP_R1];
        self.idx_cl = [0; 4];
        self.idx_cr = [0; 4];
        self.idx_ap = [0; 4];
        self.damp_l = [0.0; 4];
        self.damp_r = [0.0; 4];
        self.pre_lp_l = 0.0;
        self.pre_lp_r = 0.0;
        self.mod_phase = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let in_l = inputs.port(PortId(0));
        let in_r = inputs.port(PortId(1));
        let dec_cv = inputs.port(PortId(2));
        let mix_cv = inputs.port(PortId(3));

        let sz = self.size.clamp(0.25, 1.0);
        let l0 = ((REV_COMB_L0 as f32) * sz) as usize;
        let l1 = ((REV_COMB_L1 as f32) * sz) as usize;
        let l2 = ((REV_COMB_L2 as f32) * sz) as usize;
        let l3 = ((REV_COMB_L3 as f32) * sz) as usize;
        let r0 = ((REV_COMB_R0 as f32) * sz) as usize;
        let r1 = ((REV_COMB_R1 as f32) * sz) as usize;
        let r2 = ((REV_COMB_R2 as f32) * sz) as usize;
        let r3 = ((REV_COMB_R3 as f32) * sz) as usize;

        for i in 0..len {
            let dry_l = in_l[i];
            let dry_r = if in_r[i] == 0.0 { dry_l } else { in_r[i] };
            let fb = (self.decay + dec_cv[i] * 0.25).clamp(0.1, 0.94);
            let mix = (self.mix + mix_cv[i]).clamp(0.0, 1.0);
            let damp = (self.damping + 0.12).clamp(0.12, 0.92);

            // Gentle Lexicon-style warm input pre-damping (~6.5 kHz rolloff) to eliminate plastic sizzle
            self.pre_lp_l += (dry_l - self.pre_lp_l) * 0.58;
            self.pre_lp_r += (dry_r - self.pre_lp_r) * 0.58;

            // Slow quadrature LFO (~0.55 Hz) smearing metallic comb modes into lush velvet hall tails
            let m_sin = libm::sinf(self.mod_phase * TAU) * 5.2;
            let m_cos = libm::cosf(self.mod_phase * TAU) * 5.2;
            self.mod_phase += 0.55 / sr;
            if self.mod_phase >= 1.0 {
                self.mod_phase -= 1.0;
            }

            // Cross-fed stereo input excitation for lush wide hall bloom
            let ex_l = (self.pre_lp_l * 0.72 + self.pre_lp_r * 0.28) * 0.42;
            let ex_r = (self.pre_lp_r * 0.72 + self.pre_lp_l * 0.28) * 0.42;

            let sum_l = comb_tick_mod(&mut self.cl0, &mut self.idx_cl[0], l0, m_sin, &mut self.damp_l[0], ex_l, fb, damp)
                + comb_tick_mod(&mut self.cl1, &mut self.idx_cl[1], l1, 0.0, &mut self.damp_l[1], ex_l, fb, damp)
                + comb_tick_mod(&mut self.cl2, &mut self.idx_cl[2], l2, -m_cos, &mut self.damp_l[2], ex_l, fb, damp)
                + comb_tick_mod(&mut self.cl3, &mut self.idx_cl[3], l3, 0.0, &mut self.damp_l[3], ex_l, fb, damp);

            let sum_r = comb_tick_mod(&mut self.cr0, &mut self.idx_cr[0], r0, m_cos, &mut self.damp_r[0], ex_r, fb, damp)
                + comb_tick_mod(&mut self.cr1, &mut self.idx_cr[1], r1, 0.0, &mut self.damp_r[1], ex_r, fb, damp)
                + comb_tick_mod(&mut self.cr2, &mut self.idx_cr[2], r2, -m_sin, &mut self.damp_r[2], ex_r, fb, damp)
                + comb_tick_mod(&mut self.cr3, &mut self.idx_cr[3], r3, 0.0, &mut self.damp_r[3], ex_r, fb, damp);

            let ap_l = allpass_tick(&mut self.apl0, &mut self.idx_ap[0], sum_l * 0.42);
            let wet_l = allpass_tick(&mut self.apl1, &mut self.idx_ap[1], ap_l);

            let ap_r = allpass_tick(&mut self.apr0, &mut self.idx_ap[2], sum_r * 0.42);
            let wet_r = allpass_tick(&mut self.apr1, &mut self.idx_ap[3], ap_r);

            outputs.port_mut(PortId(4))[i] = (dry_l * (1.0 - mix * 0.35) + wet_l * mix).clamp(-1.5, 1.5);
            outputs.port_mut(PortId(5))[i] = (dry_r * (1.0 - mix * 0.35) + wet_r * mix).clamp(-1.5, 1.5);
        }
    }
}

// ============================================================================
// 5. OutputSink (Stereo Master Collector)
// ============================================================================

pub static OUTPUT_SINK_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "audio_in_l", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "audio_in_r", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "gain_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "out_l", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(4), name: "out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static OUTPUT_SINK_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "gain", min: 0.0, max: 2.0, default: 0.85, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(1), name: "tape_warmth", min: 0.0, max: 1.0, default: 0.12, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(2), name: "stereo_width", min: 0.0, max: 1.0, default: 0.35, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(3), name: "analog_hiss", min: 0.0, max: 1.0, default: 0.0, cv_input_port: PortId(2) },
];

#[derive(Debug, Clone)]
pub struct OutputSink {
    pub gain: f32,
    pub tape_warmth: f32,
    pub stereo_width: f32,
    pub analog_hiss: f32,
    lp_l: f32,
    lp_r: f32,
    sig_env: f32,
    hiss_rng: u32,
}

impl Default for OutputSink {
    fn default() -> Self {
        Self {
            gain: 0.85,
            tape_warmth: 0.12,
            stereo_width: 0.35,
            analog_hiss: 0.0,
            lp_l: 0.0,
            lp_r: 0.0,
            sig_env: 0.0,
            hiss_rng: 0xA5A5_1357,
        }
    }
}

impl DspModule for OutputSink {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.gain = value.clamp(0.0, 2.0),
            1 => self.tape_warmth = value.clamp(0.0, 1.0),
            2 => self.stereo_width = value.clamp(0.0, 1.0),
            3 => self.analog_hiss = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.lp_l = 0.0;
        self.lp_r = 0.0;
        self.sig_env = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let in_l = inputs.port(PortId(0));
        let in_r = inputs.port(PortId(1));
        let gain_cv = inputs.port(PortId(2));

        // Clean Mid/Side stereo width (zero Haas comb-filter notches!):
        // stereo_width = 0.35 -> 1.0x natural unity; 0.0 -> mono; 1.0 -> 1.65x wide
        let side_gain = if self.stereo_width <= 0.35 {
            self.stereo_width / 0.35
        } else {
            1.0 + (self.stereo_width - 0.35)
        };
        let warm = (self.tape_warmth - 0.12).max(0.0) / 0.88;
        let tape_drv = 1.0 + warm * 1.8;
        let tape_norm = 1.0 / libm::tanhf(tape_drv).max(0.25);
        let tape_lp = warm * 0.28; // transparent at default, gentle HF rolloff only at high warmth
        let bias = warm * 0.10;
        let bias_t = libm::tanhf(bias);

        for i in 0..len {
            let g = (self.gain + gain_cv[i]).clamp(0.0, 2.5);
            let mut l = in_l[i] * g;
            let mut r = if in_r[i] == 0.0 { l } else { in_r[i] * g };

            // Phase-coherent Mid/Side stereo width
            let mid = 0.5 * (l + r);
            let side = 0.5 * (l - r) * side_gain;
            l = mid + side;
            r = mid - side;

            // Optional vintage preamp air — strictly gated by voice signal envelope (0.0 by default)
            if self.analog_hiss > 1e-4 {
                let peak = l.abs().max(r.abs());
                self.sig_env += (peak - self.sig_env) * 0.02;
                let hiss_amp = self.analog_hiss * 0.004 * (self.sig_env * 4.0).min(1.0);
                if hiss_amp > 1e-6 {
                    let mut x = self.hiss_rng;
                    x ^= x << 13;
                    x ^= x >> 17;
                    x ^= x << 5;
                    self.hiss_rng = x;
                    let n = ((x as f32) / (u32::MAX as f32)) * 2.0 - 1.0;
                    l += n * hiss_amp;
                    r -= n * hiss_amp;
                }
            }

            if warm > 0.01 {
                self.lp_l = self.lp_l * tape_lp + l * (1.0 - tape_lp);
                self.lp_r = self.lp_r * tape_lp + r * (1.0 - tape_lp);
                outputs.port_mut(PortId(3))[i] =
                    (libm::tanhf(self.lp_l * tape_drv + bias) - bias_t) * tape_norm;
                outputs.port_mut(PortId(4))[i] =
                    (libm::tanhf(self.lp_r * tape_drv + bias) - bias_t) * tape_norm;
            } else {
                outputs.port_mut(PortId(3))[i] = l.clamp(-1.8, 1.8);
                outputs.port_mut(PortId(4))[i] = r.clamp(-1.8, 1.8);
            }
        }
    }
}
