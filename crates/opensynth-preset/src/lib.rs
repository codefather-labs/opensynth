//! Portable `.osynth` preset schema, bidirectional graph conversion, tier validator, and factory bank.

pub mod factory;
pub mod legends;
pub mod library;
pub mod m4_presets;
pub mod unleashed;

use opensynth_core::{
    Cable, EngineProfile, GraphCompiler, GraphError, ModuleKind, NodeId, ParamId, PatchBlueprint,
    PortId,
};
use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u32 = 1;

pub const PRESET_CATEGORIES: [&str; 11] = [
    "Legends & Hits",
    "Bass & Sub",
    "Growl & Neuro",
    "Leads & Solos",
    "Pads & Atmos",
    "Keys & Brass",
    "Plucks & Arps",
    "Bells & Glass",
    "Chords & Stabs",
    "FX & Sci-Fi",
    "MPE & Expressive",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PresetMetadata {
    pub name: String,
    #[serde(default)]
    pub category: String,
    pub author: String,
    pub tags: Vec<String>,
    /// Recommended polyphony requested by the patch author (clamped by EngineProfile on smaller tiers).
    pub desired_voices: usize,
    /// Optional target hint ("desktop", "android", "mcu").
    pub target_hint: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PresetParam {
    pub id: u8,
    pub value: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PresetModule {
    pub id: u16,
    pub kind: String,
    pub params: Vec<PresetParam>,
    /// Optional 2D rack position for Reason-style visual patcher UI.
    #[serde(default)]
    pub ui_pos: [f32; 2],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PresetCable {
    pub from_node: u16,
    pub from_port: u8,
    pub to_node: u16,
    pub to_port: u8,
    pub amount: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MacroMapping {
    pub macro_index: u8,
    pub label: String,
    pub target_node: u16,
    pub target_param: u8,
    pub min: f32,
    pub max: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub schema_version: u32,
    pub metadata: PresetMetadata,
    pub modules: Vec<PresetModule>,
    pub cables: Vec<PresetCable>,
    #[serde(default)]
    pub macros: Vec<MacroMapping>,
}

#[derive(Debug)]
pub enum PresetError {
    UnsupportedSchemaVersion(u32),
    UnknownModuleKind(String),
    Graph(GraphError),
    Json(serde_json::Error),
}

impl From<GraphError> for PresetError {
    fn from(e: GraphError) -> Self {
        PresetError::Graph(e)
    }
}

impl From<serde_json::Error> for PresetError {
    fn from(e: serde_json::Error) -> Self {
        PresetError::Json(e)
    }
}

impl std::fmt::Display for PresetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PresetError::UnsupportedSchemaVersion(v) => {
                write!(f, "unsupported .osynth schema_version {}", v)
            }
            PresetError::UnknownModuleKind(k) => write!(f, "unknown module kind '{}'", k),
            PresetError::Graph(g) => write!(f, "graph error: {:?}", g),
            PresetError::Json(e) => write!(f, "json error: {}", e),
        }
    }
}

impl std::error::Error for PresetError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TierValidationReport {
    pub compatible: bool,
    pub effective_voices: usize,
    pub effective_oversampling: u8,
    pub node_count: usize,
    pub cable_count: usize,
    pub warnings: Vec<String>,
}

impl Preset {
    pub fn to_json_pretty(&self) -> Result<String, PresetError> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    pub fn from_json(json: &str) -> Result<Self, PresetError> {
        let p: Preset = serde_json::from_str(json)?;
        if p.schema_version != SCHEMA_VERSION {
            return Err(PresetError::UnsupportedSchemaVersion(p.schema_version));
        }
        Ok(p)
    }

    /// Convert a `.osynth` preset into a `#![no_std]` `PatchBlueprint` ready for `SynthEngine`.
    pub fn to_blueprint(&self) -> Result<PatchBlueprint, PresetError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(PresetError::UnsupportedSchemaVersion(self.schema_version));
        }
        let mut bp = PatchBlueprint::new();
        for m in &self.modules {
            let kind = ModuleKind::from_name(&m.kind)
                .ok_or_else(|| PresetError::UnknownModuleKind(m.kind.clone()))?;
            bp.add_module(NodeId(m.id), kind)?;
            for param in &m.params {
                bp.set_param(NodeId(m.id), ParamId(param.id), param.value)?;
            }
        }
        for c in &self.cables {
            bp.add_cable(Cable::new(
                NodeId(c.from_node),
                PortId(c.from_port),
                NodeId(c.to_node),
                PortId(c.to_port),
                c.amount,
            ))?;
        }
        Ok(bp)
    }

    /// Convert a `PatchBlueprint` back into a portable `Preset`.
    pub fn from_blueprint(metadata: PresetMetadata, bp: &PatchBlueprint) -> Self {
        let mut modules = Vec::new();
        for i in 0..bp.spec.node_count() {
            if let (Some(desc), Some(kind)) = (bp.spec.node_at(i), bp.kinds[i]) {
                let mut params = Vec::new();
                for p in kind.params() {
                    if (p.id.0 as usize) < 8 {
                        params.push(PresetParam {
                            id: p.id.0,
                            value: bp.params[i][p.id.0 as usize],
                        });
                    }
                }
                modules.push(PresetModule {
                    id: desc.id.0,
                    kind: kind.name().to_string(),
                    params,
                    ui_pos: [(i as f32 % 4.0) * 240.0 + 20.0, (i as f32 / 4.0).floor() * 200.0 + 20.0],
                });
            }
        }
        let mut cables = Vec::new();
        for i in 0..bp.spec.cable_count() {
            if let Some(c) = bp.spec.cable_at(i) {
                cables.push(PresetCable {
                    from_node: c.from_node.0,
                    from_port: c.from_port.0,
                    to_node: c.to_node.0,
                    to_port: c.to_port.0,
                    amount: c.amount,
                });
            }
        }
        Self {
            schema_version: SCHEMA_VERSION,
            metadata,
            modules,
            cables,
            macros: Vec::new(),
        }
    }
}

