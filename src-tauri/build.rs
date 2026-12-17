fn main() {
    // Declaring the app's commands means a window can only call the ones its capability
    // allows. Undeclared commands are open to every window, including the overlay.
    let commands = &[
        "accessibility_granted",
        "open_accessibility_settings",
        "read_front_window",
    ];
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(commands));
    tauri_build::try_build(attributes).expect("failed to run the Tauri build script");
}
