//! Where the click-through overlay sits on screen (see "On-screen highlight" in `specs/design.md`).

use tauri::{PhysicalPosition, PhysicalRect, PhysicalSize};

/// The area the overlay covers: the monitor's whole area, not its work area, because
/// targets can be in the menu bar or the Dock.
pub fn overlay_rect(
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
) -> PhysicalRect<i32, u32> {
    PhysicalRect { position, size }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_covers(x: i32, y: i32, width: u32, height: u32) {
        let rect = overlay_rect(
            PhysicalPosition::new(x, y),
            PhysicalSize::new(width, height),
        );
        assert_eq!(rect.position, PhysicalPosition::new(x, y));
        assert_eq!(rect.size, PhysicalSize::new(width, height));
    }

    #[test]
    fn covers_a_standard_screen_at_1x() {
        assert_covers(0, 0, 1920, 1080);
    }

    #[test]
    fn covers_a_retina_screen_at_2x() {
        // 1512x982 logical Retina screen, in physical pixels.
        assert_covers(0, 0, 3024, 1964);
    }

    #[test]
    fn covers_a_screen_offset_in_a_multi_monitor_layout() {
        assert_covers(1920, -200, 2560, 1440);
    }
}
