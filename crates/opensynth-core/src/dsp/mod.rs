//! Unified catalog of all flagship OpenSynth DSP modules.

pub mod analog;
pub mod effectors;
pub mod filter;
pub mod fx;
pub mod master_fx;
pub mod modal;
pub mod modulators;
pub mod osc;
pub mod oversample;

use crate::module::{DspModule, PortBuffers, ProcessContext};
use crate::port::{ParamDescriptor, ParamId, PortDescriptor};

pub use master_fx::MasterHallReverb;
pub use modal::{
    modal_mode_params, modal_mode_spectrum, ModalResonator, MAX_MODAL_MODES,
    MODAL_RESONATOR_PARAMS, MODAL_RESONATOR_PORTS,
};

pub use analog::{
    AnalogPhaser, CombFilter, RingMod, SampleAndHold, ANALOG_PHASER_PARAMS, ANALOG_PHASER_PORTS,
    COMB_FILTER_PARAMS, COMB_FILTER_PORTS, RING_MOD_PARAMS, RING_MOD_PORTS,
    SAMPLE_AND_HOLD_PARAMS, SAMPLE_AND_HOLD_PORTS,
};
pub use effectors::{
    FormantFilter, FreqShifter, GranularCloud, HarmonicExciter, LoFiCrusher, ShimmerPitchDelay,
    StereoEqTilt, TapeSatComp, TremoloAutoPan, FORMANT_FILTER_PARAMS, FORMANT_FILTER_PORTS,
    FREQ_SHIFTER_PARAMS, FREQ_SHIFTER_PORTS, GRANULAR_CLOUD_PARAMS, GRANULAR_CLOUD_PORTS,
    HARMONIC_EXCITER_PARAMS, HARMONIC_EXCITER_PORTS, LOFI_CRUSHER_PARAMS, LOFI_CRUSHER_PORTS,
    SHIMMER_DELAY_PARAMS, SHIMMER_DELAY_PORTS, STEREO_EQ_TILT_PARAMS, STEREO_EQ_TILT_PORTS,
    TAPE_SAT_COMP_PARAMS, TAPE_SAT_COMP_PORTS, TREMOLO_AUTOPAN_PARAMS, TREMOLO_AUTOPAN_PORTS,
};

pub use filter::{MoogLadderFilter, SvfFilter, MOOG_LADDER_PARAMS, MOOG_LADDER_PORTS, SVF_FILTER_PARAMS, SVF_FILTER_PORTS};
pub use fx::{
    BbdChorus, OutputSink, OverdriveWavefolder, StereoDelay, StereoReverb, BBD_CHORUS_PARAMS,
    BBD_CHORUS_PORTS, OUTPUT_SINK_PARAMS, OUTPUT_SINK_PORTS, OVERDRIVE_WAVEFOLDER_PARAMS,
    OVERDRIVE_WAVEFOLDER_PORTS, STEREO_DELAY_PARAMS, STEREO_DELAY_PORTS, STEREO_REVERB_PARAMS,
    STEREO_REVERB_PORTS,
};
pub use modulators::{
    AdsrEnv, AttenuverterMix, ExpressiveInput, Lfo, ADSR_ENV_PARAMS, ADSR_ENV_PORTS,
    ATTENUVERTER_MIX_PARAMS, ATTENUVERTER_MIX_PORTS, EXPRESSIVE_INPUT_PARAMS,
    EXPRESSIVE_INPUT_PORTS, LFO_PARAMS, LFO_PORTS,
};
pub use osc::{
    AnalogOsc, FmOsc, SupersawOsc, WavetableOsc, ANALOG_OSC_PARAMS, ANALOG_OSC_PORTS,
    FM_OSC_PARAMS, FM_OSC_PORTS, SUPERSAW_OSC_PARAMS, SUPERSAW_OSC_PORTS, WAVETABLE_OSC_PARAMS,
    WAVETABLE_OSC_PORTS,
};
pub use oversample::{
    sanitize_oversampling, tube_saturator_transfer, PerVoiceOversampler, TubeSaturator8x,
    TUBE_SATURATOR_8X_PARAMS, TUBE_SATURATOR_8X_PORTS,
};

