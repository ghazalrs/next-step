//! Reads the window the user is working in, the menu bar, open menus and the Dock, and
//! reduces them to one short list of elements.
//!
//! `reader` talks to macOS and returns plain `RawNode`s. `reduce` turns those into the
//! result, and `rules` decides what may be read and what is kept. Nothing read from the
//! screen is logged, saved or sent.

mod budget;
#[cfg(target_os = "macos")]
mod reader;
mod reduce;
mod rules;

use serde::Serialize;

/// A rectangle in points from the top left of the main screen, as macOS reports it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Frame {
    fn is_empty(&self) -> bool {
        self.width <= 0.0 || self.height <= 0.0
    }

    /// The part both rectangles share. Empty if they don't overlap.
    fn intersection(&self, other: &Frame) -> Frame {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        Frame {
            x,
            y,
            width: (self.x + self.width).min(other.x + other.width) - x,
            height: (self.y + self.height).min(other.y + other.height) - y,
        }
    }
}

/// Which part of the screen an element is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Area {
    #[serde(rename = "menu bar")]
    MenuBar,
    /// An open menu, wherever it was opened from.
    Menu,
    Dock,
    Window,
}

/// One control or piece of visible text.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Element {
    /// Its number in this reading, from 1. It means nothing in the next one.
    pub id: usize,
    /// How many listed elements it is inside.
    pub depth: usize,
    pub area: Area,
    pub role: &'static str,
    /// Empty if the app gives it no name.
    pub label: String,
    pub frame: Frame,
    /// False if it is scrolled out of view, or off the screen like a hidden Dock.
    pub on_screen: bool,
}

/// What is in the menu bar, the Dock and the front window, in that order.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScreenTree {
    pub app: String,
    /// The title of the front window. `None` if no window is open.
    pub window: Option<String>,
    pub elements: Vec<Element>,
    /// True if a limit was reached, so some elements are missing.
    pub truncated: bool,
}

/// An element as the reader found it, before anything is dropped or renamed.
#[derive(Debug, Clone, Default)]
struct RawNode {
    role: String,
    subrole: String,
    frame: Option<Frame>,
    names: Names,
    children: Vec<RawNode>,
}

/// The texts that can name an element. Only those `rules::names_to_read` allows are set.
#[derive(Debug, Clone, Default)]
struct Names {
    title: Option<String>,
    /// The text of the separate element that titles this one.
    titled_by: Option<String>,
    description: Option<String>,
    /// The saved name of the file it stands for, in Finder.
    filename: Option<String>,
    placeholder: Option<String>,
    /// The content of static text. Never set for anything else.
    text: Option<String>,
}

/// Why nothing could be read. The inspector has a plain message for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ReadError {
    NoPermission,
    NoApp,
    NotResponding,
}

/// Reads the menu bar, the Dock and the front window of the last app the user was in, other
/// than Next Step.
///
/// Runs off the main thread, because the other app may be slow to answer.
#[tauri::command(async)]
pub fn read_screen() -> Result<ScreenTree, ReadError> {
    if !crate::permission::accessibility_granted() {
        return Err(ReadError::NoPermission);
    }
    let app = crate::front_app::remembered().ok_or(ReadError::NoApp)?;
    #[cfg(target_os = "macos")]
    {
        let reading = reader::read(app.pid)?;
        Ok(ScreenTree {
            app: app.name,
            window: reading.window,
            elements: reduce::reduce(&reading.parts, &reading.screens),
            truncated: reading.truncated,
        })
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
        Err(ReadError::NoApp)
    }
}
