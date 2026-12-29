//! Anti-aliased oscillators: AnalogOsc (PolyBLEP + drift), WavetableOsc, SupersawOsc (JP-8000), FmOsc (Thru-Zero).

use core::f32::consts::TAU;

use crate::module::{DspModule, PortBuffers, ProcessContext};
use crate::port::{ParamDescriptor, ParamId, PortDescriptor, PortDirection, PortId, PortKind};

#[inline]
fn poly_blep(t: f32, dt: f32) -> f32 {
    if dt <= 1e-7 {
        return 0.0;
    }
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

#[inline]
fn pitch_cv_to_hz(base_hz: f32, pitch_cv_oct: f32, detune_semitones: f32) -> f32 {
    let oct = pitch_cv_oct + detune_semitones / 12.0;
    let hz = base_hz * libm::powf(2.0, oct.clamp(-6.0, 8.0));
    hz.clamp(8.0, 20_000.0)
}

// ============================================================================
// 1. AnalogOsc (PolyBLEP Saw/Square/Tri + Sub-Osc + Per-Voice Analog Drift)
// ============================================================================

pub static ANALOG_OSC_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "pitch_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "detune_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "pw_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "sub_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static ANALOG_OSC_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "waveform", min: 0.0, max: 2.0, default: 0.0, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(1), name: "detune", min: -24.0, max: 24.0, default: 0.0, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(2), name: "pulse_width", min: 0.05, max: 0.95, default: 0.5, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(3), name: "sub_mix", min: 0.0, max: 1.0, default: 0.25, cv_input_port: PortId(3) },
    ParamDescriptor { id: ParamId(4), name: "drift", min: 0.0, max: 1.0, default: 0.15, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(5), name: "pwm_auto", min: 0.0, max: 1.0, default: 0.0, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(6), name: "fatness", min: 0.0, max: 1.0, default: 0.25, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(7), name: "noise", min: 0.0, max: 1.0, default: 0.0, cv_input_port: PortId(3) },
];

#[derive(Debug, Clone)]
pub struct AnalogOsc {
    phase: f32,
    phase_b: f32,
    phase_c: f32,
    sub_phase: f32,
    drift_phase: f32,
    pwm_phase: f32,
    tri_integrator: f32,
    noise_rng: u32,
    pink_lp: f32,
    sm_waveform: f32,
    sm_detune: f32,
    sm_pw: f32,
    pub waveform: f32, // 0=Saw, 1=Square, 2=Tri
    pub detune_semi: f32,
    pub pulse_width: f32,
    pub sub_mix: f32,
    pub drift_amount: f32,
    pub pwm_auto: f32, // >= 0.5 enables continuous slow auto-sweep of pulse_width (0.05 <-> 0.95)
    pub fatness: f32,  // Symmetric +/- detuned 3-VCO analog unison thickness
    pub noise: f32,    // Minimoog warm pink-tinted analog noise mix
}

impl Default for AnalogOsc {
    fn default() -> Self {
        Self {
            phase: 0.0,
            phase_b: 0.37,
            phase_c: 0.63,
            sub_phase: 0.0,
            drift_phase: 0.17,
            pwm_phase: 0.0,
            tri_integrator: 0.0,
            noise_rng: 0x6D2B_79F5,
            pink_lp: 0.0,
            sm_waveform: 0.0,
            sm_detune: 0.0,
            sm_pw: 0.5,
            waveform: 0.0,
            detune_semi: 0.0,
            pulse_width: 0.5,
            sub_mix: 0.25,
            drift_amount: 0.15,
            pwm_auto: 0.0,
            fatness: 0.25,
            noise: 0.0,
        }
    }
}

impl AnalogOsc {
    /// Deterministic golden-ratio initial phase per voice slot for organic free-running analog chords.
    pub fn seed_voice_phase(&mut self, voice_idx: usize) {
        let g = ((voice_idx as f32) * 0.618_034) % 1.0;
        self.phase = g;
        self.phase_b = (g + 0.37) % 1.0;
        self.phase_c = (g + 0.63) % 1.0;
        self.sub_phase = (g * 0.5) % 1.0;
        self.drift_phase = (0.17 + g * 0.73) % 1.0;
    }
}

