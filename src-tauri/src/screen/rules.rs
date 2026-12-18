//! What each kind of element is called, what may be read from it, and whether to look
//! inside it. All decisions about what is read from the screen are here.

use super::Frame;

/// A text that can be read from an element to name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameSource {
    Title,
    TitledBy,
    Description,
    /// The saved name of the file an element stands for. Finder shows file names in text
    /// fields so they can be renamed; this is the file's name, not what is being typed.
    Filename,
    Placeholder,
    /// The element's `AXValue`. For a text field that is what the user typed, so this is
    /// only ever allowed for static text.
    Text,
}

/// The plain name for a kept element, or `None` for layout containers and decoration.
pub fn plain_role(role: &str, subrole: &str) -> Option<&'static str> {
    Some(match (role, subrole) {
        (_, "AXSecureTextField") => "password field",
        (_, "AXSearchField") => "search field",
        ("AXCheckBox", "AXSwitch" | "AXToggle") => "switch",
        ("AXRadioButton", "AXTabButton") => "tab",
        ("AXButton", _) => "button",
        ("AXCheckBox", _) => "checkbox",
        ("AXRadioButton", _) => "radio button",
        ("AXTextField", _) => "text field",
        ("AXTextArea", _) => "text area",
        ("AXComboBox", _) => "combo box",
        ("AXDateField" | "AXTimeField", _) => "date field",
        ("AXPopUpButton", _) => "pop-up button",
        ("AXMenuButton", _) => "menu button",
        ("AXMenuItem", _) => "menu item",
        ("AXMenuBarItem", "AXMenuExtra") => "menu bar icon",
        ("AXMenuBarItem", _) => "menu",
        ("AXDockItem", "AXSeparatorDockItem") => return None,
        ("AXDockItem", _) => "dock icon",
        ("AXSlider", _) => "slider",
        ("AXIncrementor", _) => "stepper",
        ("AXColorWell", _) => "colour well",
        ("AXDisclosureTriangle", _) => "disclosure triangle",
        ("AXLink", _) => "link",
        ("AXRow", _) => "row",
        ("AXHeading", _) => "heading",
        ("AXImage", _) => "image",
        ("AXStaticText", _) => "text",
        _ => return None,
    })
}

/// Whether the user can type in this element. What's inside it is never read either:
/// web pages list typed text as static text inside the field.
pub fn is_text_entry(role: &str, subrole: &str) -> bool {
    matches!(
        role,
        "AXTextField" | "AXTextArea" | "AXComboBox" | "AXDateField" | "AXTimeField"
    ) || matches!(subrole, "AXSecureTextField" | "AXSearchField")
}

/// Which of the elements inside another one may be looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inside {
    Everything,
    /// Only menus. A right-click menu in a text field is listed inside that field, beside
    /// the typed text.
    Menus,
    Nothing,
}

impl Inside {
    /// Whether an element with this role may be looked at.
    pub fn includes(self, role: &str) -> bool {
        match self {
            Inside::Everything => true,
            Inside::Menus => role == MENU,
            Inside::Nothing => false,
        }
    }
}

pub const MENU: &str = "AXMenu";

/// Which of the elements inside this one to look at. A menu without a size is closed, and
/// its items, such as recent files, are never read.
pub fn look_inside(role: &str, subrole: &str, frame: Option<Frame>) -> Inside {
    if is_text_entry(role, subrole) {
        return Inside::Menus;
    }
    if role == MENU && frame.is_none_or(|frame| frame.is_empty()) {
        return Inside::Nothing;
    }
    let decoration = matches!(
        role,
        "AXStaticText"
            | "AXScrollBar"
            | "AXSplitter"
            | "AXGrowArea"
            | "AXRuler"
            // A table lists its cells under both its rows and its columns.
            | "AXColumn"
    );
    if decoration {
        Inside::Nothing
    } else {
        Inside::Everything
    }
}

/// Whether an element can be named by the text inside it.
pub fn named_by_text_inside(role: &str) -> bool {
    matches!(
        role,
        "AXRow" | "AXButton" | "AXLink" | "AXHeading" | "AXMenuItem"
    )
}

/// A name for the standard window buttons, which have none of their own.
pub fn standard_name(subrole: &str) -> Option<&'static str> {
    Some(match subrole {
        "AXCloseButton" => "Close window",
        "AXMinimizeButton" => "Minimize window",
        "AXZoomButton" => "Zoom window",
        "AXFullScreenButton" => "Full screen",
        _ => return None,
    })
}

/// The texts that may be read to name an element. `editable` is true for anything inside
/// something the user can type in.
pub fn names_to_read(role: &str, subrole: &str, editable: bool) -> &'static [NameSource] {
    use NameSource::{Description, Filename, Placeholder, Text, Title, TitledBy};

    if role == "AXStaticText" {
        return if editable || is_text_entry(role, subrole) {
            &[]
        } else {
            &[Text]
        };
    }
    if role == "AXImage" || (role == "AXTextField" && subrole.is_empty()) {
        return &[Title, TitledBy, Description, Filename, Placeholder];
    }
    if is_text_entry(role, subrole) {
        return &[Title, TitledBy, Description, Placeholder];
    }
    if plain_role(role, subrole).is_some() {
        return &[Title, TitledBy, Description];
    }
    &[]
}