/// Discriminant for every built-in modular synth component.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ModuleKind {
    AnalogOsc = 0,
    WavetableOsc = 1,
    SupersawOsc = 2,
    FmOsc = 3,
    MoogLadderFilter = 4,
    SvfFilter = 5,
    AdsrEnv = 6,
    Lfo = 7,
    AttenuverterMix = 8,
    ExpressiveInput = 9,
    BbdChorus = 10,
    OverdriveWavefolder = 11,
    StereoDelay = 12,
    OutputSink = 13,
    StereoReverb = 14,
    SampleAndHold = 15,
    RingMod = 16,
    CombFilter = 17,
    AnalogPhaser = 18,
    GranularCloud = 19,
    ShimmerPitchDelay = 20,
    TapeSatComp = 21,
    LoFiCrusher = 22,
    FormantFilter = 23,
    FreqShifter = 24,
    StereoEqTilt = 25,
    TremoloAutoPan = 26,
    HarmonicExciter = 27,
    TubeSaturator8x = 28,
    ModalResonator = 29,
}

pub const ALL_MODULE_KINDS: &[ModuleKind] = &[
    ModuleKind::AnalogOsc,
    ModuleKind::WavetableOsc,
    ModuleKind::SupersawOsc,
    ModuleKind::FmOsc,
    ModuleKind::ModalResonator,
    ModuleKind::MoogLadderFilter,
    ModuleKind::SvfFilter,
    ModuleKind::CombFilter,
    ModuleKind::FormantFilter,
    ModuleKind::AdsrEnv,
    ModuleKind::Lfo,
    ModuleKind::SampleAndHold,
    ModuleKind::AttenuverterMix,
    ModuleKind::ExpressiveInput,
    ModuleKind::RingMod,
    ModuleKind::FreqShifter,
    ModuleKind::AnalogPhaser,
    ModuleKind::BbdChorus,
    ModuleKind::OverdriveWavefolder,
    ModuleKind::TubeSaturator8x,
    ModuleKind::TapeSatComp,
    ModuleKind::HarmonicExciter,
    ModuleKind::LoFiCrusher,
    ModuleKind::StereoEqTilt,
    ModuleKind::TremoloAutoPan,
    ModuleKind::StereoDelay,
    ModuleKind::ShimmerPitchDelay,
    ModuleKind::GranularCloud,
    ModuleKind::StereoReverb,
    ModuleKind::OutputSink,
];