impl DspModule for AnalogOsc {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.waveform = value.clamp(0.0, 2.0),
            1 => self.detune_semi = value.clamp(-24.0, 24.0),
            2 => self.pulse_width = value.clamp(0.05, 0.95),
            3 => self.sub_mix = value.clamp(0.0, 1.0),
            4 => self.drift_amount = value.clamp(0.0, 1.0),
            5 => self.pwm_auto = value.clamp(0.0, 1.0),
            6 => self.fatness = value.clamp(0.0, 1.0),
            7 => self.noise = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.phase = 0.0;
        self.phase_b = 0.37;
        self.phase_c = 0.63;
        self.sub_phase = 0.0;
        self.tri_integrator = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let base_hz = ctx.expression.effective_freq_hz();
        let pitch_cv = inputs.port(PortId(0));
        let detune_cv = inputs.port(PortId(1));
        let pw_cv = inputs.port(PortId(2));
        let sub_cv = inputs.port(PortId(3));
        let out = outputs.port_mut(PortId(4));

        let smooth = (120.0 / sr).min(0.25);

        for i in 0..len {
            // Silky analog potentiometer smoothing (zero zipper noise on manual drag or AUTO sweep)
            self.sm_waveform += (self.waveform - self.sm_waveform) * smooth;
            self.sm_detune += (self.detune_semi - self.sm_detune) * smooth;
            self.sm_pw += (self.pulse_width - self.sm_pw) * smooth;

            // Subtle slow analog pitch drift (~0.4 Hz, +/- 6 cents at max)
            self.drift_phase = (self.drift_phase + 0.43 / sr) % 1.0;
            let drift_semi = libm::sinf(self.drift_phase * TAU) * 0.06 * self.drift_amount;
            let hz = pitch_cv_to_hz(base_hz, pitch_cv[i], self.sm_detune + detune_cv[i] * 12.0 + drift_semi);
            let dt = (hz / sr).min(0.45);
            let base_pw = if self.pwm_auto >= 0.5 {
                // Smooth infinite slow sweep between 0.05 and 0.95 (~0.22 Hz = ~4.5s full cycle)
                self.pwm_phase = (self.pwm_phase + 0.22 / sr) % 1.0;
                0.5 - 0.45 * libm::cosf(self.pwm_phase * TAU)
            } else {
                self.sm_pw
            };
            let pw = (base_pw + pw_cv[i] * 0.4).clamp(0.05, 0.95);

            // PolyBLEP saw
            let saw = (2.0 * self.phase - 1.0) - poly_blep(self.phase, dt);
            // PolyBLEP square
            let mut sq = if self.phase < pw { 1.0 } else { -1.0 };
            sq += poly_blep(self.phase, dt);
            let shifted = (self.phase - pw + 1.0) % 1.0;
            sq -= poly_blep(shifted, dt);
            // Leaky-integrated triangle from square
            self.tri_integrator = dt * 4.0 * sq + (1.0 - dt * 2.0) * self.tri_integrator;
            let tri = self.tri_integrator.clamp(-1.0, 1.0);

            let wf = self.sm_waveform;
            let main_sig = if wf < 1.0 {
                saw * (1.0 - wf) + sq * wf
            } else {
                let w = wf - 1.0;
                sq * (1.0 - w) + tri * w
            };

            // Symmetric +/- detuned twin analog VCOs (center stays dead-on in tune while sounding huge & warm)
            let fat_det = 0.002 + self.fatness * 0.009;
            let dt_b = (dt * (1.0 + fat_det)).min(0.45);
            let dt_c = (dt * (1.0 - fat_det)).min(0.45);
            let saw_b = (2.0 * self.phase_b - 1.0) - poly_blep(self.phase_b, dt_b);
            let mut sq_b = if self.phase_b < pw { 1.0 } else { -1.0 };
            sq_b += poly_blep(self.phase_b, dt_b);
            sq_b -= poly_blep((self.phase_b - pw + 1.0) % 1.0, dt_b);
            let twin_b = if wf < 1.0 {
                saw_b * (1.0 - wf) + sq_b * wf
            } else {
                sq_b
            };

            let saw_c = (2.0 * self.phase_c - 1.0) - poly_blep(self.phase_c, dt_c);
            let mut sq_c = if self.phase_c < pw { 1.0 } else { -1.0 };
            sq_c += poly_blep(self.phase_c, dt_c);
            sq_c -= poly_blep((self.phase_c - pw + 1.0) % 1.0, dt_c);
            let twin_c = if wf < 1.0 {
                saw_c * (1.0 - wf) + sq_c * wf
            } else {
                sq_c
            };

            let fat_mix = self.fatness * 0.65;
            let osc_sig = (main_sig + (twin_b + twin_c) * 0.5 * fat_mix) / (1.0 + fat_mix * 0.55);

            // Sub-oscillator (-1 octave square)
            let sub_dt = dt * 0.5;
            let mut sub = if self.sub_phase < 0.5 { 1.0 } else { -1.0 };
            sub += poly_blep(self.sub_phase, sub_dt);
            sub -= poly_blep((self.sub_phase + 0.5) % 1.0, sub_dt);

            // Warm pink-tinted analog noise generator (Minimoog style)
            let mut x = self.noise_rng;
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            self.noise_rng = x;
            let white = ((x as f32) / (u32::MAX as f32)) * 2.0 - 1.0;
            self.pink_lp = self.pink_lp * 0.72 + white * 0.28;
            let noise_sig = self.pink_lp * self.noise * 0.55;

            let smix = (self.sub_mix + sub_cv[i]).clamp(0.0, 1.0);
            out[i] = (osc_sig * (1.0 - 0.5 * smix) + sub * 0.65 * smix + noise_sig).clamp(-1.5, 1.5);

            self.phase += dt;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
            }
            self.phase_b += dt_b;
            if self.phase_b >= 1.0 {
                self.phase_b -= 1.0;
            }
            self.phase_c += dt_c;
            if self.phase_c >= 1.0 {
                self.phase_c -= 1.0;
            }
            self.sub_phase += sub_dt;
            if self.sub_phase >= 1.0 {
                self.sub_phase -= 1.0;
            }
        }
    }
}

