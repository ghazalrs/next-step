//! Turns what the reader found into the short list of elements. Makes no system calls.

use super::{Area, Element, Frame, RawNode, rules};

const MAX_LABEL_CHARS: usize = 200;

/// Lists the controls and visible text under the top element of each part. `screens` are
/// the frames of the user's screens.
pub fn reduce(parts: &[(Area, RawNode)], screens: &[Frame]) -> Vec<Element> {
    let mut elements = Vec::new();
    for (area, root) in parts {
        let top = Place {
            area: *area,
            depth: 0,
            screens,
            visible: match area {
                Area::Window => Visible::Within(root.frame),
                _ => Visible::On(screens),
            },
            covered: Covered::Nothing,
        };
        for child in &root.children {
            add(child, &top, &mut elements);
        }
    }
    elements
}

/// Where an element is.
#[derive(Clone, Copy)]
struct Place<'a> {
    area: Area,
    depth: usize,
    screens: &'a [Frame],
    visible: Visible<'a>,
    covered: Covered<'a>,
}

/// The part of the screen an element can show in.
#[derive(Clone, Copy)]
enum Visible<'a> {
    /// The window, cut down by each scroll area. `None` if the window gave no frame.
    Within(Option<Frame>),
    /// Anywhere on these screens.
    On(&'a [Frame]),
}

impl Visible<'_> {
    fn shows(&self, frame: &Frame) -> bool {
        let overlaps = |area: &Frame| !area.intersection(frame).is_empty();
        match self {
            Visible::Within(area) => area.as_ref().is_none_or(overlaps),
            Visible::On(screens) => screens.iter().any(overlaps),
        }
    }
}

/// Text that the enclosing element's label already says, so it isn't listed again.
#[derive(Clone, Copy)]
enum Covered<'a> {
    Nothing,
    Everything,
    Only(&'a str),
}

impl Covered<'_> {
    fn includes(&self, label: &str) -> bool {
        match self {
            Covered::Nothing => false,
            Covered::Everything => true,
            Covered::Only(covered) => *covered == label,
        }
    }
}

fn add(node: &RawNode, place: &Place, elements: &mut Vec<Element>) {
    let mut inside = *place;
    if node.role == "AXScrollArea"
        && let Some(area) = node.frame
        && let Visible::Within(visible) = place.visible
    {
        inside.visible = Visible::Within(Some(match visible {
            Some(visible) => visible.intersection(&area),
            None => area,
        }));
    }
    if node.role == rules::MENU {
        // An open menu can reach outside the window or the control it belongs to.
        inside.area = Area::Menu;
        inside.visible = Visible::On(place.screens);
        inside.covered = Covered::Nothing;
    }

    let (label, from_inside) = label(node);
    let frame = node.frame.filter(|frame| !frame.is_empty());
    if let (Some(role), Some(frame)) = (rules::plain_role(&node.role, &node.subrole), frame)
        && is_listed(role, &label, &place.covered)
    {
        elements.push(Element {
            id: elements.len() + 1,
            depth: place.depth,
            area: place.area,
            role,
            label: label.clone(),
            frame,
            on_screen: place.visible.shows(&frame),
        });
        inside.depth += 1;
        inside.covered = if from_inside {
            Covered::Everything
        } else if rules::named_by_text_inside(&node.role) {
            Covered::Only(&label)
        } else {
            Covered::Nothing
        };
    }

    let look_inside = rules::look_inside(&node.role, &node.subrole, node.frame);
    for child in &node.children {
        if look_inside.includes(&child.role) {
            add(child, &inside, elements);
        }
    }
}

/// Controls are listed even without a name. Text and images are only worth listing if they
/// say something new, and a menu item without a name is a separator.
fn is_listed(role: &str, label: &str, covered: &Covered) -> bool {
    match role {
        "text" => !label.is_empty() && !covered.includes(label),
        "image" | "menu item" => !label.is_empty(),
        _ => true,
    }
}

/// The element's label, and whether it came from the text inside it.
fn label(node: &RawNode) -> (String, bool) {
    let names = &node.names;
    let own = [
        &names.text,
        &names.title,
        &names.titled_by,
        &names.description,
        &names.filename,
    ];
    if let Some(label) = own.into_iter().flatten().find_map(|name| tidy(name)) {
        return (label, false);
    }
    if rules::named_by_text_inside(&node.role) {
        let mut texts = Vec::new();
        texts_inside(node, &mut texts);
        if let Some(label) = tidy(&texts.join(" ")) {
            return (label, true);
        }
    }
    let placeholder = names.placeholder.as_deref().and_then(tidy);
    let standard = || rules::standard_name(&node.subrole).map(String::from);
    (placeholder.or_else(standard).unwrap_or_default(), false)
}