impl ModuleKind {
    pub const fn name(self) -> &'static str {
        match self {
            ModuleKind::AnalogOsc => "AnalogOsc",
            ModuleKind::WavetableOsc => "WavetableOsc",
            ModuleKind::SupersawOsc => "SupersawOsc",
            ModuleKind::FmOsc => "FmOsc",
            ModuleKind::MoogLadderFilter => "MoogLadderFilter",
            ModuleKind::SvfFilter => "SvfFilter",
            ModuleKind::AdsrEnv => "AdsrEnv",
            ModuleKind::Lfo => "Lfo",
            ModuleKind::AttenuverterMix => "AttenuverterMix",
            ModuleKind::ExpressiveInput => "ExpressiveInput",
            ModuleKind::BbdChorus => "BbdChorus",
            ModuleKind::OverdriveWavefolder => "OverdriveWavefolder",
            ModuleKind::StereoDelay => "StereoDelay",
            ModuleKind::StereoReverb => "StereoReverb",
            ModuleKind::SampleAndHold => "SampleAndHold",
            ModuleKind::RingMod => "RingMod",
            ModuleKind::CombFilter => "CombFilter",
            ModuleKind::AnalogPhaser => "AnalogPhaser",
            ModuleKind::GranularCloud => "GranularCloud",
            ModuleKind::ShimmerPitchDelay => "ShimmerPitchDelay",
            ModuleKind::TapeSatComp => "TapeSatComp",
            ModuleKind::LoFiCrusher => "LoFiCrusher",
            ModuleKind::FormantFilter => "FormantFilter",
            ModuleKind::FreqShifter => "FreqShifter",
            ModuleKind::StereoEqTilt => "StereoEqTilt",
            ModuleKind::TremoloAutoPan => "TremoloAutoPan",
            ModuleKind::HarmonicExciter => "HarmonicExciter",
            ModuleKind::TubeSaturator8x => "TubeSaturator8x",
            ModuleKind::ModalResonator => "ModalResonator",
            ModuleKind::OutputSink => "OutputSink",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "AnalogOsc" => Some(ModuleKind::AnalogOsc),
            "WavetableOsc" => Some(ModuleKind::WavetableOsc),
            "SupersawOsc" => Some(ModuleKind::SupersawOsc),
            "FmOsc" => Some(ModuleKind::FmOsc),
            "MoogLadderFilter" => Some(ModuleKind::MoogLadderFilter),
            "SvfFilter" => Some(ModuleKind::SvfFilter),
            "AdsrEnv" => Some(ModuleKind::AdsrEnv),
            "Lfo" => Some(ModuleKind::Lfo),
            "AttenuverterMix" => Some(ModuleKind::AttenuverterMix),
            "ExpressiveInput" => Some(ModuleKind::ExpressiveInput),
            "BbdChorus" => Some(ModuleKind::BbdChorus),
            "OverdriveWavefolder" => Some(ModuleKind::OverdriveWavefolder),
            "StereoDelay" => Some(ModuleKind::StereoDelay),
            "StereoReverb" => Some(ModuleKind::StereoReverb),
            "SampleAndHold" => Some(ModuleKind::SampleAndHold),
            "RingMod" => Some(ModuleKind::RingMod),
            "CombFilter" => Some(ModuleKind::CombFilter),
            "AnalogPhaser" => Some(ModuleKind::AnalogPhaser),
            "GranularCloud" => Some(ModuleKind::GranularCloud),
            "ShimmerPitchDelay" => Some(ModuleKind::ShimmerPitchDelay),
            "TapeSatComp" => Some(ModuleKind::TapeSatComp),
            "LoFiCrusher" => Some(ModuleKind::LoFiCrusher),
            "FormantFilter" => Some(ModuleKind::FormantFilter),
            "FreqShifter" => Some(ModuleKind::FreqShifter),
            "StereoEqTilt" => Some(ModuleKind::StereoEqTilt),
            "TremoloAutoPan" => Some(ModuleKind::TremoloAutoPan),
            "HarmonicExciter" => Some(ModuleKind::HarmonicExciter),
            "TubeSaturator8x" => Some(ModuleKind::TubeSaturator8x),
            "ModalResonator" => Some(ModuleKind::ModalResonator),
            "OutputSink" => Some(ModuleKind::OutputSink),
            _ => None,
        }
    }

    pub const fn ports(self) -> &'static [PortDescriptor] {
        match self {
            ModuleKind::AnalogOsc => ANALOG_OSC_PORTS,
            ModuleKind::WavetableOsc => WAVETABLE_OSC_PORTS,
            ModuleKind::SupersawOsc => SUPERSAW_OSC_PORTS,
            ModuleKind::FmOsc => FM_OSC_PORTS,
            ModuleKind::MoogLadderFilter => MOOG_LADDER_PORTS,
            ModuleKind::SvfFilter => SVF_FILTER_PORTS,
            ModuleKind::AdsrEnv => ADSR_ENV_PORTS,
            ModuleKind::Lfo => LFO_PORTS,
            ModuleKind::AttenuverterMix => ATTENUVERTER_MIX_PORTS,
            ModuleKind::ExpressiveInput => EXPRESSIVE_INPUT_PORTS,
            ModuleKind::BbdChorus => BBD_CHORUS_PORTS,
            ModuleKind::OverdriveWavefolder => OVERDRIVE_WAVEFOLDER_PORTS,
            ModuleKind::StereoDelay => STEREO_DELAY_PORTS,
            ModuleKind::StereoReverb => STEREO_REVERB_PORTS,
            ModuleKind::SampleAndHold => SAMPLE_AND_HOLD_PORTS,
            ModuleKind::RingMod => RING_MOD_PORTS,
            ModuleKind::CombFilter => COMB_FILTER_PORTS,
            ModuleKind::AnalogPhaser => ANALOG_PHASER_PORTS,
            ModuleKind::GranularCloud => GRANULAR_CLOUD_PORTS,
            ModuleKind::ShimmerPitchDelay => SHIMMER_DELAY_PORTS,
            ModuleKind::TapeSatComp => TAPE_SAT_COMP_PORTS,
            ModuleKind::LoFiCrusher => LOFI_CRUSHER_PORTS,
            ModuleKind::FormantFilter => FORMANT_FILTER_PORTS,
            ModuleKind::FreqShifter => FREQ_SHIFTER_PORTS,
            ModuleKind::StereoEqTilt => STEREO_EQ_TILT_PORTS,
            ModuleKind::TremoloAutoPan => TREMOLO_AUTOPAN_PORTS,
            ModuleKind::HarmonicExciter => HARMONIC_EXCITER_PORTS,
            ModuleKind::TubeSaturator8x => TUBE_SATURATOR_8X_PORTS,
            ModuleKind::ModalResonator => MODAL_RESONATOR_PORTS,
            ModuleKind::OutputSink => OUTPUT_SINK_PORTS,
        }
    }

    pub const fn params(self) -> &'static [ParamDescriptor] {
        match self {
            ModuleKind::AnalogOsc => ANALOG_OSC_PARAMS,
            ModuleKind::WavetableOsc => WAVETABLE_OSC_PARAMS,
            ModuleKind::SupersawOsc => SUPERSAW_OSC_PARAMS,
            ModuleKind::FmOsc => FM_OSC_PARAMS,
            ModuleKind::MoogLadderFilter => MOOG_LADDER_PARAMS,
            ModuleKind::SvfFilter => SVF_FILTER_PARAMS,
            ModuleKind::AdsrEnv => ADSR_ENV_PARAMS,
            ModuleKind::Lfo => LFO_PARAMS,
            ModuleKind::AttenuverterMix => ATTENUVERTER_MIX_PARAMS,
            ModuleKind::ExpressiveInput => EXPRESSIVE_INPUT_PARAMS,
            ModuleKind::BbdChorus => BBD_CHORUS_PARAMS,
            ModuleKind::OverdriveWavefolder => OVERDRIVE_WAVEFOLDER_PARAMS,
            ModuleKind::StereoDelay => STEREO_DELAY_PARAMS,
            ModuleKind::StereoReverb => STEREO_REVERB_PARAMS,
            ModuleKind::SampleAndHold => SAMPLE_AND_HOLD_PARAMS,
            ModuleKind::RingMod => RING_MOD_PARAMS,
            ModuleKind::CombFilter => COMB_FILTER_PARAMS,
            ModuleKind::AnalogPhaser => ANALOG_PHASER_PARAMS,
            ModuleKind::GranularCloud => GRANULAR_CLOUD_PARAMS,
            ModuleKind::ShimmerPitchDelay => SHIMMER_DELAY_PARAMS,
            ModuleKind::TapeSatComp => TAPE_SAT_COMP_PARAMS,
            ModuleKind::LoFiCrusher => LOFI_CRUSHER_PARAMS,
            ModuleKind::FormantFilter => FORMANT_FILTER_PARAMS,
            ModuleKind::FreqShifter => FREQ_SHIFTER_PARAMS,
            ModuleKind::StereoEqTilt => STEREO_EQ_TILT_PARAMS,
            ModuleKind::TremoloAutoPan => TREMOLO_AUTOPAN_PARAMS,
            ModuleKind::HarmonicExciter => HARMONIC_EXCITER_PARAMS,
            ModuleKind::TubeSaturator8x => TUBE_SATURATOR_8X_PARAMS,
            ModuleKind::ModalResonator => MODAL_RESONATOR_PARAMS,
            ModuleKind::OutputSink => OUTPUT_SINK_PARAMS,
        }
    }

    pub fn instantiate(self) -> SynthModule {
        match self {
            ModuleKind::AnalogOsc => SynthModule::AnalogOsc(AnalogOsc::default()),
            ModuleKind::WavetableOsc => SynthModule::WavetableOsc(WavetableOsc::default()),
            ModuleKind::SupersawOsc => SynthModule::SupersawOsc(SupersawOsc::default()),
            ModuleKind::FmOsc => SynthModule::FmOsc(FmOsc::default()),
            ModuleKind::MoogLadderFilter => SynthModule::MoogLadderFilter(MoogLadderFilter::default()),
            ModuleKind::SvfFilter => SynthModule::SvfFilter(SvfFilter::default()),
            ModuleKind::AdsrEnv => SynthModule::AdsrEnv(AdsrEnv::default()),
            ModuleKind::Lfo => SynthModule::Lfo(Lfo::default()),
            ModuleKind::AttenuverterMix => SynthModule::AttenuverterMix(AttenuverterMix::default()),
            ModuleKind::ExpressiveInput => SynthModule::ExpressiveInput(ExpressiveInput::default()),
            ModuleKind::BbdChorus => SynthModule::BbdChorus(BbdChorus::default()),
            ModuleKind::OverdriveWavefolder => SynthModule::OverdriveWavefolder(OverdriveWavefolder::default()),
            ModuleKind::StereoDelay => SynthModule::StereoDelay(StereoDelay::default()),
            ModuleKind::StereoReverb => SynthModule::StereoReverb(StereoReverb::default()),
            ModuleKind::SampleAndHold => SynthModule::SampleAndHold(SampleAndHold::default()),
            ModuleKind::RingMod => SynthModule::RingMod(RingMod::default()),
            ModuleKind::CombFilter => SynthModule::CombFilter(CombFilter::default()),
            ModuleKind::AnalogPhaser => SynthModule::AnalogPhaser(AnalogPhaser::default()),
            ModuleKind::GranularCloud => SynthModule::GranularCloud(GranularCloud::default()),
            ModuleKind::ShimmerPitchDelay => SynthModule::ShimmerPitchDelay(ShimmerPitchDelay::default()),
            ModuleKind::TapeSatComp => SynthModule::TapeSatComp(TapeSatComp::default()),
            ModuleKind::LoFiCrusher => SynthModule::LoFiCrusher(LoFiCrusher::default()),
            ModuleKind::FormantFilter => SynthModule::FormantFilter(FormantFilter::default()),
            ModuleKind::FreqShifter => SynthModule::FreqShifter(FreqShifter::default()),
            ModuleKind::StereoEqTilt => SynthModule::StereoEqTilt(StereoEqTilt::default()),
            ModuleKind::TremoloAutoPan => SynthModule::TremoloAutoPan(TremoloAutoPan::default()),
            ModuleKind::HarmonicExciter => SynthModule::HarmonicExciter(HarmonicExciter::default()),
            ModuleKind::TubeSaturator8x => SynthModule::TubeSaturator8x(TubeSaturator8x::default()),
            ModuleKind::ModalResonator => SynthModule::ModalResonator(ModalResonator::default()),
            ModuleKind::OutputSink => SynthModule::OutputSink(OutputSink::default()),
        }
    }
}

