//! Embedded 32-bit RGBA PNG raster sprite atlas for OpenSynth's OmniFX Hybrid UI.
//! All sprites are sliced from the Nano Banana design sheets (`docs/design/omnifx/`)
//! with clean alpha transparency and embedded via `include_bytes!` for zero runtime disk I/O
//! across VST3, CLAP, and Standalone builds.

use nih_plug_egui::egui::{self, ColorImage, TextureHandle, TextureOptions};
use opensynth_core::ModuleKind;

pub const PNG_KNOB_MATTE: &[u8] = include_bytes!("../assets/ui_omnifx/knob_matte.png");
pub const PNG_KNOB_TITANIUM: &[u8] = include_bytes!("../assets/ui_omnifx/knob_titanium.png");
pub const PNG_JACK_IDLE: &[u8] = include_bytes!("../assets/ui_omnifx/jack_idle.png");
pub const PNG_JACK_ACTIVE: &[u8] = include_bytes!("../assets/ui_omnifx/jack_active.png");
pub const PNG_METER_HOUSING: &[u8] = include_bytes!("../assets/ui_omnifx/meter_housing.png");
pub const PNG_LOGO_MARK: &[u8] = include_bytes!("../assets/ui_omnifx/logo_mark.png");

pub const PNG_ICON_OSC: &[u8] = include_bytes!("../assets/ui_omnifx/icon_osc.png");
pub const PNG_ICON_FILTER: &[u8] = include_bytes!("../assets/ui_omnifx/icon_filter.png");
pub const PNG_ICON_HARMONICS: &[u8] = include_bytes!("../assets/ui_omnifx/icon_harmonics.png");
pub const PNG_ICON_SATURATION: &[u8] = include_bytes!("../assets/ui_omnifx/icon_saturation.png");
pub const PNG_ICON_CHORUS: &[u8] = include_bytes!("../assets/ui_omnifx/icon_chorus.png");
pub const PNG_ICON_DELAY: &[u8] = include_bytes!("../assets/ui_omnifx/icon_delay.png");
pub const PNG_ICON_REVERB: &[u8] = include_bytes!("../assets/ui_omnifx/icon_reverb.png");
pub const PNG_ICON_LFO: &[u8] = include_bytes!("../assets/ui_omnifx/icon_lfo.png");
pub const PNG_ICON_ENV: &[u8] = include_bytes!("../assets/ui_omnifx/icon_env.png");
pub const PNG_ICON_ADD: &[u8] = include_bytes!("../assets/ui_omnifx/icon_add.png");
pub const PNG_ICON_MODAL: &[u8] = include_bytes!("../assets/ui_omnifx/icon_modal.png");
pub const PNG_ICON_TUBE8X: &[u8] = include_bytes!("../assets/ui_omnifx/icon_tube8x.png");
pub const PNG_BODY_STRING: &[u8] = include_bytes!("../assets/ui_omnifx/body_string.png");
pub const PNG_BODY_WIND: &[u8] = include_bytes!("../assets/ui_omnifx/body_wind.png");
pub const PNG_BODY_MEMBRANE: &[u8] = include_bytes!("../assets/ui_omnifx/body_membrane.png");
pub const PNG_BODY_SOLID: &[u8] = include_bytes!("../assets/ui_omnifx/body_solid.png");

pub const PNG_MICROFREAK_KEYBOARD: &[u8] =
    include_bytes!("../assets/ui_omnifx/microfreak_keyboard.png");
pub const PNG_PITCH_MOD_PANEL: &[u8] = include_bytes!("../assets/ui_omnifx/pitch_mod_panel.png");

