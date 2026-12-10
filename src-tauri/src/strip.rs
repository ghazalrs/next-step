//! Where the floating strip sits on screen (see `specs/design.md`).

use tauri::{LogicalSize, PhysicalPosition, PhysicalRect};

/// Gap between the menu bar (the top of the usable screen area) and the strip, in logical pixels.
pub const TOP_GAP: f64 = 12.0;

/// Top-left corner for the strip: horizontally centred in `work_area` (the screen minus
/// the menu bar and Dock) and `TOP_GAP` below its top edge.
///
/// If the strip is wider than the usable area it is pinned to the left, so its start
/// (where the text box begins) stays on screen.
pub fn strip_position(
    work_area: &PhysicalRect<i32, u32>,
    scale_factor: f64,
    strip_size: LogicalSize<f64>,
) -> PhysicalPosition<i32> {
    let to_physical = |logical: f64| (logical * scale_factor).round() as i32;

    let area_x = work_area.position.x;
    let area_y = work_area.position.y;
    let area_width = work_area.size.width as i32;

    let strip_width = to_physical(strip_size.width);

    let x = area_x + ((area_width - strip_width) / 2).max(0);
    let y = area_y + to_physical(TOP_GAP);

    PhysicalPosition::new(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tauri::PhysicalSize;

    fn area(x: i32, y: i32, width: u32, height: u32) -> PhysicalRect<i32, u32> {
        PhysicalRect {
            position: PhysicalPosition::new(x, y),
            size: PhysicalSize::new(width, height),
        }
    }

    const STRIP: LogicalSize<f64> = LogicalSize {
        width: 630.0,
        height: 60.0,
    };

    #[test]
    fn standard_screen_at_1x() {
        // 1920x1080 screen, no menu bar or Dock taken out.
        let position = strip_position(&area(0, 0, 1920, 1080), 1.0, STRIP);
        assert_eq!(position, PhysicalPosition::new((1920 - 630) / 2, 12));
    }

    #[test]
    fn retina_screen_at_2x() {
        // 1512x982 logical Retina screen = 3024x1964 physical pixels.
        let position = strip_position(&area(0, 0, 3024, 1964), 2.0, STRIP);
        assert_eq!(position, PhysicalPosition::new((3024 - 1260) / 2, 24));
    }

    #[test]
    fn sits_below_the_menu_bar() {
        // Menu bar takes the top 25px, Dock the bottom 70px of a 1440x900 screen.
        let position = strip_position(&area(0, 25, 1440, 805), 1.0, STRIP);
        assert_eq!(position, PhysicalPosition::new((1440 - 630) / 2, 25 + 12));
    }

    #[test]
    fn usable_area_narrower_than_strip_pins_to_left() {
        let position = strip_position(&area(0, 25, 400, 800), 1.0, STRIP);
        assert_eq!(position, PhysicalPosition::new(0, 25 + 12));
    }

    #[test]
    fn screen_offset_in_a_multi_monitor_layout() {
        // A main screen that starts at x=1920 in the global layout.
        let position = strip_position(&area(1920, 0, 2560, 1415), 1.0, STRIP);
        assert_eq!(position, PhysicalPosition::new(1920 + (2560 - 630) / 2, 12));
    }
}
