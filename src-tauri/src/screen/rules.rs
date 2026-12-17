//! What each kind of element is called, what may be read from it, and whether to look
//! inside it. All decisions about what is read from the screen are here.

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

/// Whether to look at the elements inside this one.
pub fn look_inside(role: &str, subrole: &str) -> bool {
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
    !decoration && !is_text_entry(role, subrole)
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
        NameSource::{self, Text},
        look_inside, names_to_read, plain_role,
    };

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
            assert!(!look_inside(role, subrole), "{role} {subrole}");
        }
        assert!(names_to_read("AXStaticText", "", true).is_empty());
        assert!(names_to_read("AXStaticText", "AXSecureTextField", false).is_empty());
    }

    #[test]
    fn containers_have_nothing_read_but_are_looked_into() {
        for role in ["AXGroup", "AXScrollArea", "AXCell", "AXWebArea", "AXWindow"] {
            assert_eq!(plain_role(role, ""), None, "{role}");
            assert!(names_to_read(role, "", false).is_empty(), "{role}");
            assert!(look_inside(role, ""), "{role}");
        }
    }

    #[test]
    fn decoration_and_repeated_columns_are_not_looked_into() {
        for role in ["AXScrollBar", "AXSplitter", "AXColumn"] {
            assert_eq!(plain_role(role, ""), None, "{role}");
            assert!(!look_inside(role, ""), "{role}");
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