/// Collects the text and file names under an element, leaving out text that belongs to a
/// control inside it.
fn texts_inside<'a>(node: &'a RawNode, texts: &mut Vec<&'a str>) {
    let look_inside = rules::look_inside(&node.role, &node.subrole, node.frame);
    if look_inside != rules::Inside::Everything {
        return;
    }
    for child in &node.children {
        match rules::plain_role(&child.role, &child.subrole) {
            Some("text") => texts.extend(child.names.text.as_deref()),
            Some("text field") => texts.extend(child.names.filename.as_deref()),
            Some(_) => {}
            None => texts_inside(child, texts),
        }
    }
}

/// One line without extra spaces, cut to a sensible length. `None` if nothing is left.
fn tidy(name: &str) -> Option<String> {
    let line = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut: String = line.chars().take(MAX_LABEL_CHARS).collect();
    (!cut.is_empty()).then_some(cut)
}

#[cfg(test)]
mod tests {
    use super::{MAX_LABEL_CHARS, reduce};
    use crate::screen::{Area, Element, Frame, Names, RawNode};

    const WINDOW: Frame = frame(100.0, 100.0, 400.0, 300.0);
    const SCREEN: Frame = frame(0.0, 0.0, 1000.0, 800.0);
    /// Somewhere inside the window.
    const INSIDE: Frame = frame(120.0, 120.0, 50.0, 20.0);

    const fn frame(x: f64, y: f64, width: f64, height: f64) -> Frame {
        Frame {
            x,
            y,
            width,
            height,
        }
    }

    fn node(role: &str, children: Vec<RawNode>) -> RawNode {
        RawNode {
            role: role.into(),
            frame: Some(INSIDE),
            children,
            ..RawNode::default()
        }
    }

    fn titled(role: &str, title: &str, children: Vec<RawNode>) -> RawNode {
        let mut node = node(role, children);
        node.names.title = Some(title.into());
        node
    }

    fn text(value: &str) -> RawNode {
        let mut node = node("AXStaticText", vec![]);
        node.names.text = Some(value.into());
        node
    }

    fn at(frame: Frame, mut node: RawNode) -> RawNode {
        node.frame = Some(frame);
        node
    }

    fn reduced(children: Vec<RawNode>) -> Vec<Element> {
        let window = at(WINDOW, node("AXWindow", children));
        reduce(&[(Area::Window, window)], &[SCREEN])
    }

    fn menu(children: Vec<RawNode>) -> RawNode {
        at(frame(20.0, 30.0, 200.0, 300.0), node("AXMenu", children))
    }

    /// The result as (area, role, label).
    fn areas(elements: &[Element]) -> Vec<(Area, &str, &str)> {
        let areas = elements.iter();
        areas
            .map(|element| (element.area, element.role, element.label.as_str()))
            .collect()
    }

    /// The result as (depth, role, label), which is what most rules are about.
    fn outline(elements: &[Element]) -> Vec<(usize, &str, &str)> {
        let outline = elements.iter();
        outline
            .map(|element| (element.depth, element.role, element.label.as_str()))
            .collect()
    }

