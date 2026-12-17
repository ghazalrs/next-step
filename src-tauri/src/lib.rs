mod overlay;
mod panel;
mod permission;
mod strip;

use tauri::{LogicalSize, Manager, WindowEvent};

/// Window labels from `tauri.conf.json`.
const STRIP: &str = "main";
const OVERLAY: &str = "overlay";

/// The app's compiled-in configuration from `tauri.conf.json`.
///
/// `generate_context!` may only be expanded once per crate (on macOS it embeds
/// an Info.plist symbol), so everything that needs the context goes through here.
fn context() -> tauri::Context {
    tauri::generate_context!()
}

/// Stretches the overlay over the whole main screen, makes it click-through, turns it into
/// a non-activating panel (so it also shows over full-screen apps), then shows it without
/// focusing it.
///
/// Clicks are let through before the window is shown, so it never blocks the screen. If
/// the screen can't be read, the overlay stays hidden.
fn place_and_show_overlay(app: &tauri::App) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window(OVERLAY) else {
        return Ok(());
    };
    let Some(monitor) = window.primary_monitor()? else {
        return Ok(());
    };

    let rect = overlay::overlay_rect(*monitor.position(), *monitor.size());
    window.set_size(rect.size)?;
    window.set_position(rect.position)?;
    window.set_ignore_cursor_events(true)?;
    if let Some(spec) = panel::panel_spec(OVERLAY) {
        panel::make_panel(&window, &spec)?;
    }
    window.show()?;
    Ok(())
}

/// Moves the strip to the top centre of the main screen, turns it into a non-activating
/// panel (so it also shows over full-screen apps), then shows and focuses it.
///
/// The window starts hidden (`"visible": false`) so it never flashes at the default
/// position. If the screen can't be read, the strip is shown wherever Tauri put it.
fn place_and_show_strip(app: &tauri::App) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window(STRIP) else {
        return Ok(());
    };

    let config = app.config().app.windows.iter().find(|w| w.label == STRIP);
    if let (Some(monitor), Some(config)) = (window.primary_monitor()?, config) {
        let size = LogicalSize::new(config.width, config.height);
        let position = strip::strip_position(monitor.work_area(), monitor.scale_factor(), size);
        window.set_position(position)?;
    }

    if let Some(spec) = panel::panel_spec(STRIP) {
        panel::make_panel(&window, &spec)?;
    }
    window.show()?;
    window.set_focus()?;
    Ok(())
}

/// Whether a window event should quit the app: only when the strip has closed. Otherwise
/// the overlay would keep the app running with no visible way to quit.
fn closes_app(label: &str, event: &WindowEvent) -> bool {
    label == STRIP && matches!(event, WindowEvent::Destroyed)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            permission::accessibility_granted,
            permission::open_accessibility_settings
        ])
        .setup(|app| {
            // The overlay goes first, so the strip sits above it and keeps focus.
            place_and_show_overlay(app)?;
            place_and_show_strip(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(event, WindowEvent::CloseRequested { .. })
                && let Err(error) = panel::restore_window(window)
            {
                eprintln!("couldn't restore the window before closing: {error}");
            }
            if closes_app(window.label(), event) {
                window.app_handle().exit(0);
            }
        })
        .run(context())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::{OVERLAY, STRIP, closes_app, context};
    use tauri::{
        WindowEvent,
        utils::config::{Config, WindowConfig},
    };

    fn window<'a>(config: &'a Config, label: &str) -> &'a WindowConfig {
        let mut windows = config.app.windows.iter();
        windows
            .find(|window| window.label == label)
            .unwrap_or_else(|| panic!("no window labelled {label}"))
    }

    #[test]
    fn app_config_has_stable_identity() {
        let context = context();
        let config = context.config();
        assert_eq!(config.identifier, "com.nextstep.desktop");
        assert_eq!(config.product_name.as_deref(), Some("Next Step"));
    }

    #[test]
    fn strip_window_is_a_fixed_floating_frameless_strip() {
        let context = context();
        let app = &context.config().app;
        assert!(app.macos_private_api, "transparency needs macOSPrivateApi");

        assert_eq!(app.windows.len(), 2);
        let window = window(context.config(), STRIP);
        assert_eq!((window.width, window.height), (630.0, 60.0));
        assert!(!window.resizable, "strip must not be resizable");
        assert!(!window.decorations, "strip must be frameless");
        assert!(window.transparent, "strip must be transparent");
        assert!(!window.shadow, "a window shadow would show around the pill");
        assert!(window.always_on_top, "strip must stay on top");
        assert!(
            window.visible_on_all_workspaces,
            "strip must follow the user across Spaces"
        );
        assert!(!window.visible, "strip starts hidden until it is placed");
        assert!(
            window.accept_first_mouse,
            "strip buttons must work while another app is active"
        );
    }

    #[test]
    fn overlay_window_is_a_transparent_layer_that_never_takes_focus() {
        let context = context();
        let window = window(context.config(), OVERLAY);
        assert_eq!(window.url.to_string(), "overlay.html");
        assert!(!window.decorations, "overlay must be frameless");
        assert!(window.transparent, "overlay must be transparent");
        assert!(!window.shadow, "overlay must have no shadow");
        assert!(window.always_on_top, "overlay must stay on top");
        assert!(
            window.visible_on_all_workspaces,
            "overlay must follow the user across Spaces"
        );
        assert!(!window.resizable, "overlay must not be resizable");
        assert!(!window.focusable, "overlay must never take focus");
        assert!(!window.focus, "overlay must not be focused at launch");
        assert!(!window.visible, "overlay starts hidden until it is placed");
    }

    #[test]
    fn default_capability_is_only_for_the_strip() {
        let capability: serde_json::Value =
            serde_json::from_str(include_str!("../capabilities/default.json")).unwrap();
        assert_eq!(capability["windows"], serde_json::json!([STRIP]));
        assert_eq!(
            capability["permissions"],
            serde_json::json!([
                "core:default",
                "core:window:allow-close",
                "allow-accessibility-granted",
                "allow-open-accessibility-settings"
            ])
        );
    }

    #[test]
    fn only_closing_the_strip_quits_the_app() {
        assert!(closes_app(STRIP, &WindowEvent::Destroyed));
        assert!(!closes_app(OVERLAY, &WindowEvent::Destroyed));
        assert!(!closes_app(STRIP, &WindowEvent::Focused(false)));
    }
}
