//! Adaptive performance tiers across Hardware MCU, Android Mobile, and Desktop.

/// Target hardware performance tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PerformanceTier {
    /// Constrained microcontroller (e.g. STM32H750 / Daisy Seed).
    HardwareMcu = 0,
    /// Mobile ARM device (Android via Oboe).
    AndroidMobile = 1,
    /// Multi-core Desktop workstation (Standalone / VST3 / CLAP).
    DesktopUnleashed = 2,
}

/// Engine resource & quality budget for a given hardware tier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EngineProfile {
    pub tier: PerformanceTier,
    pub sample_rate: f32,
    pub max_voices: usize,
    pub oversampling: u8,
    pub max_nodes: usize,
    pub max_cables: usize,
    pub control_rate_divider: usize,
}

impl EngineProfile {
    pub const fn hardware_mcu(sample_rate: f32) -> Self {
        Self {
            tier: PerformanceTier::HardwareMcu,
            sample_rate,
            max_voices: 6,
            oversampling: 1,
            max_nodes: 24,
            max_cables: 48,
            control_rate_divider: 16,
        }
    }

    pub const fn android_mobile(sample_rate: f32) -> Self {
        Self {
            tier: PerformanceTier::AndroidMobile,
            sample_rate,
            max_voices: 16,
            oversampling: 2,
            max_nodes: 48,
            max_cables: 96,
            control_rate_divider: 8,
        }
    }

    pub const fn desktop_unleashed(sample_rate: f32) -> Self {
        Self {
            tier: PerformanceTier::DesktopUnleashed,
            sample_rate,
            max_voices: 64,
            oversampling: 4,
            max_nodes: 64,
            max_cables: 128,
            control_rate_divider: 1,
        }
    }

    pub const fn for_tier(tier: PerformanceTier, sample_rate: f32) -> Self {
        match tier {
            PerformanceTier::HardwareMcu => Self::hardware_mcu(sample_rate),
            PerformanceTier::AndroidMobile => Self::android_mobile(sample_rate),
            PerformanceTier::DesktopUnleashed => Self::desktop_unleashed(sample_rate),
        }
    }
}