// ============================================================================
// 2. WavetableOsc (Massive-Grade 8-Frame Spectral/Formant/Sync/Growl + Bend + 7v Stereo Unison + Sub)
// ============================================================================

pub static WAVETABLE_OSC_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "pitch_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "morph_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "unison_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "audio_out_l", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(4), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static WAVETABLE_OSC_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "morph", min: 0.0, max: 1.0, default: 0.42, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(1), name: "unison_detune", min: 0.0, max: 1.0, default: 0.38, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(2), name: "detune", min: -24.0, max: 24.0, default: 0.0, cv_input_port: PortId(0) },
    ParamDescriptor { id: ParamId(3), name: "bend", min: -1.0, max: 1.0, default: 0.0, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(4), name: "sub_mix", min: 0.0, max: 1.0, default: 0.30, cv_input_port: PortId(2) },
];

const WT_UNISON_VOICES: usize = 7;
const WT_UNISON_OFFSETS: [f32; WT_UNISON_VOICES] = [-1.0, -0.62, -0.28, 0.0, 0.28, 0.62, 1.0];
const WT_INIT_PHASES: [f32; WT_UNISON_VOICES] = [0.0, 0.143, 0.382, 0.618, 0.771, 0.236, 0.891];
const WT_UNISON_PAN_L: [f32; WT_UNISON_VOICES] = [0.95, 0.80, 0.62, 0.50, 0.38, 0.20, 0.05];