/// All embedded raster sprites with names for automated QA verification.
pub const ALL_EMBEDDED_SPRITES: &[(&str, &[u8])] = &[
    ("knob_matte.png", PNG_KNOB_MATTE),
    ("knob_titanium.png", PNG_KNOB_TITANIUM),
    ("jack_idle.png", PNG_JACK_IDLE),
    ("jack_active.png", PNG_JACK_ACTIVE),
    ("meter_housing.png", PNG_METER_HOUSING),
    ("logo_mark.png", PNG_LOGO_MARK),
    ("icon_osc.png", PNG_ICON_OSC),
    ("icon_filter.png", PNG_ICON_FILTER),
    ("icon_harmonics.png", PNG_ICON_HARMONICS),
    ("icon_saturation.png", PNG_ICON_SATURATION),
    ("icon_chorus.png", PNG_ICON_CHORUS),
    ("icon_delay.png", PNG_ICON_DELAY),
    ("icon_reverb.png", PNG_ICON_REVERB),
    ("icon_lfo.png", PNG_ICON_LFO),
    ("icon_env.png", PNG_ICON_ENV),
    ("icon_add.png", PNG_ICON_ADD),
    ("icon_modal.png", PNG_ICON_MODAL),
    ("icon_tube8x.png", PNG_ICON_TUBE8X),
    ("body_string.png", PNG_BODY_STRING),
    ("body_wind.png", PNG_BODY_WIND),
    ("body_membrane.png", PNG_BODY_MEMBRANE),
    ("body_solid.png", PNG_BODY_SOLID),
    ("microfreak_keyboard.png", PNG_MICROFREAK_KEYBOARD),
    ("pitch_mod_panel.png", PNG_PITCH_MOD_PANEL),
];