/// Validate a preset against a specific hardware tier (`HardwareMcu`, `AndroidMobile`, `DesktopUnleashed`).
pub fn validate_for_profile(preset: &Preset, profile: &EngineProfile) -> TierValidationReport {
    let mut warnings = Vec::new();
    let node_count = preset.modules.len();
    let cable_count = preset.cables.len();

    let effective_voices = preset.metadata.desired_voices.min(profile.max_voices).max(1);
    if preset.metadata.desired_voices > profile.max_voices {
        warnings.push(format!(
            "Polyphony clamped from {} to {} for {:?} tier",
            preset.metadata.desired_voices, profile.max_voices, profile.tier
        ));
    }

    let mut compatible = true;
    if node_count > profile.max_nodes {
        compatible = false;
        warnings.push(format!(
            "Module count {} exceeds {:?} budget ({})",
            node_count, profile.tier, profile.max_nodes
        ));
    }
    if cable_count > profile.max_cables {
        compatible = false;
        warnings.push(format!(
            "Cable count {} exceeds {:?} budget ({})",
            cable_count, profile.tier, profile.max_cables
        ));
    }

    if compatible {
        match preset.to_blueprint() {
            Ok(bp) => {
                if let Err(err) = GraphCompiler::compile(&bp.spec, profile) {
                    compatible = false;
                    warnings.push(format!("Graph compile failed: {:?}", err));
                }
            }
            Err(err) => {
                compatible = false;
                warnings.push(format!("Preset invalid: {}", err));
            }
        }
    }

    TierValidationReport {
        compatible,
        effective_voices,
        effective_oversampling: profile.oversampling,
        node_count,
        cable_count,
        warnings,
    }
}
