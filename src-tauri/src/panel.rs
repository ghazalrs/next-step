//! Turns the strip and the overlay into non-activating macOS panels, so they also show
//! on another app's full-screen Space.
//!
//! macOS only lets another app's window onto a full-screen Space if it's an `NSPanel` with
//! the non-activating style and the full-screen auxiliary collection behaviour. Tauri
//! creates ordinary windows, so `make_panel` changes each window's class to one of the
//! `NSPanel` subclasses below. Clicking a non-activating panel doesn't activate Next Step,
//! so the full-screen app keeps its Space.
//!
//! `panel_spec` says what each window gets, and compiles everywhere so it can be tested.
//! The AppKit code only applies it, and only exists on macOS.

/// How high a panel floats above other windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelLevel {
    /// `NSFloatingWindowLevel`, the level `alwaysOnTop` already gives.
    Floating,
    /// `NSStatusWindowLevel`, above the floating level. Not used unless the floating
    /// level turns out not to be enough.
    #[allow(dead_code)]
    StatusBar,
}

/// The panel settings for one window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelSpec {
    /// Whether the panel can take typing. It can never become the main window.
    pub can_become_key: bool,
    pub level: PanelLevel,
    /// Shown on every Space.
    pub joins_all_spaces: bool,
    /// Allowed on another app's full-screen Space.
    pub full_screen_auxiliary: bool,
    /// Left out of window cycling (⌘`).
    pub ignores_cycle: bool,
}

/// The panel settings for the window with this label, or `None` if it isn't one of ours.
pub fn panel_spec(label: &str) -> Option<PanelSpec> {
    let shared = PanelSpec {
        can_become_key: false,
        level: PanelLevel::Floating,
        joins_all_spaces: true,
        full_screen_auxiliary: true,
        ignores_cycle: false,
    };
    match label {
        crate::STRIP => Some(PanelSpec {
            can_become_key: true,
            ..shared
        }),
        crate::OVERLAY => Some(PanelSpec {
            ignores_cycle: true,
            ..shared
        }),
        _ => None,
    }
}

/// Makes `window` a non-activating panel with the settings in `spec`. Call it once, on the
/// main thread, before the window is shown.
#[cfg(target_os = "macos")]
pub fn make_panel(window: &tauri::WebviewWindow, spec: &PanelSpec) -> tauri::Result<()> {
    use objc2::{MainThreadMarker, runtime::AnyObject};
    use objc2_app_kit::{
        NSFloatingWindowLevel, NSStatusWindowLevel, NSWindow, NSWindowCollectionBehavior,
        NSWindowStyleMask,
    };

    // AppKit windows may only be changed on the main thread, where Tauri runs `setup`.
    if MainThreadMarker::new().is_none() {
        return Ok(());
    }

    let pointer = window.ns_window()?.cast::<NSWindow>();
    // SAFETY: Tauri returns the window's live `NSWindow`, which it keeps alive for as long
    // as `window` exists, and we're on the main thread.
    let Some(ns_window) = (unsafe { pointer.as_ref() }) else {
        return Ok(());
    };

    let class = panel_class(spec);
    // A class whose instances need more memory than the window has can't be swapped in.
    // `panel_classes_fit_in_a_window` checks this too.
    if class.instance_size() > ns_window.class().instance_size() {
        return Ok(());
    }
    // SAFETY: the check above means the window's memory is big enough for the panel class,
    // whose superclasses are `NSWindow`'s own, so AppKit's view of the object stays valid.
    // Tauri's window subclass keeps its instance variables where they were (its offsets are
    // fixed when its class is registered), so its code still reads them correctly. What's
    // lost are its method overrides: the focusable flag (our classes answer that instead),
    // zoom-button state (the windows are frameless), drag-by-background (not used), and its
    // dealloc, which only drops two `Cell<bool>`s.
    unsafe { AnyObject::set_class(ns_window, class) };

    ns_window.setStyleMask(ns_window.styleMask() | NSWindowStyleMask::NonactivatingPanel);

    let mut behavior = ns_window.collectionBehavior();
    behavior.set(
        NSWindowCollectionBehavior::CanJoinAllSpaces,
        spec.joins_all_spaces,
    );
    behavior.set(
        NSWindowCollectionBehavior::FullScreenAuxiliary,
        spec.full_screen_auxiliary,
    );
    behavior.set(NSWindowCollectionBehavior::IgnoresCycle, spec.ignores_cycle);
    ns_window.setCollectionBehavior(behavior);

    ns_window.setLevel(match spec.level {
        PanelLevel::Floating => NSFloatingWindowLevel,
        PanelLevel::StatusBar => NSStatusWindowLevel,
    });
    ns_window.setHidesOnDeactivate(false);
    Ok(())
}