    #[test]
    fn containers_are_dropped_and_their_children_move_up() {
        let elements = reduced(vec![node(
            "AXGroup",
            vec![
                node("AXSplitGroup", vec![titled("AXButton", "Open", vec![])]),
                text("Ready"),
            ],
        )]);
        assert_eq!(
            outline(&elements),
            [(0, "button", "Open"), (0, "text", "Ready")]
        );
        assert_eq!(elements.iter().map(|e| e.id).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(elements[0].frame, INSIDE);
    }

    #[test]
    fn rows_are_named_by_the_text_inside_which_is_not_repeated() {
        let elements = reduced(vec![node(
            "AXRow",
            vec![node(
                "AXCell",
                vec![text("Night mode"), node("AXCheckBox", vec![])],
            )],
        )]);
        assert_eq!(
            outline(&elements),
            [(0, "row", "Night mode"), (1, "checkbox", "")]
        );
    }

    #[test]
    fn a_row_is_not_named_by_the_text_of_a_button_inside_it() {
        let elements = reduced(vec![node(
            "AXRow",
            vec![
                text("Printer"),
                node("AXButton", vec![text("Remove")]),
                text("Idle"),
            ],
        )]);
        assert_eq!(
            outline(&elements),
            [(0, "row", "Printer Idle"), (1, "button", "Remove")]
        );
    }

    #[test]
    fn a_titled_button_only_hides_text_that_repeats_its_title() {
        let elements = reduced(vec![titled(
            "AXButton",
            "Share",
            vec![text("Share"), text("3 people")],
        )]);
        assert_eq!(
            outline(&elements),
            [(0, "button", "Share"), (1, "text", "3 people")]
        );
    }

    #[test]
    fn labels_use_the_first_name_that_says_something() {
        let mut field = node("AXTextField", vec![]);
        field.names = Names {
            title: Some("  ".into()),
            titled_by: Some("Full name".into()),
            description: Some("Name field".into()),
            filename: None,
            placeholder: Some("Type here".into()),
            text: None,
        };
        let label = |field: &RawNode| reduced(vec![field.clone()])[0].label.clone();

        assert_eq!(label(&field), "Full name");
        field.names.titled_by = None;
        assert_eq!(label(&field), "Name field");
        field.names.description = None;
        assert_eq!(label(&field), "Type here");
        field.names.placeholder = None;
        assert_eq!(label(&field), "", "kept, with an empty label");
        field.names.title = Some("Name".into());
        assert_eq!(label(&field), "Name");
    }

    #[test]
    fn a_file_row_is_named_by_the_file_but_not_by_what_is_typed() {
        let mut field = node("AXTextField", vec![text("half typed")]);
        field.names.filename = Some("tulips.txt".into());
        let elements = reduced(vec![node("AXRow", vec![field, text("12 KB")])]);
        assert_eq!(
            outline(&elements),
            [
                (0, "row", "tulips.txt 12 KB"),
                (1, "text field", "tulips.txt")
            ]
        );
    }

    #[test]
    fn window_buttons_get_their_standard_names() {
        let mut close = node("AXButton", vec![]);
        close.subrole = "AXCloseButton".into();
        let mut named = titled("AXButton", "Done", vec![]);
        named.subrole = "AXCloseButton".into();
        assert_eq!(
            outline(&reduced(vec![close, named])),
            [(0, "button", "Close window"), (0, "button", "Done")]
        );
    }

    #[test]
    fn labels_are_one_line_and_cut_when_long() {
        let long = "é".repeat(MAX_LABEL_CHARS + 50);
        let elements = reduced(vec![text("Two\n  lines "), text(&long)]);
        assert_eq!(elements[0].label, "Two lines");
        assert_eq!(elements[1].label.chars().count(), MAX_LABEL_CHARS);
    }

    #[test]
    fn empty_text_unnamed_images_and_sizeless_elements_are_dropped() {
        let sizeless = at(
            frame(120.0, 120.0, 0.0, 20.0),
            titled("AXButton", "Hidden", vec![text("Still here")]),
        );
        let mut frameless = titled("AXButton", "Nowhere", vec![]);
        frameless.frame = None;
        let elements = reduced(vec![
            text("  "),
            node("AXImage", vec![]),
            titled("AXImage", "Logo", vec![]),
            sizeless,
            frameless,
        ]);
        assert_eq!(
            outline(&elements),
            [(0, "image", "Logo"), (0, "text", "Still here")]
        );
    }

    #[test]
    fn text_inside_a_text_field_is_never_listed() {
        let typed = || vec![text("typed by the user")];
        let mut password = node("AXTextField", typed());
        password.subrole = "AXSecureTextField".into();
        let elements = reduced(vec![
            node("AXTextField", typed()),
            node("AXTextArea", typed()),
            password,
            node("AXRow", vec![node("AXTextField", typed())]),
        ]);
        assert_eq!(elements.len(), 5);
        assert!(elements.iter().all(|element| element.label.is_empty()));
    }

    #[test]
    fn every_part_has_its_area_and_ids_do_not_repeat() {
        let mut wifi = titled("AXMenuBarItem", "Wi-Fi", vec![]);
        wifi.subrole = "AXMenuExtra".into();
        let mut separator = node("AXDockItem", vec![]);
        separator.subrole = "AXSeparatorDockItem".into();
        let dock_list = node(
            "AXList",
            vec![titled("AXDockItem", "Maps", vec![]), separator],
        );
        let parts = [
            (
                Area::MenuBar,
                node("AXMenuBar", vec![titled("AXMenuBarItem", "File", vec![])]),
            ),
            (Area::MenuBar, node("AXMenuBar", vec![wifi])),
            (Area::Dock, node("AXApplication", vec![dock_list])),
            (
                Area::Window,
                at(
                    WINDOW,
                    node("AXWindow", vec![titled("AXButton", "Open", vec![])]),
                ),
            ),
        ];
        let elements = reduce(&parts, &[SCREEN]);
        assert_eq!(
            areas(&elements),
            [
                (Area::MenuBar, "menu", "File"),
                (Area::MenuBar, "menu bar icon", "Wi-Fi"),
                (Area::Dock, "dock icon", "Maps"),
                (Area::Window, "button", "Open"),
            ]
        );
        let ids: Vec<_> = elements.iter().map(|element| element.id).collect();
        assert_eq!(ids, [1, 2, 3, 4]);
    }

    #[test]
    fn only_open_menus_are_listed_without_their_separators() {
        let recent = titled("AXMenuItem", "Secret plans", vec![]);
        let closed = at(frame(0.0, 800.0, 0.0, 0.0), node("AXMenu", vec![recent]));
        let submenu = menu(vec![titled("AXMenuItem", "Name", vec![])]);
        let open = menu(vec![
            titled("AXMenuItem", "As List", vec![]),
            node("AXMenuItem", vec![]),
            titled("AXMenuItem", "Sort By", vec![submenu]),
            titled("AXMenuItem", "Share", vec![closed.clone()]),
        ]);
        let bar = node(
            "AXMenuBar",
            vec![
                titled("AXMenuBarItem", "File", vec![closed]),
                titled("AXMenuBarItem", "View", vec![open]),
            ],
        );
        let elements = reduce(&[(Area::MenuBar, bar)], &[SCREEN]);
        assert_eq!(
            outline(&elements),
            [
                (0, "menu", "File"),
                (0, "menu", "View"),
                (1, "menu item", "As List"),
                (1, "menu item", "Sort By"),
                (2, "menu item", "Name"),
                (1, "menu item", "Share"),
            ]
        );
        assert_eq!(elements[1].area, Area::MenuBar);
        assert!(elements[2..].iter().all(|e| e.area == Area::Menu));
    }

    #[test]
    fn a_right_click_menu_in_a_text_area_is_listed_without_the_typed_text() {
        // It opens over the edge of the window.
        let paste = at(
            frame(20.0, 40.0, 60.0, 20.0),
            titled("AXMenuItem", "Paste", vec![]),
        );
        let area = node(
            "AXTextArea",
            vec![text("typed by the user"), menu(vec![paste])],
        );
        let elements = reduced(vec![node("AXScrollArea", vec![area])]);
        assert_eq!(
            areas(&elements),
            [
                (Area::Window, "text area", ""),
                (Area::Menu, "menu item", "Paste"),
            ]
        );
        assert!(elements[1].on_screen);
    }

    #[test]
    fn a_dock_below_every_screen_is_marked() {
        let icon = |y| at(frame(300.0, y, 50.0, 60.0), node("AXDockItem", vec![]));
        let dock = node("AXApplication", vec![icon(740.0), icon(800.0)]);
        let shown = |screens: &[Frame]| -> Vec<bool> {
            let elements = reduce(&[(Area::Dock, dock.clone())], screens);
            elements.iter().map(|element| element.on_screen).collect()
        };
        assert_eq!(shown(&[SCREEN]), [true, false]);
        let below = frame(0.0, 800.0, 1000.0, 800.0);
        assert_eq!(shown(&[SCREEN, below]), [true, true]);
    }

    #[test]
    fn scrolled_out_elements_are_kept_and_marked() {
        let list = frame(100.0, 100.0, 200.0, 100.0);
        let elements = reduced(vec![
            at(
                list,
                node(
                    "AXScrollArea",
                    vec![
                        at(frame(110.0, 110.0, 180.0, 20.0), text("In view")),
                        at(frame(110.0, 190.0, 180.0, 20.0), text("Partly")),
                        // Inside the window, but below the list's visible part.
                        at(frame(110.0, 250.0, 180.0, 20.0), text("Further down")),
                    ],
                ),
            ),
            at(frame(110.0, 250.0, 180.0, 20.0), text("Below the list")),
            at(frame(110.0, 900.0, 180.0, 20.0), text("Outside the window")),
        ]);
        let shown: Vec<_> = elements
            .iter()
            .map(|e| (e.label.as_str(), e.on_screen))
            .collect();
        assert_eq!(
            shown,
            [
                ("In view", true),
                ("Partly", true),
                ("Further down", false),
                ("Below the list", true),
                ("Outside the window", false),
            ]
        );
    }
}