/// Concrete zero-alloc enum holding any flagship DSP module.
#[derive(Debug, Clone)]
pub enum SynthModule {
    AnalogOsc(AnalogOsc),
    WavetableOsc(WavetableOsc),
    SupersawOsc(SupersawOsc),
    FmOsc(FmOsc),
    MoogLadderFilter(MoogLadderFilter),
    SvfFilter(SvfFilter),
    AdsrEnv(AdsrEnv),
    Lfo(Lfo),
    AttenuverterMix(AttenuverterMix),
    ExpressiveInput(ExpressiveInput),
    BbdChorus(BbdChorus),
    OverdriveWavefolder(OverdriveWavefolder),
    StereoDelay(StereoDelay),
    StereoReverb(StereoReverb),
    SampleAndHold(SampleAndHold),
    RingMod(RingMod),
    CombFilter(CombFilter),
    AnalogPhaser(AnalogPhaser),
    GranularCloud(GranularCloud),
    ShimmerPitchDelay(ShimmerPitchDelay),
    TapeSatComp(TapeSatComp),
    LoFiCrusher(LoFiCrusher),
    FormantFilter(FormantFilter),
    FreqShifter(FreqShifter),
    StereoEqTilt(StereoEqTilt),
    TremoloAutoPan(TremoloAutoPan),
    HarmonicExciter(HarmonicExciter),
    TubeSaturator8x(TubeSaturator8x),
    ModalResonator(ModalResonator),
    OutputSink(OutputSink),
}

