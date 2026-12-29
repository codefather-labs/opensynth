//! Lock-free single-producer single-consumer bridges between UI/AI Router and Audio thread:
//! - `AudioCommand` bridge (UI/AI -> Audio)
//! - `Scope` bridge (Audio -> UI live oscilloscope, never blocks or allocates)

use opensynth_core::{EngineProfile, NodeId, ParamId, PatchBlueprint};
use rtrb::{Consumer, Producer, RingBuffer};

/// Commands sent from UI / AI Router to the real-time audio thread with zero mutex locking.
pub enum AudioCommand {
    LoadBlueprint(Box<PatchBlueprint>),
    SetParam {
        node: NodeId,
        param: ParamId,
        value: f32,
    },
    SetMasterReverb {
        mix: f32,
        decay: f32,
        damping: f32,
    },
    SetProfile(EngineProfile),
    NoteOn {
        note_id: u32,
        midi_note: f32,
        velocity: f32,
    },
    NoteOff {
        note_id: u32,
    },
    UpdateExpression {
        note_id: u32,
        pitch_bend_semitones: f32,
        slide_y: f32,
        pressure_z: f32,
    },
}

pub fn create_audio_bridge(capacity: usize) -> (Producer<AudioCommand>, Consumer<AudioCommand>) {
    RingBuffer::new(capacity)
}

pub fn create_scope_bridge(capacity: usize) -> (Producer<f32>, Consumer<f32>) {
    RingBuffer::new(capacity)
}
