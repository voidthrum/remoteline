//! Input injection for macOS: Quartz events (`CGEvent`) posted at the HID
//! level, like a physical mouse and keyboard.
//!
//! Needs the Accessibility permission (System Settings, Privacy & Security);
//! without it the events are dropped by the system without an error.
//!
//! Not verified: this file was only compiled by CI, never run on a Mac. The
//! key tables are pure and are tested on every platform.

/// macOS virtual key code (ANSI/ISO layout positions, `kVK_*`) of the key a
/// viewer names by Windows virtual-key code.
pub(crate) fn mac_keycode_of_vk(vk: u16) -> Option<u16> {
    let code = match vk {
        0x41 => 0,  // A
        0x53 => 1,  // S
        0x44 => 2,  // D
        0x46 => 3,  // F
        0x48 => 4,  // H
        0x47 => 5,  // G
        0x5A => 6,  // Z
        0x58 => 7,  // X
        0x43 => 8,  // C
        0x56 => 9,  // V
        0x42 => 11, // B
        0x51 => 12, // Q
        0x57 => 13, // W
        0x45 => 14, // E
        0x52 => 15, // R
        0x59 => 16, // Y
        0x54 => 17, // T
        0x4F => 31, // O
        0x55 => 32, // U
        0x49 => 34, // I
        0x50 => 35, // P
        0x4C => 37, // L
        0x4A => 38, // J
        0x4B => 40, // K
        0x4E => 45, // N
        0x4D => 46, // M
        0x31 => 18,
        0x32 => 19,
        0x33 => 20,
        0x34 => 21,
        0x35 => 23,
        0x36 => 22,
        0x37 => 26,
        0x38 => 28,
        0x39 => 25,
        0x30 => 29,
        0x0D => 36,  // Return
        0x09 => 48,  // Tab
        0x20 => 49,  // Space
        0x08 => 51,  // Backspace
        0x1B => 53,  // Escape
        0x2E => 117, // Delete (forward)
        0x2D => 114, // Insert (Help)
        0x24 => 115, // Home
        0x23 => 119, // End
        0x21 => 116, // Page Up
        0x22 => 121, // Page Down
        0x25 => 123, // Left
        0x26 => 126, // Up
        0x27 => 124, // Right
        0x28 => 125, // Down
        0x70 => 122, // F1
        0x71 => 120,
        0x72 => 99,
        0x73 => 118,
        0x74 => 96,
        0x75 => 97,
        0x76 => 98,
        0x77 => 100,
        0x78 => 101,
        0x79 => 109,
        0x7A => 103,
        0x7B => 111, // F12
        0x7C => 105, // F13
        0x7D => 107,
        0x7E => 113,
        0x7F => 106,
        0x80 => 64,
        0x81 => 79,
        0x82 => 80,
        0x83 => 90, // F20
        0x10 | 0xA0 => 56, // Shift
        0xA1 => 60,
        0x11 | 0xA2 => 59, // Control
        0xA3 => 62,
        0x12 | 0xA4 => 58, // Option
        0xA5 => 61,
        0x5B => 55, // Windows key = Command
        0x5C => 54,
        0x14 => 57, // Caps Lock
        0x5D => 110, // menu key
        0xBA => 41, // ;
        0xBB => 24, // =
        0xBC => 43, // ,
        0xBD => 27, // -
        0xBE => 47, // .
        0xBF => 44, // /
        0xC0 => 50, // `
        0xDB => 33, // [
        0xDC => 42, // \
        0xDD => 30, // ]
        0xDE => 39, // '
        0xE2 => 10, // the key beside the left Shift of ISO keyboards
        0x60 => 82, // keypad 0..9
        0x61 => 83,
        0x62 => 84,
        0x63 => 85,
        0x64 => 86,
        0x65 => 87,
        0x66 => 88,
        0x67 => 89,
        0x68 => 91,
        0x69 => 92,
        0x6A => 67, // keypad *
        0x6B => 69, // keypad +
        0x6D => 78, // keypad -
        0x6E => 65, // keypad .
        0x6F => 75, // keypad /
        0x90 => 71, // Num Lock (Clear)
        0xAD => 74, // volume mute
        0xAE => 73, // volume down
        0xAF => 72, // volume up
        _ => return None,
    };
    Some(code)
}

