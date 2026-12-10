mod strip;

use tauri::{LogicalSize, Manager};

/// The app's compiled-in configuration from `tauri.conf.json`.
///
/// `generate_context!` may only be expanded once per crate (on macOS it embeds
/// an Info.plist symbol), so everything that needs the context goes through here.
fn context() -> tauri::Context {
    tauri::generate_context!()
}

/// Moves the strip to the top centre of the main screen, then shows and focuses it.
///
/// The window starts hidden (`"visible": false`) so it never flashes at the default
/// position. If the screen can't be read, the strip is shown wherever Tauri put it.
fn place_and_show_strip(app: &tauri::App) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window("main") else {
        return Ok(());
    };

    if let (Some(monitor), Some(config)) =
        (window.primary_monitor()?, app.config().app.windows.first())
    {
        let size = LogicalSize::new(config.width, config.height);
        let position = strip::strip_position(monitor.work_area(), monitor.scale_factor(), size);
        window.set_position(position)?;
    }

    window.show()?;
    window.set_focus()?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            place_and_show_strip(app)?;
            Ok(())
        })
        .run(context())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::context;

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

        assert_eq!(app.windows.len(), 1);
        let window = &app.windows[0];
        assert_eq!(window.label, "main");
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
    }
}
