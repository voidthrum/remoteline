//! Sound on macOS: not written yet. ScreenCaptureKit can deliver the
//! computer's sound (`SCStreamConfiguration::set_captures_audio`); turning it
//! into Opus frames is the work that is left. Until then a session on a Mac
//! has no sound, and `start` says why.

use super::AudioCapture;
use crate::error::MediaError;
use crate::types::*;

pub struct MacOsAudioCapture;

impl MacOsAudioCapture {
    pub fn new() -> Result<Self, MediaError> {
        Ok(Self)
    }
}

impl AudioCapture for MacOsAudioCapture {
    fn start(&mut self, _config: &AudioCaptureConfig) -> Result<(), MediaError> {
        Err(MediaError::PlatformNotSupported(
            "sound capture is not written for macOS yet".into(),
        ))
    }

    fn next_frame(&mut self) -> Result<EncodedAudioFrame, MediaError> {
        Err(MediaError::PlatformNotSupported(
            "sound capture is not written for macOS yet".into(),
        ))
    }

    fn stop(&mut self) -> Result<(), MediaError> {
        Ok(())
    }

    fn is_capturing(&self) -> bool {
        false
    }
}