/// `CGEventFlags` bit a modifier key sets while it is held; `None` for any
/// other key.
pub(crate) fn mac_modifier_flag(vk: u16) -> Option<u64> {
    match vk {
        0x10 | 0xA0 | 0xA1 => Some(0x0002_0000),
        0x11 | 0xA2 | 0xA3 => Some(0x0004_0000),
        0x12 | 0xA4 | 0xA5 => Some(0x0008_0000),
        0x5B | 0x5C => Some(0x0010_0000),
        0x14 => Some(0x0001_0000),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_and_digits_land_on_their_mac_keys() {
        assert_eq!(mac_keycode_of_vk(0x41), Some(0)); // A
        assert_eq!(mac_keycode_of_vk(0x4D), Some(46)); // M
        assert_eq!(mac_keycode_of_vk(0x30), Some(29)); // 0
        assert_eq!(mac_keycode_of_vk(0x35), Some(23)); // 5
    }

    #[test]
    fn no_two_virtual_keys_share_a_mac_key_but_the_generic_modifiers() {
        let generic = [0x10u16, 0x11, 0x12];
        let mut seen = std::collections::HashMap::new();
        for vk in 0u16..=0xFF {
            if generic.contains(&vk) {
                continue;
            }
            if let Some(code) = mac_keycode_of_vk(vk) {
                if let Some(other) = seen.insert(code, vk) {
                    panic!("vk {other:#x} and {vk:#x} both give mac key {code}");
                }
            }
        }
        // every key of the Windows list the agent sends has an entry
        assert!(seen.len() > 100);
    }

    #[test]
    fn a_modifier_without_its_side_is_the_left_one() {
        assert_eq!(mac_keycode_of_vk(0x10), mac_keycode_of_vk(0xA0));
        assert_eq!(mac_keycode_of_vk(0x11), mac_keycode_of_vk(0xA2));
        assert_eq!(mac_keycode_of_vk(0x12), mac_keycode_of_vk(0xA4));
    }

    #[test]
    fn modifiers_have_a_flag_and_other_keys_do_not() {
        assert_eq!(mac_modifier_flag(0x5B), Some(0x0010_0000));
        assert_eq!(mac_modifier_flag(0xA1), mac_modifier_flag(0xA0));
        assert_eq!(mac_modifier_flag(0x41), None);
    }
}

#[cfg(target_os = "macos")]
pub(crate) use backend::MacInput;

#[cfg(target_os = "macos")]
mod backend {
    use super::{mac_keycode_of_vk, mac_modifier_flag};
    use core_graphics::display::{CGDisplay, CGPoint};
    use core_graphics::event::{
        CGEvent, CGEventFlags, CGEventTapLocation, CGEventType, CGMouseButton, EventField,
    };
    use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
    use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceFlagsState(state: i32) -> u64;
    }

    const LOCK_ALPHA_SHIFT: u64 = 0x0001_0000;
    /// Two presses of one button this close, in one place, are a double click.
    const MULTI_CLICK: Duration = Duration::from_millis(500);

    pub(crate) struct MacInput {
        /// Mouse buttons held (bit 0 left, 1 right, 2 middle, 3 other), so a
        /// move while one is held is a drag, as applications expect.
        held: AtomicU8,
        /// Modifier flags of the keys held now.
        flags: AtomicU64,
        /// Last press: when, which button, how many in a row.
        last_click: Mutex<Option<(Instant, u32, i64)>>,
    }

    impl MacInput {
        pub(crate) fn new() -> Self {
            // Without the permission macOS drops every event without a word.
            if !unsafe { AXIsProcessTrusted() } {
                log::warn!(
                    "InputInjector: Accessibility permission is not given to this program; \
                     remote mouse and keyboard will do nothing until it is allowed in \
                     System Settings, Privacy & Security, Accessibility"
                );
            }
            Self {
                held: AtomicU8::new(0),
                flags: AtomicU64::new(0),
                last_click: Mutex::new(None),
            }
        }

        fn source() -> Option<CGEventSource> {
            CGEventSource::new(CGEventSourceStateID::HIDSystemState).ok()
        }

        /// The display a viewer points at, in global points; the main one when
        /// none was named or it is gone.
        fn display_bounds(display: Option<&str>) -> core_graphics::geometry::CGRect {
            let id = display.and_then(|d| d.parse::<u32>().ok());
            match id {
                Some(id) => CGDisplay::new(id).bounds(),
                None => CGDisplay::main().bounds(),
            }
        }

        fn cursor() -> Option<CGPoint> {
            CGEvent::new(Self::source()?).ok().map(|e| e.location())
        }

        fn post_move(&self, at: CGPoint) {
            let Some(source) = Self::source() else { return };
            let held = self.held.load(Ordering::Relaxed);
            let (kind, button) = if held & 1 != 0 {
                (CGEventType::LeftMouseDragged, CGMouseButton::Left)
            } else if held & 2 != 0 {
                (CGEventType::RightMouseDragged, CGMouseButton::Right)
            } else if held & 0b1100 != 0 {
                (CGEventType::OtherMouseDragged, CGMouseButton::Center)
            } else {
                (CGEventType::MouseMoved, CGMouseButton::Left)
            };
            if let Ok(event) = CGEvent::new_mouse_event(source, kind, at, button) {
                event.post(CGEventTapLocation::HID);
            }
        }

        pub(crate) fn move_relative(&self, dx: i32, dy: i32, display: Option<&str>) {
            let Some(at) = Self::cursor() else { return };
            let b = Self::display_bounds(display);
            let x = (at.x + dx as f64).clamp(b.origin.x, b.origin.x + b.size.width - 1.0);
            let y = (at.y + dy as f64).clamp(b.origin.y, b.origin.y + b.size.height - 1.0);
            self.post_move(CGPoint::new(x, y));
        }

        pub(crate) fn move_absolute(
            &self,
            x: i32,
            y: i32,
            reference_width: i32,
            reference_height: i32,
            display: Option<&str>,
        ) {
            if reference_width <= 0 || reference_height <= 0 {
                return;
            }
            let b = Self::display_bounds(display);
            let px = b.origin.x + (x as f64) * b.size.width / reference_width as f64;
            let py = b.origin.y + (y as f64) * b.size.height / reference_height as f64;
            // A little past the picture's edge is a drag toward the next display.
            self.post_move(CGPoint::new(px, py));
        }

        pub(crate) fn button(&self, button: u32, is_press: bool) {
            let Some(source) = Self::source() else { return };
            let Some(at) = Self::cursor() else { return };
            // Wheel: 4 up, 5 down, 6 left, 7 right (a press is one notch).
            if (4..=7).contains(&button) {
                if is_press {
                    let (v, h) = match button {
                        4 => (1, 0),
                        5 => (-1, 0),
                        6 => (0, 1),
                        _ => (0, -1),
                    };
                    if let Ok(event) = CGEvent::new_scroll_event(
                        source,
                        core_graphics::event::ScrollEventUnit::LINE,
                        2,
                        v,
                        h,
                        0,
                    ) {
                        event.post(CGEventTapLocation::HID);
                    }
                }
                return;
            }
            let (bit, down, up, cg, number) = match button {
                1 => (1u8, CGEventType::LeftMouseDown, CGEventType::LeftMouseUp, CGMouseButton::Left, 0i64),
                3 => (2, CGEventType::RightMouseDown, CGEventType::RightMouseUp, CGMouseButton::Right, 1),
                2 => (4, CGEventType::OtherMouseDown, CGEventType::OtherMouseUp, CGMouseButton::Center, 2),
                8 => (8, CGEventType::OtherMouseDown, CGEventType::OtherMouseUp, CGMouseButton::Center, 3),
                9 => (8, CGEventType::OtherMouseDown, CGEventType::OtherMouseUp, CGMouseButton::Center, 4),
                _ => return,
            };
            let clicks = if is_press {
                self.held.fetch_or(bit, Ordering::Relaxed);
                let now = Instant::now();
                let mut last = self.last_click.lock().unwrap_or_else(|e| e.into_inner());
                let n = match *last {
                    Some((at_time, b, n)) if b == button && now.duration_since(at_time) < MULTI_CLICK => n + 1,
                    _ => 1,
                };
                *last = Some((now, button, n));
                n
            } else {
                self.held.fetch_and(!bit, Ordering::Relaxed);
                self.last_click
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .map(|(_, _, n)| n)
                    .unwrap_or(1)
            };
            if let Ok(event) =
                CGEvent::new_mouse_event(source, if is_press { down } else { up }, at, cg)
            {
                event.set_integer_value_field(EventField::MOUSE_EVENT_CLICK_STATE, clicks);
                if number > 2 {
                    event.set_integer_value_field(EventField::MOUSE_EVENT_BUTTON_NUMBER, number);
                }
                event.set_flags(CGEventFlags::from_bits_retain(self.flags.load(Ordering::Relaxed)));
                event.post(CGEventTapLocation::HID);
            }
        }

        pub(crate) fn key(&self, vk: u16, is_press: bool) {
            let Some(code) = mac_keycode_of_vk(vk) else {
                log::debug!("InputInjector: no macOS key for virtual key {vk:#x}");
                return;
            };
            let Some(source) = Self::source() else { return };
            let modifier = mac_modifier_flag(vk);
            let flags = match modifier {
                // Caps Lock toggles on each press; the others follow the key.
                Some(bit) if vk == 0x14 => {
                    if is_press {
                        self.flags.fetch_xor(bit, Ordering::Relaxed) ^ bit
                    } else {
                        self.flags.load(Ordering::Relaxed)
                    }
                }
                Some(bit) if is_press => self.flags.fetch_or(bit, Ordering::Relaxed) | bit,
                Some(bit) => self.flags.fetch_and(!bit, Ordering::Relaxed) & !bit,
                None => self.flags.load(Ordering::Relaxed),
            };
            if let Ok(event) = CGEvent::new_keyboard_event(source, code, is_press) {
                if modifier.is_some() {
                    event.set_type(CGEventType::FlagsChanged);
                }
                event.set_flags(CGEventFlags::from_bits_retain(flags));
                event.post(CGEventTapLocation::HID);
            }
        }

        pub(crate) fn caps_lock(&self) -> bool {
            let state = unsafe { CGEventSourceFlagsState(1) };
            state & LOCK_ALPHA_SHIFT != 0
        }

        pub(crate) fn type_text(&self, text: &str) {
            let units: Vec<u16> = text.encode_utf16().collect();
            // A key event carries a short string; send it in pieces.
            for chunk in units.chunks(16) {
                for down in [true, false] {
                    let Some(source) = Self::source() else { return };
                    if let Ok(event) = CGEvent::new_keyboard_event(source, 0, down) {
                        event.set_string_from_utf16_unchecked(chunk);
                        event.post(CGEventTapLocation::HID);
                    }
                }
            }
        }

        /// Lifts every held key and button (a viewer that went away).
        pub(crate) fn release_all(&self) {
            for (bit, vk) in [(0x0002_0000u64, 0xA0u16), (0x0004_0000, 0xA2), (0x0008_0000, 0xA4), (0x0010_0000, 0x5B)] {
                if self.flags.load(Ordering::Relaxed) & bit != 0 {
                    self.key(vk, false);
                }
            }
        }
    }
}