#[derive(Debug, Clone)]
pub struct WavetableOsc {
    phases: [f32; WT_UNISON_VOICES],
    sub_phase: f32,
    sm_morph: f32,
    sm_bend: f32,
    pub morph: f32,
    pub unison_detune: f32,
    pub detune_semi: f32,
    pub bend: f32,
    pub sub_mix: f32,
}

impl Default for WavetableOsc {
    fn default() -> Self {
        Self {
            phases: WT_INIT_PHASES,
            sub_phase: 0.0,
            sm_morph: 0.42,
            sm_bend: 0.0,
            morph: 0.42,
            unison_detune: 0.38,
            detune_semi: 0.0,
            bend: 0.0,
            sub_mix: 0.30,
        }
    }
}

impl WavetableOsc {
    /// Deterministic golden-ratio initial phase per voice slot so chords never phase-lock.
    pub fn seed_voice_phase(&mut self, voice_idx: usize) {
        let g = ((voice_idx as f32) * 0.618_034) % 1.0;
        for k in 0..WT_UNISON_VOICES {
            self.phases[k] = (WT_INIT_PHASES[k] + g) % 1.0;
        }
        self.sub_phase = (g * 0.5) % 1.0;
    }

    /// Evaluate one of 8 Massive-grade spectral/formant/sync/growl frames at warped phase `ph` in `[0, 1)`.
    #[inline]
    fn eval_frame(frame: usize, ph: f32, dt: f32) -> f32 {
        let p = ph * TAU;
        match frame {
            // 0: Deep Sub-Sine with subtle 2nd-harmonic warmth
            0 => libm::sinf(p) * 0.90 + libm::sinf(2.0 * p) * 0.14,
            // 1: Rich PolyBLEP Analog Saw
            1 => (2.0 * ph - 1.0) - poly_blep(ph, dt),
            // 2: Biting Acid PWM Square (28% pulse width)
            2 => {
                let pw = 0.28;
                let mut sq = if ph < pw { 1.0 } else { -1.0 };
                sq += poly_blep(ph, dt);
                sq -= poly_blep((ph - pw + 1.0) % 1.0, dt);
                sq * 0.88
            }
            // 3: Massive "Modern Talking" Vocal Formant (windowed dual-formant carrier)
            3 => {
                let win = 0.5 - 0.5 * libm::cosf(p);
                let f_low = libm::sinf(5.0 * p);
                let f_hi = libm::sinf(9.0 * p + 0.4);
                (0.32 * libm::sinf(p) + win * (0.62 * f_low + 0.34 * f_hi)).clamp(-1.2, 1.2)
            }
            // 4: Anti-Aliased Hard-Sync Screamer (2.85x slave saw + PolyBLEP on slave & master reset)
            4 => {
                let ratio = 2.85f32;
                let slave_dt = (dt * ratio).min(0.45);
                let slave = (ph * ratio) % 1.0;
                let mut s = (2.0 * slave - 1.0) - poly_blep(slave, slave_dt);
                // Smooth master-cycle reset anti-aliasing
                s -= poly_blep(ph, dt) * 0.65;
                let win = 1.0 - ph * 0.25;
                (s * win).clamp(-1.2, 1.2)
            }
            // 5: Neuro Reese Growl (2x oversampled asymmetric FM-bent mid-bass spectrum)
            5 => {
                let eval_neuro = |x: f32| -> f32 {
                    let px = x * TAU;
                    let fm = libm::sinf(px + 1.85 * libm::sinf(2.0 * px + 0.7 * libm::sinf(3.0 * px)));
                    let sub_edge = libm::sinf(px) * 0.45 + libm::sinf(3.0 * px) * 0.25;
                    libm::tanhf((fm * 0.9 + sub_edge) * 1.45)
                };
                let ph2 = (ph + dt * 0.5) % 1.0;
                0.5 * (eval_neuro(ph) + eval_neuro(ph2))
            }
            // 6: Crystalline FM Glass Bell
            6 => {
                let car = libm::sinf(p + 1.35 * libm::sinf(3.5 * p));
                let shimmer = 0.35 * libm::sinf(5.0 * p + 0.8 * libm::sinf(2.0 * p));
                (car * 0.78 + shimmer).clamp(-1.2, 1.2)
            }
            // 7: Anti-Aliased 2x Oversampled Wavefolded Tearout
            _ => {
                let eval_fold = |x: f32| -> f32 {
                    let px = x * TAU;
                    let saw = (2.0 * x - 1.0) - poly_blep(x, dt);
                    let folded = libm::sinf(saw * 3.8 + 0.35 * libm::sinf(2.0 * px));
                    libm::tanhf(folded * 1.65)
                };
                let ph2 = (ph + dt * 0.5) % 1.0;
                0.5 * (eval_fold(ph) + eval_fold(ph2))
            }
        }
    }

