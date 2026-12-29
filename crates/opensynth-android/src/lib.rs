//! `opensynth-android`: Android native bridge (`oboe` + JNI) and MicroFreak-style MPE touch mapper.

pub mod bridge;
pub mod touch;

#[cfg(target_os = "android")]
pub mod android_jni;

pub use bridge::AndroidSynthBridge;
pub use touch::{TouchCalibration, TouchMapper, TouchMpeState};
