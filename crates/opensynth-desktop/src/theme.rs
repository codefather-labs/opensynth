//! Multi-skin visual design engine supporting all 6 switchable flagship skins
//! across Desktop VST3/CLAP/Standalone and Android.

use nih_plug_egui::egui::Color32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeKind {
    OmniFxObsidian,
    LiquidGlass,
    Reason3dRack,
    VitalSerumPrecision,
    SwissMinimalist,
    CyberBioluminescent,
    BlackGoldAcrylic,
}

impl ThemeKind {
    pub const ALL: &'static [ThemeKind] = &[
        ThemeKind::OmniFxObsidian,
        ThemeKind::LiquidGlass,
        ThemeKind::Reason3dRack,
        ThemeKind::VitalSerumPrecision,
        ThemeKind::SwissMinimalist,
        ThemeKind::CyberBioluminescent,
        ThemeKind::BlackGoldAcrylic,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            ThemeKind::OmniFxObsidian => "0. OmniFX Obsidian Studio",
            ThemeKind::LiquidGlass => "1. Liquid Glass & Spectral",
            ThemeKind::Reason3dRack => "2. Reason 3D Studio Rack",
            ThemeKind::VitalSerumPrecision => "3. Vital x Serum Precision",
            ThemeKind::SwissMinimalist => "4. Swiss Editorial Minimal",
            ThemeKind::CyberBioluminescent => "5. Cyber Bioluminescent",
            ThemeKind::BlackGoldAcrylic => "6. Black & Gold Acrylic",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CableStyle {
    FiberOpticGlow,
    TactileRubber3D,
    CrispVector,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardStyle {
    FrostedGlass,
    BrushedMetalRack,
    FlatSlate,
    EditorialGrid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnobStyle {
    GlowArc,
    Machined3D,
    VectorPrecision,
    MinimalGeometric,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkinRenderStyle {
    pub cable: CableStyle,
    pub card: CardStyle,
    pub knob: KnobStyle,
    pub is_light: bool,
    pub corner_radius: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeTokens {
    pub bg_canvas: Color32,
    pub card_bg: Color32,
    pub card_border: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub cable_audio: Color32,
    pub cable_cv: Color32,
    pub cable_gate: Color32,
    pub knob_track: Color32,
    pub knob_arc: Color32,
    pub mod_ring: Color32,
    pub scope_trace: Color32,
    pub render: SkinRenderStyle,
}

impl ThemeTokens {
    pub const fn for_kind(kind: ThemeKind) -> Self {
        match kind {
            ThemeKind::OmniFxObsidian => Self {
                bg_canvas: Color32::from_rgb(20, 21, 25),
                card_bg: Color32::from_rgb(28, 30, 36),
                card_border: Color32::from_rgb(46, 49, 56),
                text_primary: Color32::from_rgb(238, 242, 248),
                text_muted: Color32::from_rgb(138, 146, 162),
                accent: Color32::from_rgb(34, 162, 242),
                cable_audio: Color32::from_rgb(56, 189, 248),
                cable_cv: Color32::from_rgb(245, 158, 11),
                cable_gate: Color32::from_rgb(236, 72, 153),
                knob_track: Color32::from_rgb(40, 43, 52),
                knob_arc: Color32::from_rgb(34, 162, 242),
                mod_ring: Color32::from_rgb(245, 158, 11),
                scope_trace: Color32::from_rgb(52, 211, 153),
                render: SkinRenderStyle {
                    cable: CableStyle::FiberOpticGlow,
                    card: CardStyle::FlatSlate,
                    knob: KnobStyle::Machined3D,
                    is_light: false,
                    corner_radius: 8,
                },
            },
            ThemeKind::LiquidGlass => Self {
                bg_canvas: Color32::from_rgb(12, 16, 28),
                card_bg: Color32::from_rgba_premultiplied(28, 38, 60, 215),
                card_border: Color32::from_rgb(98, 178, 255),
                text_primary: Color32::from_rgb(240, 248, 255),
                text_muted: Color32::from_rgb(154, 180, 212),
                accent: Color32::from_rgb(72, 224, 255),
                cable_audio: Color32::from_rgb(72, 224, 255),
                cable_cv: Color32::from_rgb(232, 121, 249),
                cable_gate: Color32::from_rgb(250, 204, 21),
                knob_track: Color32::from_rgb(38, 48, 72),
                knob_arc: Color32::from_rgb(72, 224, 255),
                mod_ring: Color32::from_rgb(232, 121, 249),
                scope_trace: Color32::from_rgb(103, 232, 249),
                render: SkinRenderStyle {
                    cable: CableStyle::FiberOpticGlow,
                    card: CardStyle::FrostedGlass,
                    knob: KnobStyle::GlowArc,
                    is_light: false,
                    corner_radius: 12,
                },
            },
            ThemeKind::Reason3dRack => Self {
                bg_canvas: Color32::from_rgb(24, 24, 26),
                card_bg: Color32::from_rgb(42, 43, 47),
                card_border: Color32::from_rgb(86, 88, 94),
                text_primary: Color32::from_rgb(242, 236, 224),
                text_muted: Color32::from_rgb(168, 162, 152),
                accent: Color32::from_rgb(245, 158, 11),
                cable_audio: Color32::from_rgb(228, 62, 54),
                cable_cv: Color32::from_rgb(245, 185, 42),
                cable_gate: Color32::from_rgb(56, 152, 236),
                knob_track: Color32::from_rgb(24, 25, 28),
                knob_arc: Color32::from_rgb(245, 158, 11),
                mod_ring: Color32::from_rgb(239, 68, 68),
                scope_trace: Color32::from_rgb(251, 191, 36),
                render: SkinRenderStyle {
                    cable: CableStyle::TactileRubber3D,
                    card: CardStyle::BrushedMetalRack,
                    knob: KnobStyle::Machined3D,
                    is_light: false,
                    corner_radius: 4,
                },
            },
            ThemeKind::VitalSerumPrecision => Self {
                bg_canvas: Color32::from_rgb(17, 20, 26),
                card_bg: Color32::from_rgb(28, 32, 42),
                card_border: Color32::from_rgb(58, 66, 84),
                text_primary: Color32::from_rgb(236, 242, 252),
                text_muted: Color32::from_rgb(142, 154, 178),
                accent: Color32::from_rgb(0, 212, 255),
                cable_audio: Color32::from_rgb(0, 212, 255),
                cable_cv: Color32::from_rgb(244, 63, 162),
                cable_gate: Color32::from_rgb(132, 240, 68),
                knob_track: Color32::from_rgb(44, 50, 66),
                knob_arc: Color32::from_rgb(0, 212, 255),
                mod_ring: Color32::from_rgb(132, 240, 68),
                scope_trace: Color32::from_rgb(0, 229, 255),
                render: SkinRenderStyle {
                    cable: CableStyle::CrispVector,
                    card: CardStyle::FlatSlate,
                    knob: KnobStyle::VectorPrecision,
                    is_light: false,
                    corner_radius: 6,
                },
            },
            ThemeKind::SwissMinimalist => Self {
                bg_canvas: Color32::from_rgb(242, 240, 234),
                card_bg: Color32::from_rgb(252, 251, 248),
                card_border: Color32::from_rgb(198, 194, 186),
                text_primary: Color32::from_rgb(22, 24, 28),
                text_muted: Color32::from_rgb(104, 108, 116),
                accent: Color32::from_rgb(255, 76, 24),
                cable_audio: Color32::from_rgb(255, 76, 24),
                cable_cv: Color32::from_rgb(28, 92, 224),
                cable_gate: Color32::from_rgb(16, 164, 116),
                knob_track: Color32::from_rgb(218, 215, 208),
                knob_arc: Color32::from_rgb(255, 76, 24),
                mod_ring: Color32::from_rgb(28, 92, 224),
                scope_trace: Color32::from_rgb(255, 76, 24),
                render: SkinRenderStyle {
                    cable: CableStyle::CrispVector,
                    card: CardStyle::EditorialGrid,
                    knob: KnobStyle::MinimalGeometric,
                    is_light: true,
                    corner_radius: 2,
                },
            },
            ThemeKind::CyberBioluminescent => Self {
                bg_canvas: Color32::from_rgb(9, 10, 22),
                card_bg: Color32::from_rgba_premultiplied(18, 22, 42, 232),
                card_border: Color32::from_rgb(46, 214, 184),
                text_primary: Color32::from_rgb(232, 248, 255),
                text_muted: Color32::from_rgb(138, 158, 198),
                accent: Color32::from_rgb(45, 236, 198),
                cable_audio: Color32::from_rgb(45, 236, 198),
                cable_cv: Color32::from_rgb(168, 85, 247),
                cable_gate: Color32::from_rgb(250, 186, 48),
                knob_track: Color32::from_rgb(28, 32, 58),
                knob_arc: Color32::from_rgb(45, 236, 198),
                mod_ring: Color32::from_rgb(250, 186, 48),
                scope_trace: Color32::from_rgb(45, 236, 198),
                render: SkinRenderStyle {
                    cable: CableStyle::FiberOpticGlow,
                    card: CardStyle::FrostedGlass,
                    knob: KnobStyle::GlowArc,
                    is_light: false,
                    corner_radius: 10,
                },
            },
            ThemeKind::BlackGoldAcrylic => Self {
                bg_canvas: Color32::from_rgb(12, 13, 16),
                card_bg: Color32::from_rgba_premultiplied(21, 22, 27, 225),
                card_border: Color32::from_rgb(196, 158, 72),
                text_primary: Color32::from_rgb(245, 238, 220),
                text_muted: Color32::from_rgb(168, 152, 118),
                accent: Color32::from_rgb(232, 190, 92),
                cable_audio: Color32::from_rgb(232, 190, 92),
                cable_cv: Color32::from_rgb(45, 212, 160),
                cable_gate: Color32::from_rgb(245, 130, 64),
                knob_track: Color32::from_rgb(36, 38, 44),
                knob_arc: Color32::from_rgb(232, 190, 92),
                mod_ring: Color32::from_rgb(45, 212, 160),
                scope_trace: Color32::from_rgb(232, 190, 92),
                render: SkinRenderStyle {
                    cable: CableStyle::FiberOpticGlow,
                    card: CardStyle::FrostedGlass,
                    knob: KnobStyle::Machined3D,
                    is_light: false,
                    corner_radius: 8,
                },
            },
        }
    }
}
