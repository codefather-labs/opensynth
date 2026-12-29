//! Uniform port & parameter descriptors for the Modular Patch Graph.
//! Every parameter (knob) exposes a CV input port so any signal can modulate any knob.

/// Unique identifier for a module instance inside a patch graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeId(pub u16);

/// Port index within a module (`0..MAX_PORTS_PER_NODE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct PortId(pub u8);

/// Parameter (knob) index within a module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct ParamId(pub u8);

/// Signal domain of a port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PortKind {
    /// Bipolar audio signal, nominally in [-1.0, 1.0].
    Audio = 0,
    /// Continuous control voltage / modulation signal (e.g. LFO, Env, X/Y/Z).
    Cv = 1,
    /// Gate / trigger signal (> 0.5 = high, <= 0.5 = low).
    Gate = 2,
}

/// Direction of a port on a module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PortDirection {
    Input = 0,
    Output = 1,
}

/// Static metadata describing a single port on a module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortDescriptor {
    pub id: PortId,
    pub name: &'static str,
    pub kind: PortKind,
    pub direction: PortDirection,
}

/// Static metadata describing a modulatable parameter (knob).
/// Every parameter binds to a CV input port so any cable can modulate it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParamDescriptor {
    pub id: ParamId,
    pub name: &'static str,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    /// CV input port that modulates this parameter in real time.
    pub cv_input_port: PortId,
}

impl PortKind {
    /// Returns true if a cable from `self` (output) to `target` (input) is valid.
    /// Allows Audio -> Cv for audio-rate modulation (FM / AM / filter FM).
    #[inline]
    pub const fn can_connect_to(self, target: PortKind) -> bool {
        match (self, target) {
            (PortKind::Audio, PortKind::Audio) => true,
            (PortKind::Audio, PortKind::Cv) => true,
            (PortKind::Cv, PortKind::Cv) => true,
            (PortKind::Gate, PortKind::Gate) => true,
            (PortKind::Gate, PortKind::Cv) => true,
            _ => false,
        }
    }
}
