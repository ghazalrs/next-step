/// The app's compiled-in configuration from `tauri.conf.json`.
///
/// `generate_context!` may only be expanded once per crate (on macOS it embeds
/// an Info.plist symbol), so everything that needs the context goes through here.
fn context() -> tauri::Context {
    tauri::generate_context!()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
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
}
