//! `extern "C"` ABI readiness types for future embedded C/C++ HAL integration
//! (e.g. STM32Cube / libDaisy) without changing `opensynth-core`.

use crate::expression::VoiceExpression;
use crate::profile::{EngineProfile, PerformanceTier};

/// C-compatible profile selector.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CPerformanceTier {
    HardwareMcu = 0,
    AndroidMobile = 1,
    DesktopUnleashed = 2,
}

impl From<CPerformanceTier> for PerformanceTier {
    fn from(value: CPerformanceTier) -> Self {
        match value {
            CPerformanceTier::HardwareMcu => PerformanceTier::HardwareMcu,
            CPerformanceTier::AndroidMobile => PerformanceTier::AndroidMobile,
            CPerformanceTier::DesktopUnleashed => PerformanceTier::DesktopUnleashed,
        }
    }
}

/// C-callable helper verifying ABI layout for frequency computation from expressive input.
#[no_mangle]
pub extern "C" fn opensynth_expression_freq_hz(expr: VoiceExpression) -> f32 {
    expr.effective_freq_hz()
}

/// C-callable helper returning max voices for a given tier.
#[no_mangle]
pub extern "C" fn opensynth_tier_max_voices(tier: CPerformanceTier, sample_rate: f32) -> u32 {
    EngineProfile::for_tier(tier.into(), sample_rate).max_voices as u32
}
