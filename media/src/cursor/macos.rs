//! Cursor on macOS: ScreenCaptureKit draws it into the captured picture
//! (see `capture::macos`), so this reports no separate cursor. The viewer then
//! shows none of its own and the one in the picture is the only one.

use super::CursorCapture;
use crate::error::MediaError;
use crate::types::*;

pub struct MacOsCursorCapture;

impl MacOsCursorCapture {
    pub fn new() -> Result<Self, MediaError> {
        Ok(Self)
    }
}

impl CursorCapture for MacOsCursorCapture {
    fn start(&mut self) -> Result<(), MediaError> {
        Ok(())
    }

    fn get_cursor_state(&mut self) -> Result<CursorState, MediaError> {
        Ok(CursorState {
            x: 0,
            y: 0,
            visible: false,
            kind: CursorKind::Unavailable,
            image: None,
            in_window_move_size: false,
        })
    }

    fn stop(&mut self) -> Result<(), MediaError> {
        Ok(())
    }

    fn poll_interval(&self) -> std::time::Duration {
        std::time::Duration::from_millis(250)
    }
}