    /// Smoothly morph across all 8 frames with Massive-style real-time phase-distortion `bend`.
    #[inline]
    pub fn eval_table_warped(phase: f32, morph: f32, bend: f32, dt: f32) -> f32 {
        // Massive Bend +/- phase warp (#![no_std]-safe wrap into [0, 1))
        let mut warped = phase + bend.clamp(-1.0, 1.0) * 0.22 * libm::sinf(phase * TAU);
        if warped < 0.0 {
            warped += 1.0;
        } else if warped >= 1.0 {
            warped -= 1.0;
        }
        let scaled = morph.clamp(0.0, 1.0) * 7.0;
        let idx0 = (scaled as usize).min(6);
        let idx1 = idx0 + 1;
        let frac = scaled - (idx0 as f32);
        let a = Self::eval_frame(idx0, warped, dt);
        let b = Self::eval_frame(idx1, warped, dt);
        a * (1.0 - frac) + b * frac
    }
}

impl DspModule for WavetableOsc {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.morph = value.clamp(0.0, 1.0),
            1 => self.unison_detune = value.clamp(0.0, 1.0),
            2 => self.detune_semi = value.clamp(-24.0, 24.0),
            3 => self.bend = value.clamp(-1.0, 1.0),
            4 => self.sub_mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.phases = WT_INIT_PHASES;
        self.sub_phase = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let base_hz = ctx.expression.effective_freq_hz();
        let pitch_cv = inputs.port(PortId(0));
        let morph_cv = inputs.port(PortId(1));
        let uni_cv = inputs.port(PortId(2));
        let smooth = (140.0 / sr).min(0.25);

        for i in 0..len {
            self.sm_morph += (self.morph - self.sm_morph) * smooth;
            self.sm_bend += (self.bend - self.sm_bend) * smooth;

            let hz = pitch_cv_to_hz(base_hz, pitch_cv[i], self.detune_semi);
            let morph = (self.sm_morph + morph_cv[i]).clamp(0.0, 1.0);
            let uni = (self.unison_detune + uni_cv[i]).clamp(0.0, 1.0);
            // Non-linear detune curve: lush stereo shimmer while staying rock-solid in tune on chords & leads
            let spread = uni * uni * 0.012 + uni * 0.002;

            let mut acc_l = 0.0f32;
            let mut acc_r = 0.0f32;
            for k in 0..WT_UNISON_VOICES {
                let dt = (hz * (1.0 + WT_UNISON_OFFSETS[k] * spread) / sr).min(0.45);
                let s = Self::eval_table_warped(self.phases[k], morph, self.sm_bend, dt);
                self.phases[k] += dt;
                if self.phases[k] >= 1.0 {
                    self.phases[k] -= 1.0;
                }
                let pl = WT_UNISON_PAN_L[k];
                let pr = 1.0 - pl;
                let w = if k == 3 { 0.44 } else { 0.28 };
                acc_l += s * w * (0.35 + pl * 0.65);
                acc_r += s * w * (0.35 + pr * 0.65);
            }

            // Clean -1 octave sub-oscillator (pure sine + slight triangle weight for chest-rattling bass)
            let sub_dt = (hz * 0.5 / sr).min(0.45);
            let sub_sig = libm::sinf(self.sub_phase * TAU) * 0.85
                + libm::sinf(self.sub_phase * TAU * 2.0) * 0.15;
            self.sub_phase += sub_dt;
            if self.sub_phase >= 1.0 {
                self.sub_phase -= 1.0;
            }

            let sm = self.sub_mix;
            let main_gain = 1.0 - sm * 0.25;
            outputs.port_mut(PortId(3))[i] = (acc_l * main_gain + sub_sig * sm * 0.65).clamp(-1.5, 1.5);
            outputs.port_mut(PortId(4))[i] = (acc_r * main_gain + sub_sig * sm * 0.65).clamp(-1.5, 1.5);
        }
    }
}

