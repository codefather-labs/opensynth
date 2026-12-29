//! Unified MPE / MicroFreak-style per-voice expressive input state.
//! Fed identically by Android multi-touch (X/Y/touchMajor), Desktop MPE/MIDI,
//! and Hardware capacitive/analog keybeds.

/// Continuous per-voice expression data.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct VoiceExpression {
    /// Unique pointer / note identifier (e.g. Android pointer ID or MIDI note tag).
    pub note_id: u32,
    /// Base MIDI note number (e.g. 60.0 = C4).
    pub midi_note: f32,
    /// Continuous X-axis pitch slide / bend in semitones.
    pub pitch_bend_semitones: f32,
    /// Continuous Y-axis timbre / slide modulation in [0.0, 1.0].
    pub slide_y: f32,
    /// Continuous Z-axis polyphonic aftertouch / capacitive contact area in [0.0, 1.0].
    pub pressure_z: f32,
    /// Note-on strike velocity in [0.0, 1.0].
    pub velocity: f32,
    /// Whether the note is currently held.
    pub gate: bool,
}

impl Default for VoiceExpression {
    fn default() -> Self {
        Self {
            note_id: 0,
            midi_note: 60.0,
            pitch_bend_semitones: 0.0,
            slide_y: 0.5,
            pressure_z: 0.0,
            velocity: 0.8,
            gate: false,
        }
    }
}

impl VoiceExpression {
    /// Compute effective frequency in Hz from base MIDI note + continuous pitch bend.
    #[inline]
    pub fn effective_freq_hz(&self) -> f32 {
        let note = self.midi_note + self.pitch_bend_semitones;
        440.0 * libm::powf(2.0, (note - 69.0) / 12.0)
    }

    /// Return normalized 1V/oct-like pitch CV centered at C4 (MIDI 60 -> 0.0, +1.0 per octave).
    #[inline]
    pub fn pitch_cv_octaves(&self) -> f32 {
        (self.midi_note + self.pitch_bend_semitones - 60.0) / 12.0
    }
}
