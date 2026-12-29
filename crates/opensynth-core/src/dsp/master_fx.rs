//! Studio-grade Master-Bus Effects (`#![no_std]` zero-alloc):
//! - `MasterHallReverb`: Vital/Dattorro-inspired 8-Line Modulated FDN Studio Hall Reverb
//!   (12 ms pre-delay, 4-stage prime allpass input diffuser, 40-92 ms 8x8 Householder FDN,
//!   quadrature LFO modulation, HF air damping, 110 Hz low-cut). Lives ONCE on `SynthEngine`
//!   so all polyphonic voices share one lush studio room with zero per-voice duplication.

use core::f32::consts::TAU;

const PRE_LEN: usize = 576; // 12 ms @ 48 kHz
const AP_LENS: [usize; 4] = [142, 107, 379, 277];
const AP_TOTAL: usize = 142 + 107 + 379 + 277;

const FDN_LENS: [usize; 8] = [1907, 2237, 2593, 2909, 3251, 3617, 4003, 4421]; // 40..92 ms @ 48 kHz
const FDN_TOTAL: usize = 1907 + 2237 + 2593 + 2909 + 3251 + 3617 + 4003 + 4421;
const FDN_OFFSETS: [usize; 8] = [
    0,
    1907,
    1907 + 2237,
    1907 + 2237 + 2593,
    1907 + 2237 + 2593 + 2909,
    1907 + 2237 + 2593 + 2909 + 3251,
    1907 + 2237 + 2593 + 2909 + 3251 + 3617,
    1907 + 2237 + 2593 + 2909 + 3251 + 3617 + 4003,
];
const AP_OFFSETS: [usize; 4] = [0, 142, 142 + 107, 142 + 107 + 379];

#[inline]
fn f32_to_i16(x: f32) -> i16 {
    (x.clamp(-1.0, 1.0) * 32767.0) as i16
}

#[inline]
fn i16_to_f32(x: i16) -> f32 {
    (x as f32) * (1.0 / 32768.0)
}

#[derive(Debug, Clone)]
pub struct MasterHallReverb {
    pre_l: [i16; PRE_LEN],
    pre_r: [i16; PRE_LEN],
    pre_idx: usize,
    ap_buf: [i16; AP_TOTAL],
    ap_idx: [usize; 4],
    fdn_buf: [i16; FDN_TOTAL],
    fdn_idx: [usize; 8],
    damp: [f32; 8],
    hp_l: f32,
    hp_r: f32,
    lfo_a: f32,
    pub(crate) lfo_b: f32,
    pub mix: f32,     // 0.0 = bypassed, 0.25..0.55 = lush studio hall
    pub decay: f32,   // 0.0..0.96 feedback RT60 control
    pub damping: f32, // 0.0 (bright) .. 1.0 (dark warm velvet)
}

impl MasterHallReverb {
    pub const fn new() -> Self {
        Self {
            pre_l: [0; PRE_LEN],
            pre_r: [0; PRE_LEN],
            pre_idx: 0,
            ap_buf: [0; AP_TOTAL],
            ap_idx: [0; 4],
            fdn_buf: [0; FDN_TOTAL],
            fdn_idx: [0; 8],
            damp: [0.0; 8],
            hp_l: 0.0,
            hp_r: 0.0,
            lfo_a: 0.0,
            lfo_b: 0.25,
            mix: 0.0,
            decay: 0.84,
            damping: 0.35,
        }
    }

    pub fn set_params(&mut self, mix: f32, decay: f32, damping: f32) {
        self.mix = mix.clamp(0.0, 1.0);
        self.decay = decay.clamp(0.0, 0.96);
        self.damping = damping.clamp(0.0, 0.95);
    }

    pub fn reset(&mut self) {
        self.pre_l = [0; PRE_LEN];
        self.pre_r = [0; PRE_LEN];
        self.pre_idx = 0;
        self.ap_buf = [0; AP_TOTAL];
        self.ap_idx = [0; 4];
        self.fdn_buf = [0; FDN_TOTAL];
        self.fdn_idx = [0; 8];
        self.damp = [0.0; 8];
        self.hp_l = 0.0;
        self.hp_r = 0.0;
    }

    #[inline]
    fn read_fdn_interp(&self, line: usize, delay_samples: f32) -> f32 {
        let len = FDN_LENS[line];
        let base = FDN_OFFSETS[line];
        let len_f = len as f32;
        let mut r = (self.fdn_idx[line] as f32) - delay_samples;
        while r < 0.0 {
            r += len_f;
        }
        let i0 = (r as usize) % len;
        let i1 = (i0 + 1) % len;
        let frac = r - (r as usize as f32);
        i16_to_f32(self.fdn_buf[base + i0]) * (1.0 - frac) + i16_to_f32(self.fdn_buf[base + i1]) * frac
    }

