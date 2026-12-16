//! The macOS Accessibility permission: whether Next Step has it, and opening the place
//! where the user turns it on. Only the user can grant it.

/// Opens System Settings at Privacy & Security → Accessibility.
#[cfg(any(target_os = "macos", test))]
const ACCESSIBILITY_SETTINGS_URL: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";

/// Whether the user has given Next Step the Accessibility permission. Never prompts.
#[tauri::command]
pub fn accessibility_granted() -> bool {
    platform::is_trusted()
}

/// Asks macOS for the permission, which adds Next Step to the Accessibility list, then
/// opens that list in System Settings. Runs off the main thread, because it waits for
/// System Settings to be launched.
#[tauri::command(async)]
pub fn open_accessibility_settings() -> Result<(), String> {
    platform::request_trust();
    platform::open_settings().map_err(|error| format!("couldn't open System Settings: {error}"))
}

#[cfg(target_os = "macos")]
mod platform {
    use std::{io, process::Command};

    use objc2_core_foundation::{CFBoolean, CFDictionary, CFString};

    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        static kAXTrustedCheckOptionPrompt: &'static CFString;

        /// Returns a C `Boolean`, an unsigned char that is zero for false.
        fn AXIsProcessTrustedWithOptions(options: Option<&CFDictionary>) -> u8;
    }

    pub fn is_trusted() -> bool {
        // SAFETY: the options may be NULL, which means "don't prompt".
        unsafe { AXIsProcessTrustedWithOptions(None) != 0 }
    }

    /// Makes the official request. macOS shows its pop-up in the background, so the result
    /// says nothing about what the user will choose, and is ignored.
    pub fn request_trust() {
        // SAFETY: a constant string that the framework sets when it loads and never changes.
        let prompt = unsafe { kAXTrustedCheckOptionPrompt };
        let options = CFDictionary::from_slices(&[prompt], &[CFBoolean::new(true)]);
        // SAFETY: the dictionary has the documented key with a CFBoolean value, and lives
        // until the call returns.
        unsafe { AXIsProcessTrustedWithOptions(Some(options.as_opaque())) };
    }

    pub fn open_settings() -> io::Result<()> {
        let status = Command::new("/usr/bin/open")
            .arg(super::ACCESSIBILITY_SETTINGS_URL)
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(io::Error::other(format!("open failed with {status}")))
        }
    }
}

/// Other platforms have no such permission yet, so nothing stands in the user's way.
#[cfg(not(target_os = "macos"))]
mod platform {
    pub fn is_trusted() -> bool {
        true
    }

    pub fn request_trust() {}

    pub fn open_settings() -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::ACCESSIBILITY_SETTINGS_URL;

    #[test]
    fn settings_url_opens_the_accessibility_list() {
        assert_eq!(
            ACCESSIBILITY_SETTINGS_URL,
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
        );
    }
}
