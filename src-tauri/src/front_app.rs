//! Remembers the app the user is working in.
//!
//! Clicking the strip makes Next Step the active app, so the frontmost app is often the
//! wrong one to read. This keeps the last active app that isn't Next Step.

use std::sync::Mutex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct App {
    pub pid: i32,
    pub name: String,
}

static REMEMBERED: Mutex<Option<App>> = Mutex::new(None);

/// The last active app that isn't Next Step, if there has been one.
pub fn remembered() -> Option<App> {
    REMEMBERED.lock().unwrap().clone()
}

/// Which app to remember once `activated` has become active.
fn next(remembered: Option<App>, activated: App, own_pid: i32) -> Option<App> {
    // Apps without a process ID report -1, and can't be read.
    if activated.pid == own_pid || activated.pid <= 0 {
        remembered
    } else {
        Some(activated)
    }
}

#[cfg(target_os = "macos")]
pub use platform::start;

#[cfg(target_os = "macos")]
mod platform {
    use std::ptr::NonNull;

    use block2::RcBlock;
    use objc2_app_kit::{
        NSRunningApplication, NSWorkspace, NSWorkspaceApplicationKey,
        NSWorkspaceDidActivateApplicationNotification,
    };
    use objc2_foundation::NSNotification;

    use super::{App, REMEMBERED, next};

    /// Starts remembering, beginning with the app that is in front now.
    pub fn start() {
        let workspace = NSWorkspace::sharedWorkspace();
        if let Some(app) = workspace.frontmostApplication() {
            remember(&app);
        }

        let on_activate = RcBlock::new(|notification: NonNull<NSNotification>| {
            // SAFETY: the notification is valid for as long as this block runs.
            let info = unsafe { notification.as_ref() }.userInfo();
            // SAFETY: a constant string that AppKit sets when it loads and never changes.
            let key = unsafe { NSWorkspaceApplicationKey };
            let app = info.and_then(|info| info.objectForKey(key));
            if let Some(app) = app.and_then(|app| app.downcast::<NSRunningApplication>().ok()) {
                remember(&app);
            }
        });
        // SAFETY: the name is a constant string. The block captures nothing, so it can run
        // on any thread. The observer is never removed, because it lasts as long as the
        // app, and the notification centre keeps its own reference to it.
        unsafe {
            workspace
                .notificationCenter()
                .addObserverForName_object_queue_usingBlock(
                    Some(NSWorkspaceDidActivateApplicationNotification),
                    None,
                    None,
                    &on_activate,
                );
        }
    }

    fn remember(app: &NSRunningApplication) {
        let name = app.localizedName().map(|name| name.to_string());
        let app = App {
            pid: app.processIdentifier(),
            name: name.unwrap_or_default(),
        };
        let mut remembered = REMEMBERED.lock().unwrap();
        *remembered = next(remembered.take(), app, std::process::id().cast_signed());
    }
}

/// Does nothing yet: other platforms come later.
#[cfg(not(target_os = "macos"))]
pub fn start() {}

#[cfg(test)]
mod tests {
    use super::{App, next};

    const OWN_PID: i32 = 10;

    fn app(pid: i32) -> App {
        App {
            pid,
            name: format!("App {pid}"),
        }
    }

    #[test]
    fn another_app_replaces_the_remembered_one() {
        assert_eq!(next(None, app(20), OWN_PID), Some(app(20)));
        assert_eq!(next(Some(app(20)), app(30), OWN_PID), Some(app(30)));
    }

    #[test]
    fn next_step_never_replaces_the_remembered_app() {
        assert_eq!(next(Some(app(20)), app(OWN_PID), OWN_PID), Some(app(20)));
        assert_eq!(next(None, app(OWN_PID), OWN_PID), None);
    }

    #[test]
    fn an_app_without_a_process_id_is_ignored() {
        assert_eq!(next(Some(app(20)), app(-1), OWN_PID), Some(app(20)));
    }
}