impl SynthModule {
    pub const fn kind(&self) -> ModuleKind {
        match self {
            SynthModule::AnalogOsc(_) => ModuleKind::AnalogOsc,
            SynthModule::WavetableOsc(_) => ModuleKind::WavetableOsc,
            SynthModule::SupersawOsc(_) => ModuleKind::SupersawOsc,
            SynthModule::FmOsc(_) => ModuleKind::FmOsc,
            SynthModule::MoogLadderFilter(_) => ModuleKind::MoogLadderFilter,
            SynthModule::SvfFilter(_) => ModuleKind::SvfFilter,
            SynthModule::AdsrEnv(_) => ModuleKind::AdsrEnv,
            SynthModule::Lfo(_) => ModuleKind::Lfo,
            SynthModule::AttenuverterMix(_) => ModuleKind::AttenuverterMix,
            SynthModule::ExpressiveInput(_) => ModuleKind::ExpressiveInput,
            SynthModule::BbdChorus(_) => ModuleKind::BbdChorus,
            SynthModule::OverdriveWavefolder(_) => ModuleKind::OverdriveWavefolder,
            SynthModule::StereoDelay(_) => ModuleKind::StereoDelay,
            SynthModule::StereoReverb(_) => ModuleKind::StereoReverb,
            SynthModule::SampleAndHold(_) => ModuleKind::SampleAndHold,
            SynthModule::RingMod(_) => ModuleKind::RingMod,
            SynthModule::CombFilter(_) => ModuleKind::CombFilter,
            SynthModule::AnalogPhaser(_) => ModuleKind::AnalogPhaser,
            SynthModule::GranularCloud(_) => ModuleKind::GranularCloud,
            SynthModule::ShimmerPitchDelay(_) => ModuleKind::ShimmerPitchDelay,
            SynthModule::TapeSatComp(_) => ModuleKind::TapeSatComp,
            SynthModule::LoFiCrusher(_) => ModuleKind::LoFiCrusher,
            SynthModule::FormantFilter(_) => ModuleKind::FormantFilter,
            SynthModule::FreqShifter(_) => ModuleKind::FreqShifter,
            SynthModule::StereoEqTilt(_) => ModuleKind::StereoEqTilt,
            SynthModule::TremoloAutoPan(_) => ModuleKind::TremoloAutoPan,
            SynthModule::HarmonicExciter(_) => ModuleKind::HarmonicExciter,
            SynthModule::TubeSaturator8x(_) => ModuleKind::TubeSaturator8x,
            SynthModule::ModalResonator(_) => ModuleKind::ModalResonator,
            SynthModule::OutputSink(_) => ModuleKind::OutputSink,
        }
    }
}