#[cfg(test)]
mod tests {
    use super::{
        Frame, Inside, MENU,
        NameSource::{self, Text},
        look_inside, names_to_read, plain_role,
    };

    const SOMEWHERE: Option<Frame> = Some(Frame {
        x: 10.0,
        y: 10.0,
        width: 80.0,
        height: 20.0,
    });

    /// Everything a user can type in, as (role, subrole).
    const TEXT_ENTRIES: [(&str, &str); 8] = [
        ("AXTextField", ""),
        ("AXTextField", "AXSecureTextField"),
        ("AXTextField", "AXSearchField"),
        ("AXTextArea", ""),
        ("AXComboBox", ""),
        ("AXDateField", ""),
        ("AXTimeField", ""),
        ("AXUnknown", "AXSecureTextField"),
    ];

    #[test]
    fn only_static_text_has_its_value_read() {
        assert_eq!(names_to_read("AXStaticText", "", false), [Text]);
        let others = ["AXButton", "AXCheckBox", "AXSlider", "AXPopUpButton"];
        let others = others.map(|role| (role, ""));
        for (role, subrole) in TEXT_ENTRIES.into_iter().chain(others) {
            let names = names_to_read(role, subrole, false);
            assert!(!names.contains(&Text), "{role} {subrole}");
            assert!(names.contains(&NameSource::Title), "{role} {subrole}");
        }
    }

    #[test]
    fn typed_text_is_never_reached() {
        for (role, subrole) in TEXT_ENTRIES {
            let inside = look_inside(role, subrole, SOMEWHERE);
            assert!(!inside.includes("AXStaticText"), "{role} {subrole}");
            assert!(!inside.includes("AXGroup"), "{role} {subrole}");
            assert!(inside.includes(MENU), "{role} {subrole}");
        }
        assert!(names_to_read("AXStaticText", "", true).is_empty());
        assert!(names_to_read("AXStaticText", "AXSecureTextField", false).is_empty());
    }

    #[test]
    fn containers_have_nothing_read_but_are_looked_into() {
        for role in ["AXGroup", "AXScrollArea", "AXCell", "AXWebArea", "AXWindow"] {
            assert_eq!(plain_role(role, ""), None, "{role}");
            assert!(names_to_read(role, "", false).is_empty(), "{role}");
            let inside = look_inside(role, "", SOMEWHERE);
            assert_eq!(inside, Inside::Everything, "{role}");
        }
    }

    #[test]
    fn only_open_menus_are_looked_into() {
        let closed = Frame {
            x: 0.0,
            y: 982.0,
            width: 0.0,
            height: 0.0,
        };
        assert_eq!(look_inside(MENU, "", SOMEWHERE), Inside::Everything);
        assert_eq!(look_inside(MENU, "", Some(closed)), Inside::Nothing);
        assert_eq!(look_inside(MENU, "", None), Inside::Nothing);
        assert!(names_to_read(MENU, "", false).is_empty());
    }

    #[test]
    fn decoration_and_repeated_columns_are_not_looked_into() {
        for role in ["AXScrollBar", "AXSplitter", "AXColumn"] {
            assert_eq!(plain_role(role, ""), None, "{role}");
            let inside = look_inside(role, "", SOMEWHERE);
            assert_eq!(inside, Inside::Nothing, "{role}");
        }
    }

    #[test]
    fn roles_get_plain_names() {
        for (role, subrole, name) in [
            ("AXButton", "AXCloseButton", "button"),
            ("AXCheckBox", "", "checkbox"),
            ("AXCheckBox", "AXSwitch", "switch"),
            ("AXRadioButton", "", "radio button"),
            ("AXRadioButton", "AXTabButton", "tab"),
            ("AXTextField", "", "text field"),
            ("AXTextField", "AXSecureTextField", "password field"),
            ("AXTextField", "AXSearchField", "search field"),
            ("AXPopUpButton", "", "pop-up button"),
            ("AXMenuButton", "", "menu button"),
            ("AXMenuItem", "", "menu item"),
            ("AXMenuBarItem", "", "menu"),
            ("AXMenuBarItem", "AXMenuExtra", "menu bar icon"),
            ("AXDockItem", "AXApplicationDockItem", "dock icon"),
            ("AXDockItem", "AXTrashDockItem", "dock icon"),
            ("AXSlider", "", "slider"),
            ("AXLink", "", "link"),
            ("AXRow", "AXOutlineRow", "row"),
            ("AXHeading", "", "heading"),
            ("AXImage", "", "image"),
            ("AXStaticText", "", "text"),
        ] {
            assert_eq!(plain_role(role, subrole), Some(name), "{role} {subrole}");
        }
    }
}