/// Decode an embedded RGBA PNG into an `egui::ColorImage`.
pub fn decode_png_color_image(bytes: &[u8]) -> Result<ColorImage, String> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map_err(|e| format!("PNG decode error: {e}"))?;
    let rgba = img.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Ok(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

/// GPU-uploaded raster textures loaded lazily once per `egui::Context`.
pub struct UiRasterAtlas {
    pub knob_matte: TextureHandle,
    pub knob_titanium: TextureHandle,
    pub jack_idle: TextureHandle,
    pub jack_active: TextureHandle,
    pub meter_housing: TextureHandle,
    pub logo_mark: TextureHandle,
    pub icon_osc: TextureHandle,
    pub icon_filter: TextureHandle,
    pub icon_harmonics: TextureHandle,
    pub icon_saturation: TextureHandle,
    pub icon_chorus: TextureHandle,
    pub icon_delay: TextureHandle,
    pub icon_reverb: TextureHandle,
    pub icon_lfo: TextureHandle,
    pub icon_env: TextureHandle,
    pub icon_add: TextureHandle,
    pub icon_modal: TextureHandle,
    pub icon_tube8x: TextureHandle,
    pub body_string: TextureHandle,
    pub body_wind: TextureHandle,
    pub body_membrane: TextureHandle,
    pub body_solid: TextureHandle,
    pub microfreak_keyboard: TextureHandle,
    pub pitch_mod_panel: TextureHandle,
}

impl UiRasterAtlas {
    pub fn load(ctx: &egui::Context) -> Self {
        let load_tex = |name: &str, bytes: &[u8]| -> TextureHandle {
            let img = decode_png_color_image(bytes)
                .unwrap_or_else(|e| panic!("failed to decode embedded sprite '{name}': {e}"));
            ctx.load_texture(name, img, TextureOptions::LINEAR)
        };
        Self {
            knob_matte: load_tex("omnifx_knob_matte", PNG_KNOB_MATTE),
            knob_titanium: load_tex("omnifx_knob_titanium", PNG_KNOB_TITANIUM),
            jack_idle: load_tex("omnifx_jack_idle", PNG_JACK_IDLE),
            jack_active: load_tex("omnifx_jack_active", PNG_JACK_ACTIVE),
            meter_housing: load_tex("omnifx_meter_housing", PNG_METER_HOUSING),
            logo_mark: load_tex("omnifx_logo_mark", PNG_LOGO_MARK),
            icon_osc: load_tex("omnifx_icon_osc", PNG_ICON_OSC),
            icon_filter: load_tex("omnifx_icon_filter", PNG_ICON_FILTER),
            icon_harmonics: load_tex("omnifx_icon_harmonics", PNG_ICON_HARMONICS),
            icon_saturation: load_tex("omnifx_icon_saturation", PNG_ICON_SATURATION),
            icon_chorus: load_tex("omnifx_icon_chorus", PNG_ICON_CHORUS),
            icon_delay: load_tex("omnifx_icon_delay", PNG_ICON_DELAY),
            icon_reverb: load_tex("omnifx_icon_reverb", PNG_ICON_REVERB),
            icon_lfo: load_tex("omnifx_icon_lfo", PNG_ICON_LFO),
            icon_env: load_tex("omnifx_icon_env", PNG_ICON_ENV),
            icon_add: load_tex("omnifx_icon_add", PNG_ICON_ADD),
            icon_modal: load_tex("omnifx_icon_modal", PNG_ICON_MODAL),
            icon_tube8x: load_tex("omnifx_icon_tube8x", PNG_ICON_TUBE8X),
            body_string: load_tex("omnifx_body_string", PNG_BODY_STRING),
            body_wind: load_tex("omnifx_body_wind", PNG_BODY_WIND),
            body_membrane: load_tex("omnifx_body_membrane", PNG_BODY_MEMBRANE),
            body_solid: load_tex("omnifx_body_solid", PNG_BODY_SOLID),
            microfreak_keyboard: load_tex("omnifx_microfreak_keyboard", PNG_MICROFREAK_KEYBOARD),
            pitch_mod_panel: load_tex("omnifx_pitch_mod_panel", PNG_PITCH_MOD_PANEL),
        }
    }

    /// Map any of the 30 OpenSynth `ModuleKind`s to its closest luminous raster icon sprite.
    pub fn icon_for_module(&self, kind: ModuleKind) -> &TextureHandle {
        match kind {
            ModuleKind::AnalogOsc
            | ModuleKind::WavetableOsc
            | ModuleKind::SupersawOsc
            | ModuleKind::FmOsc
            | ModuleKind::RingMod
            | ModuleKind::FreqShifter => &self.icon_osc,
            ModuleKind::ModalResonator => &self.icon_modal,
            ModuleKind::TubeSaturator8x => &self.icon_tube8x,
            ModuleKind::MoogLadderFilter
            | ModuleKind::SvfFilter
            | ModuleKind::CombFilter
            | ModuleKind::FormantFilter
            | ModuleKind::StereoEqTilt => &self.icon_filter,
            ModuleKind::HarmonicExciter => &self.icon_harmonics,
            ModuleKind::OverdriveWavefolder
            | ModuleKind::TapeSatComp
            | ModuleKind::LoFiCrusher => &self.icon_saturation,
            ModuleKind::BbdChorus | ModuleKind::AnalogPhaser | ModuleKind::TremoloAutoPan => {
                &self.icon_chorus
            }
            ModuleKind::StereoDelay | ModuleKind::ShimmerPitchDelay => &self.icon_delay,
            ModuleKind::StereoReverb | ModuleKind::GranularCloud => &self.icon_reverb,
            ModuleKind::Lfo | ModuleKind::SampleAndHold => &self.icon_lfo,
            ModuleKind::AdsrEnv | ModuleKind::AttenuverterMix => &self.icon_env,
            ModuleKind::ExpressiveInput | ModuleKind::OutputSink => &self.icon_osc,
        }
    }

    /// Physical-body icon sprite for `ModalResonator` (`0=String, 1=AirColumn, 2=Membrane, 3=SolidBody`).
    pub fn icon_for_modal_body(&self, body_idx: usize) -> &TextureHandle {
        match body_idx {
            0 => &self.body_string,
            1 => &self.body_wind,
            2 => &self.body_membrane,
            _ => &self.body_solid,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_24_omnifx_unleashed_sprites_decode_with_rgba_alpha() {
        assert_eq!(ALL_EMBEDDED_SPRITES.len(), 24);
        for &(name, bytes) in ALL_EMBEDDED_SPRITES {
            let img = decode_png_color_image(bytes)
                .unwrap_or_else(|e| panic!("sprite {name} failed decode: {e}"));
            assert!(img.size[0] >= 16 && img.size[1] >= 16, "{name} too small");
            // Newly sliced Stage A icons must be 128x128 with transparent corners
            if name.starts_with("body_") || name == "icon_modal.png" || name == "icon_tube8x.png" {
                assert_eq!(img.size, [128, 128], "{name} must be 128x128");
                assert_eq!(img.pixels[0].a(), 0, "{name} top-left corner must be transparent");
            }
        }
    }
}