impl DspModule for SynthModule {
    fn set_param(&mut self, param: ParamId, value: f32) {
        match self {
            SynthModule::AnalogOsc(m) => m.set_param(param, value),
            SynthModule::WavetableOsc(m) => m.set_param(param, value),
            SynthModule::SupersawOsc(m) => m.set_param(param, value),
            SynthModule::FmOsc(m) => m.set_param(param, value),
            SynthModule::MoogLadderFilter(m) => m.set_param(param, value),
            SynthModule::SvfFilter(m) => m.set_param(param, value),
            SynthModule::AdsrEnv(m) => m.set_param(param, value),
            SynthModule::Lfo(m) => m.set_param(param, value),
            SynthModule::AttenuverterMix(m) => m.set_param(param, value),
            SynthModule::ExpressiveInput(m) => m.set_param(param, value),
            SynthModule::BbdChorus(m) => m.set_param(param, value),
            SynthModule::OverdriveWavefolder(m) => m.set_param(param, value),
            SynthModule::StereoDelay(m) => m.set_param(param, value),
            SynthModule::StereoReverb(m) => m.set_param(param, value),
            SynthModule::SampleAndHold(m) => m.set_param(param, value),
            SynthModule::RingMod(m) => m.set_param(param, value),
            SynthModule::CombFilter(m) => m.set_param(param, value),
            SynthModule::AnalogPhaser(m) => m.set_param(param, value),
            SynthModule::GranularCloud(m) => m.set_param(param, value),
            SynthModule::ShimmerPitchDelay(m) => m.set_param(param, value),
            SynthModule::TapeSatComp(m) => m.set_param(param, value),
            SynthModule::LoFiCrusher(m) => m.set_param(param, value),
            SynthModule::FormantFilter(m) => m.set_param(param, value),
            SynthModule::FreqShifter(m) => m.set_param(param, value),
            SynthModule::StereoEqTilt(m) => m.set_param(param, value),
            SynthModule::TremoloAutoPan(m) => m.set_param(param, value),
            SynthModule::HarmonicExciter(m) => m.set_param(param, value),
            SynthModule::TubeSaturator8x(m) => m.set_param(param, value),
            SynthModule::ModalResonator(m) => m.set_param(param, value),
            SynthModule::OutputSink(m) => m.set_param(param, value),
        }
    }