// ============================================================================
// 3. SupersawOsc (Roland JP-8000 7-Saw Detuned Stack)
// ============================================================================

pub static SUPERSAW_OSC_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "pitch_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "detune_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "mix_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "audio_out_l", kind: PortKind::Audio, direction: PortDirection::Output },
    PortDescriptor { id: PortId(4), name: "audio_out_r", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static SUPERSAW_OSC_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "detune", min: 0.0, max: 1.0, default: 0.45, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(1), name: "mix", min: 0.0, max: 1.0, default: 0.75, cv_input_port: PortId(2) },
];

const JP_DETUNE_OFFSETS: [f32; 7] = [
    -0.11002313,
    -0.06288439,
    -0.01952356,
    0.0,
    0.01991221,
    0.06216538,
    0.10745242,
];

#[derive(Debug, Clone)]
pub struct SupersawOsc {
    phases: [f32; 7],
    pub detune: f32,
    pub mix: f32,
}

impl Default for SupersawOsc {
    fn default() -> Self {
        Self {
            phases: [0.0, 0.14, 0.29, 0.43, 0.57, 0.71, 0.86],
            detune: 0.45,
            mix: 0.75,
        }
    }
}

impl SupersawOsc {
    /// Deterministic golden-ratio initial phase per voice slot for lush non-cancelling polyphonic chords.
    pub fn seed_voice_phase(&mut self, voice_idx: usize) {
        let g = ((voice_idx as f32) * 0.618_034) % 1.0;
        let base = [0.0, 0.14, 0.29, 0.43, 0.57, 0.71, 0.86];
        for k in 0..7 {
            self.phases[k] = (base[k] + g) % 1.0;
        }
    }
}

impl DspModule for SupersawOsc {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.detune = value.clamp(0.0, 1.0),
            1 => self.mix = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.phases = [0.0, 0.14, 0.29, 0.43, 0.57, 0.71, 0.86];
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let base_hz = ctx.expression.effective_freq_hz();
        let pitch_cv = inputs.port(PortId(0));
        let det_cv = inputs.port(PortId(1));
        let mix_cv = inputs.port(PortId(2));

        for i in 0..len {
            let hz = pitch_cv_to_hz(base_hz, pitch_cv[i], 0.0);
            let det = (self.detune + det_cv[i]).clamp(0.0, 1.0);
            // Authentic JP-8000 / Virus / Sylenth1 spread: ~6..36 cents max (tight, creamy, always in tune)
            let det_curve = det * det * 0.16 + det * 0.03;
            let side_mix = (self.mix + mix_cv[i]).clamp(0.0, 1.0);

            let mut sum_l = 0.0f32;
            let mut sum_r = 0.0f32;
            for k in 0..7 {
                let dt = (hz * (1.0 + JP_DETUNE_OFFSETS[k] * det_curve) / sr).min(0.45);
                let saw = (2.0 * self.phases[k] - 1.0) - poly_blep(self.phases[k], dt);
                self.phases[k] += dt;
                if self.phases[k] >= 1.0 {
                    self.phases[k] -= 1.0;
                }
                if k == 3 {
                    sum_l += saw * 0.42;
                    sum_r += saw * 0.42;
                } else {
                    let pan = (k as f32) / 6.0; // 0.0=left .. 1.0=right
                    sum_l += saw * side_mix * (1.0 - pan * 0.65) * 0.24;
                    sum_r += saw * side_mix * (0.35 + pan * 0.65) * 0.24;
                }
            }
            outputs.port_mut(PortId(3))[i] = sum_l.clamp(-1.5, 1.5);
            outputs.port_mut(PortId(4))[i] = sum_r.clamp(-1.5, 1.5);
        }
    }
}