/// The panel class for `spec`: the strip's if the panel can take typing, else the overlay's.
#[cfg(target_os = "macos")]
fn panel_class(spec: &PanelSpec) -> &'static objc2::runtime::AnyClass {
    use objc2::ClassType;
    if spec.can_become_key {
        StripPanel::class()
    } else {
        OverlayPanel::class()
    }
}

/// Does nothing: panels are a macOS idea.
#[cfg(not(target_os = "macos"))]
pub fn make_panel(_window: &tauri::WebviewWindow, _spec: &PanelSpec) -> tauri::Result<()> {
    Ok(())
}

#[cfg(target_os = "macos")]
objc2::define_class!(
    /// The strip's panel: it takes typing, but never becomes the main window.
    #[unsafe(super(objc2_app_kit::NSPanel, objc2_app_kit::NSWindow, objc2_app_kit::NSResponder, objc2::runtime::NSObject))]
    #[thread_kind = objc2::MainThreadOnly]
    #[name = "NextStepStripPanel"]
    struct StripPanel;

    impl StripPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            true
        }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main_window(&self) -> bool {
            false
        }
    }
);

#[cfg(target_os = "macos")]
objc2::define_class!(
    /// The overlay's panel: it never takes focus.
    #[unsafe(super(objc2_app_kit::NSPanel, objc2_app_kit::NSWindow, objc2_app_kit::NSResponder, objc2::runtime::NSObject))]
    #[thread_kind = objc2::MainThreadOnly]
    #[name = "NextStepOverlayPanel"]
    struct OverlayPanel;

    impl OverlayPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            false
        }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main_window(&self) -> bool {
            false
        }
    }
);

#[cfg(test)]
mod tests {
    use super::{PanelLevel, panel_spec};
    use crate::{OVERLAY, STRIP};

    #[test]
    fn strip_is_a_panel_that_takes_typing_on_every_space() {
        let spec = panel_spec(STRIP).expect("the strip is a panel");
        assert!(spec.can_become_key, "the strip must take typing");
        assert!(spec.joins_all_spaces, "the strip must follow the user");
        assert!(
            spec.full_screen_auxiliary,
            "the strip must show over full-screen apps"
        );
        assert!(!spec.ignores_cycle, "the strip stays in window cycling");
        assert_eq!(spec.level, PanelLevel::Floating);
    }

    #[test]
    fn overlay_is_a_panel_that_never_takes_focus_on_every_space() {
        let spec = panel_spec(OVERLAY).expect("the overlay is a panel");
        assert!(!spec.can_become_key, "the overlay must never take focus");
        assert!(spec.joins_all_spaces, "the overlay must follow the user");
        assert!(
            spec.full_screen_auxiliary,
            "the overlay must show over full-screen apps"
        );
        assert!(
            spec.ignores_cycle,
            "the overlay stays out of window cycling"
        );
        assert_eq!(
            spec.level,
            panel_spec(STRIP).unwrap().level,
            "both windows share a level, so the strip stays above the overlay"
        );
    }

    #[test]
    fn other_windows_are_not_panels() {
        assert_eq!(panel_spec("settings"), None);
    }

    /// Backs the safety argument in `make_panel`: swapping a window's class is only sound
    /// if the panel class needs no more memory than an `NSWindow` has.
    #[cfg(target_os = "macos")]
    #[test]
    fn panel_classes_fit_in_a_window() {
        use super::{OverlayPanel, StripPanel};
        use objc2::ClassType;
        use objc2_app_kit::NSWindow;

        let window_size = NSWindow::class().instance_size();
        assert!(StripPanel::class().instance_size() <= window_size);
        assert!(OverlayPanel::class().instance_size() <= window_size);
    }
}
