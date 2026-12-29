#![cfg_attr(not(feature = "std"), no_std)]

//! `opensynth-core`: `#![no_std]`, zero-allocation modular DSP core for OpenSynth.
//! Designed to compile identically across Desktop (VST3/CLAP/Standalone),
//! Android (Oboe/JNI), and Embedded Hardware (STM32H7 / Daisy Seed).

pub mod dsp;
pub mod expression;
pub mod ffi;
pub mod graph;
pub mod module;
pub mod port;
pub mod profile;
pub mod voice;

pub use dsp::{ModuleKind, SynthModule, ALL_MODULE_KINDS};
pub use expression::VoiceExpression;
pub use graph::{
    Cable, CompiledGraph, GraphCompiler, GraphError, GraphSpec, NodeDescriptor, MAX_BLOCK_SIZE,
    MAX_CABLES, MAX_NODES, MAX_PORTS_PER_NODE,
};
pub use module::{DspModule, GraphRunner, PortBuffers, ProcessContext};
pub use port::{NodeId, ParamDescriptor, ParamId, PortDescriptor, PortDirection, PortId, PortKind};
pub use profile::{EngineProfile, PerformanceTier};
pub use voice::{PatchBlueprint, SynthEngine, MAX_VOICES};