// ============================================================================
// 4. FmOsc (Thru-Zero FM / Phase Modulation with external audio-rate FM)
// ============================================================================

pub static FM_OSC_PORTS: &[PortDescriptor] = &[
    PortDescriptor { id: PortId(0), name: "pitch_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(1), name: "ratio_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(2), name: "index_cv", kind: PortKind::Cv, direction: PortDirection::Input },
    PortDescriptor { id: PortId(3), name: "ext_fm_in", kind: PortKind::Audio, direction: PortDirection::Input },
    PortDescriptor { id: PortId(4), name: "audio_out", kind: PortKind::Audio, direction: PortDirection::Output },
];

pub static FM_OSC_PARAMS: &[ParamDescriptor] = &[
    ParamDescriptor { id: ParamId(0), name: "ratio", min: 0.25, max: 12.0, default: 2.0, cv_input_port: PortId(1) },
    ParamDescriptor { id: ParamId(1), name: "index", min: 0.0, max: 8.0, default: 1.5, cv_input_port: PortId(2) },
    ParamDescriptor { id: ParamId(2), name: "feedback", min: 0.0, max: 1.0, default: 0.1, cv_input_port: PortId(2) },
];

#[derive(Debug, Clone)]
pub struct FmOsc {
    carrier_phase: f32,
    mod_phase: f32,
    last_mod: f32,
    pub ratio: f32,
    pub index: f32,
    pub feedback: f32,
}

impl Default for FmOsc {
    fn default() -> Self {
        Self {
            carrier_phase: 0.0,
            mod_phase: 0.0,
            last_mod: 0.0,
            ratio: 2.0,
            index: 1.5,
            feedback: 0.1,
        }
    }
}

impl FmOsc {
    /// Deterministic golden-ratio initial phase per voice slot.
    pub fn seed_voice_phase(&mut self, voice_idx: usize) {
        let g = ((voice_idx as f32) * 0.618_034) % 1.0;
        self.carrier_phase = g;
        self.mod_phase = (g * 0.5) % 1.0;
    }
}

impl DspModule for FmOsc {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match param.0 {
            0 => self.ratio = value.clamp(0.25, 12.0),
            1 => self.index = value.clamp(0.0, 8.0),
            2 => self.feedback = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.carrier_phase = 0.0;
        self.mod_phase = 0.0;
        self.last_mod = 0.0;
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        let sr = ctx.sample_rate.max(1000.0);
        let base_hz = ctx.expression.effective_freq_hz();
        let pitch_cv = inputs.port(PortId(0));
        let ratio_cv = inputs.port(PortId(1));
        let index_cv = inputs.port(PortId(2));
        let ext_fm = inputs.port(PortId(3));
        let out = outputs.port_mut(PortId(4));

        for i in 0..len {
            let hz = pitch_cv_to_hz(base_hz, pitch_cv[i], 0.0);
            let ratio = (self.ratio + ratio_cv[i] * 4.0).clamp(0.25, 16.0);
            let index = (self.index + index_cv[i] * 4.0).clamp(0.0, 12.0);

            let mod_sig = libm::sinf(self.mod_phase * TAU + self.last_mod * self.feedback);
            self.last_mod = mod_sig;

            let total_pm = mod_sig * index + ext_fm[i] * 2.5;
            out[i] = libm::sinf(self.carrier_phase * TAU + total_pm);

            self.carrier_phase = (self.carrier_phase + (hz / sr).min(0.45)) % 1.0;
            self.mod_phase = (self.mod_phase + ((hz * ratio) / sr).min(0.45)) % 1.0;
        }
    }
}