    pub fn process_stereo(&mut self, sample_rate: f32, out_l: &mut [f32], out_r: &mut [f32]) {
        if self.mix <= 1e-4 {
            return;
        }
        let sr = sample_rate.max(1000.0);
        let len = out_l.len().min(out_r.len());
        let hp_c = (TAU * 110.0 / sr).clamp(0.002, 0.15);
        let damp_c = (1.0 - self.damping * 0.72).clamp(0.18, 0.96);
        let fb = 0.45 + self.decay * 0.49; // 0.45..0.92 dense lush hall
        let mix = self.mix;
        let dry_g = 1.0 - mix * 0.28;

        for i in 0..len {
            let dry_l = out_l[i];
            let dry_r = out_r[i];

            // 110 Hz low-cut on reverb send so sub-bass stays rock-solid & mud-free
            self.hp_l += (dry_l - self.hp_l) * hp_c;
            self.hp_r += (dry_r - self.hp_r) * hp_c;
            let send_l = dry_l - self.hp_l;
            let send_r = dry_r - self.hp_r;

            // 12 ms stereo pre-delay with smooth soft-knee headroom (prevents i16 hard-clipping on big chords!)
            let pd_l = i16_to_f32(self.pre_l[self.pre_idx]);
            let pd_r = i16_to_f32(self.pre_r[self.pre_idx]);
            self.pre_l[self.pre_idx] = f32_to_i16(libm::tanhf(send_l * 0.55));
            self.pre_r[self.pre_idx] = f32_to_i16(libm::tanhf(send_r * 0.55));
            self.pre_idx = (self.pre_idx + 1) % PRE_LEN;

            // 4-stage prime allpass input diffuser (stages 0,1 on L+R; stages 2,3 cross-diffused)
            let mut diff_l = pd_l;
            let mut diff_r = pd_r;
            let g_ap = 0.60f32;
            for st in 0..4 {
                let base = AP_OFFSETS[st];
                let alen = AP_LENS[st];
                let idx = self.ap_idx[st];
                let buf_out = i16_to_f32(self.ap_buf[base + idx]);
                let inp = if st & 1 == 0 { diff_l } else { diff_r };
                let v = inp + buf_out * g_ap;
                let y = buf_out - v * g_ap;
                self.ap_buf[base + idx] = f32_to_i16(libm::tanhf(v * 0.72));
                self.ap_idx[st] = (idx + 1) % alen;
                if st & 1 == 0 {
                    diff_l = y;
                } else {
                    diff_r = y;
                }
            }

            // Quadrature LFO modulation for Vital/Valhalla shimmer motion
            let mod_a = libm::sinf(self.lfo_a * TAU);
            let mod_b = libm::cosf(self.lfo_b * TAU);
            self.lfo_a = (self.lfo_a + 0.31 / sr) % 1.0;
            self.lfo_b = (self.lfo_b + 0.47 / sr) % 1.0;

            // Read all 8 modulated FDN lines + apply HF air damping
            let mut taps = [0.0f32; 8];
            let mut sum = 0.0f32;
            for k in 0..8 {
                let m = match k & 3 {
                    0 => mod_a,
                    1 => -mod_a,
                    2 => mod_b,
                    _ => -mod_b,
                };
                let d = (FDN_LENS[k] as f32 - 14.0) + m * 9.5;
                let raw = self.read_fdn_interp(k, d);
                self.damp[k] += (raw - self.damp[k]) * damp_c;
                taps[k] = self.damp[k];
                sum += taps[k];
            }

            // 8x8 Householder orthogonal feedback matrix: H*x = x - (2/8)*sum(x)
            let h_term = sum * 0.25;
            for k in 0..8 {
                let inj = if k & 1 == 0 { diff_l } else { diff_r } * 0.35;
                let next = (taps[k] - h_term) * fb + inj;
                let base = FDN_OFFSETS[k];
                let idx = self.fdn_idx[k];
                self.fdn_buf[base + idx] = f32_to_i16(libm::tanhf(next));
                self.fdn_idx[k] = (idx + 1) % FDN_LENS[k];
            }

            // Wide decorrelated stereo hall output
            let wet_l = (taps[0] - taps[2] + taps[4] - taps[6] + 0.35 * (taps[1] - taps[5])) * 0.42;
            let wet_r = (taps[1] - taps[3] + taps[5] - taps[7] - 0.35 * (taps[0] - taps[4])) * 0.42;

            out_l[i] = dry_l * dry_g + wet_l * mix;
            out_r[i] = dry_r * dry_g + wet_r * mix;
        }
    }
}
