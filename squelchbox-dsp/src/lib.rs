//! DSP for SquelchBox's TB-303-style voice.
//!
//! Organised as small, testable units that each own a clear slice of the
//! synthesis chain. `voice.rs` assembles them into a single `Voice303` that
//! a host (plugin, standalone, or another platform's audio engine) drives
//! per sample.
//!
//! The real 3-pole diode ladder lives in `filter_diode.rs`.
//!
//! Deliberately dependency-free (std only) so it can be embedded in hosts
//! that don't want the `nih_plug`/`nih_plug_egui` plugin-framework weight —
//! see the `squelchbox` crate (the VST3/CLAP/standalone plugin) for that.

pub mod envelope;
pub mod filter_diode;
mod filter_placeholder;
pub mod oscillator;
pub mod oversampler;
pub mod voice;
pub mod fx;

/// Flush subnormal floats to zero. On x86, denormals (~1e-38) fall back to
/// microcode handling, making each arithmetic op ~100× slower — enough to
/// cause buffer underruns and audible glitches. Apply to all IIR filter
/// state every sample.
#[inline(always)]
pub fn flush_denormal(x: f32) -> f32 {
    if x.abs() < 1.0e-15 { 0.0 } else { x }
}

pub(crate) fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

pub(crate) fn gain_to_db(gain: f32) -> f32 {
    20.0 * gain.log10()
}