    fn reset(&mut self) {
        match self {
            SynthModule::AnalogOsc(m) => m.reset(),
            SynthModule::WavetableOsc(m) => m.reset(),
            SynthModule::SupersawOsc(m) => m.reset(),
            SynthModule::FmOsc(m) => m.reset(),
            SynthModule::MoogLadderFilter(m) => m.reset(),
            SynthModule::SvfFilter(m) => m.reset(),
            SynthModule::AdsrEnv(m) => m.reset(),
            SynthModule::Lfo(m) => m.reset(),
            SynthModule::AttenuverterMix(m) => m.reset(),
            SynthModule::ExpressiveInput(m) => m.reset(),
            SynthModule::BbdChorus(m) => m.reset(),
            SynthModule::OverdriveWavefolder(m) => m.reset(),
            SynthModule::StereoDelay(m) => m.reset(),
            SynthModule::StereoReverb(m) => m.reset(),
            SynthModule::SampleAndHold(m) => m.reset(),
            SynthModule::RingMod(m) => m.reset(),
            SynthModule::CombFilter(m) => m.reset(),
            SynthModule::AnalogPhaser(m) => m.reset(),
            SynthModule::GranularCloud(m) => m.reset(),
            SynthModule::ShimmerPitchDelay(m) => m.reset(),
            SynthModule::TapeSatComp(m) => m.reset(),
            SynthModule::LoFiCrusher(m) => m.reset(),
            SynthModule::FormantFilter(m) => m.reset(),
            SynthModule::FreqShifter(m) => m.reset(),
            SynthModule::StereoEqTilt(m) => m.reset(),
            SynthModule::TremoloAutoPan(m) => m.reset(),
            SynthModule::HarmonicExciter(m) => m.reset(),
            SynthModule::TubeSaturator8x(m) => m.reset(),
            SynthModule::ModalResonator(m) => m.reset(),
            SynthModule::OutputSink(m) => m.reset(),
        }
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        match self {
            SynthModule::AnalogOsc(m) => m.process(ctx, inputs, outputs),
            SynthModule::WavetableOsc(m) => m.process(ctx, inputs, outputs),
            SynthModule::SupersawOsc(m) => m.process(ctx, inputs, outputs),
            SynthModule::FmOsc(m) => m.process(ctx, inputs, outputs),
            SynthModule::MoogLadderFilter(m) => m.process(ctx, inputs, outputs),
            SynthModule::SvfFilter(m) => m.process(ctx, inputs, outputs),
            SynthModule::AdsrEnv(m) => m.process(ctx, inputs, outputs),
            SynthModule::Lfo(m) => m.process(ctx, inputs, outputs),
            SynthModule::AttenuverterMix(m) => m.process(ctx, inputs, outputs),
            SynthModule::ExpressiveInput(m) => m.process(ctx, inputs, outputs),
            SynthModule::BbdChorus(m) => m.process(ctx, inputs, outputs),
            SynthModule::OverdriveWavefolder(m) => m.process(ctx, inputs, outputs),
            SynthModule::StereoDelay(m) => m.process(ctx, inputs, outputs),
            SynthModule::StereoReverb(m) => m.process(ctx, inputs, outputs),
            SynthModule::SampleAndHold(m) => m.process(ctx, inputs, outputs),
            SynthModule::RingMod(m) => m.process(ctx, inputs, outputs),
            SynthModule::CombFilter(m) => m.process(ctx, inputs, outputs),
            SynthModule::AnalogPhaser(m) => m.process(ctx, inputs, outputs),
            SynthModule::GranularCloud(m) => m.process(ctx, inputs, outputs),
            SynthModule::ShimmerPitchDelay(m) => m.process(ctx, inputs, outputs),
            SynthModule::TapeSatComp(m) => m.process(ctx, inputs, outputs),
            SynthModule::LoFiCrusher(m) => m.process(ctx, inputs, outputs),
            SynthModule::FormantFilter(m) => m.process(ctx, inputs, outputs),
            SynthModule::FreqShifter(m) => m.process(ctx, inputs, outputs),
            SynthModule::StereoEqTilt(m) => m.process(ctx, inputs, outputs),
            SynthModule::TremoloAutoPan(m) => m.process(ctx, inputs, outputs),
            SynthModule::HarmonicExciter(m) => m.process(ctx, inputs, outputs),
            SynthModule::TubeSaturator8x(m) => m.process(ctx, inputs, outputs),
            SynthModule::ModalResonator(m) => m.process(ctx, inputs, outputs),
            SynthModule::OutputSink(m) => m.process(ctx, inputs, outputs),
        }
    }
}
