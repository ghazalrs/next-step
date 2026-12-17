//! Reads a window's accessibility tree from macOS, asking only for what `rules` allows.

use std::{
    ffi::c_void,
    ptr::{self, NonNull},
    time::Instant,
};

use objc2_core_foundation::{
    CFArray, CFGetTypeID, CFRetained, CFString, CFType, CFTypeID, CGPoint, CGSize,
};

use super::{
    Frame, Names, RawNode, ReadError,
    budget::Budget,
    rules::{self, NameSource},
};

/// How long one question to the other app may take.
const MESSAGE_TIMEOUT_SECONDS: f32 = 0.5;

/// `AXError` values from `AXError.h`.
const AX_SUCCESS: i32 = 0;
const AX_CANNOT_COMPLETE: i32 = -25204;
const AX_API_DISABLED: i32 = -25211;

/// `AXValueType` values from `AXValue.h`.
const AX_VALUE_POINT: u32 = 1;
const AX_VALUE_SIZE: u32 = 2;

// `AXUIElementRef` and `AXValueRef` are Core Foundation objects, so they are passed as
// `CFType` here.
#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXUIElementGetTypeID() -> CFTypeID;
    fn AXUIElementCreateApplication(pid: i32) -> Option<NonNull<CFType>>;
    fn AXUIElementCreateSystemWide() -> Option<NonNull<CFType>>;
    fn AXUIElementSetMessagingTimeout(element: &CFType, seconds: f32) -> i32;
    fn AXUIElementCopyAttributeValue(
        element: &CFType,
        attribute: &CFString,
        value: *mut *mut CFType,
    ) -> i32;
    fn AXUIElementCopyMultipleAttributeValues(
        element: &CFType,
        attributes: &CFArray,
        options: u32,
        values: *mut *mut CFArray,
    ) -> i32;
    fn AXValueGetTypeID() -> CFTypeID;
    /// Returns a C `Boolean`, an unsigned char that is zero for false.
    fn AXValueGetValue(value: &CFType, value_type: u32, out: *mut c_void) -> u8;
}

pub struct Window {
    pub title: String,
    pub root: RawNode,
    pub truncated: bool,
}

/// Reads the focused window of the app with this process ID, or its main window.
pub fn read_window(pid: i32) -> Result<Window, ReadError> {
    limit_message_time();
    // SAFETY: any process ID is accepted. The function returns a new reference, which
    // `from_raw` takes over.
    let app = unsafe { AXUIElementCreateApplication(pid).map(|app| CFRetained::from_raw(app)) }
        .ok_or(ReadError::NoApp)?;
    let window = find_window(&app)?;

    let mut walk = Walk {
        started: Instant::now(),
        budget: Budget::default(),
    };
    let title = copy_attribute(&window, "AXTitle")?.and_then(string);
    let root = walk.read(&window, 0).ok_or(ReadError::NotResponding)?;
    Ok(Window {
        title: title.unwrap_or_default(),
        root,
        truncated: walk.budget.truncated(),
    })
}

/// Sets the time limit for every question this process asks other apps.
fn limit_message_time() {
    // SAFETY: the function takes nothing and returns a new reference, which `from_raw`
    // takes over.
    let system = unsafe { AXUIElementCreateSystemWide().map(|all| CFRetained::from_raw(all)) };
    if let Some(system) = system {
        // SAFETY: `system` is the system-wide element, which makes the limit global.
        unsafe { AXUIElementSetMessagingTimeout(&system, MESSAGE_TIMEOUT_SECONDS) };
    }
}

fn find_window(app: &CFType) -> Result<CFRetained<CFType>, ReadError> {
    for attribute in ["AXFocusedWindow", "AXMainWindow"] {
        if let Some(window) = copy_attribute(app, attribute)?.filter(|value| is_element(value)) {
            return Ok(window);
        }
    }
    Err(ReadError::NoWindow)
}

struct Walk {
    started: Instant,
    budget: Budget,
}

impl Walk {
    /// Reads an element and everything in it that `rules` lets us look at. `None` if it was
    /// left out, because of a limit or because the app didn't answer.
    fn read(&mut self, element: &CFType, depth: usize) -> Option<RawNode> {
        if !self.budget.allows(depth, self.started.elapsed()) {
            return None;
        }
        let Some(basics) = Basics::read(element) else {
            self.budget.missed();
            return None;
        };

        let names = read_names(element, &basics);
        let mut children = Vec::new();
        if rules::look_inside(&basics.role, &basics.subrole)
            && let Ok(Some(list)) = copy_attribute(element, "AXChildren")
        {
            for child in elements(list) {
                children.extend(self.read(&child, depth + 1));
            }
        }
        Some(RawNode {
            role: basics.role,
            subrole: basics.subrole,
            frame: basics.frame,
            names,
            children,
        })
    }
}

/// What has to be known about an element before deciding what else may be read.
struct Basics {
    role: String,
    subrole: String,
    frame: Option<Frame>,
    /// Inside something the user can type in, as far as the app says.
    editable: bool,
}

impl Basics {
    fn read(element: &CFType) -> Option<Self> {
        let attributes = [
            "AXRole",
            "AXSubrole",
            "AXPosition",
            "AXSize",
            "AXEditableAncestor",
        ];
        let mut values = copy_attributes(element, &attributes)?.into_iter();
        let mut next = || values.next().flatten();
        let role = next().and_then(string)?;
        let subrole = next().and_then(string).unwrap_or_default();
        let position = next().and_then(|value| point(&value));
        let size = next().and_then(|value| dimensions(&value));
        let editable = next().is_some_and(|value| is_element(&value));
        let frame = position.zip(size).map(|(position, size)| Frame {
            x: position.x,
            y: position.y,
            width: size.width,
            height: size.height,
        });
        Some(Self {
            role,
            subrole,
            frame,
            editable,
        })
    }
}

/// Reads the texts that may name this element, and no others.
fn read_names(element: &CFType, basics: &Basics) -> Names {
    let sources = rules::names_to_read(&basics.role, &basics.subrole, basics.editable);
    let mut names = Names::default();
    if sources.is_empty() {
        return names;
    }
    let attributes: Vec<_> = sources.iter().map(|source| attribute(*source)).collect();
    let values = copy_attributes(element, &attributes).unwrap_or_default();
    for (source, value) in sources.iter().zip(values) {
        match source {
            NameSource::Title => names.title = value.and_then(string),
            NameSource::TitledBy => {
                names.titled_by = value
                    .filter(|value| is_element(value))
                    .and_then(|title| title_text(&title));
            }
            NameSource::Description => names.description = value.and_then(string),
            NameSource::Filename => names.filename = value.and_then(string),
            NameSource::Placeholder => names.placeholder = value.and_then(string),
            NameSource::Text => names.text = value.and_then(string),
        }
    }
    names
}

fn attribute(source: NameSource) -> &'static str {
    match source {
        NameSource::Title => "AXTitle",
        NameSource::TitledBy => "AXTitleUIElement",
        NameSource::Description => "AXDescription",
        NameSource::Filename => "AXFilename",
        NameSource::Placeholder => "AXPlaceholderValue",
        NameSource::Text => "AXValue",
    }
}

/// The text of an element that titles another one. The same rules apply to reading it.
fn title_text(element: &CFType) -> Option<String> {
    let basics = Basics::read(element)?;
    let sources = rules::names_to_read(&basics.role, &basics.subrole, basics.editable);
    let source = [NameSource::Text, NameSource::Title]
        .into_iter()
        .find(|source| sources.contains(source))?;
    let value = copy_attribute(element, attribute(source)).ok()??;
    string(value)
}

/// One attribute, or `None` if the element doesn't have it.
fn copy_attribute(element: &CFType, name: &str) -> Result<Option<CFRetained<CFType>>, ReadError> {
    let mut value = ptr::null_mut();
    // SAFETY: `element` is an `AXUIElement`, and `value` is a valid place for the result.
    let error =
        unsafe { AXUIElementCopyAttributeValue(element, &CFString::from_str(name), &mut value) };
    match error {
        AX_SUCCESS => {
            // SAFETY: on success this is a new reference or NULL, and `from_raw` takes it over.
            Ok(NonNull::new(value).map(|value| unsafe { CFRetained::from_raw(value) }))
        }
        AX_CANNOT_COMPLETE => Err(ReadError::NotResponding),
        AX_API_DISABLED => Err(ReadError::NoPermission),
        _ => Ok(None),
    }
}

/// Several attributes in one message, in the order asked. Those the element doesn't have
/// come back as an error value, which the conversions below turn into `None`.
fn copy_attributes(element: &CFType, names: &[&str]) -> Option<Vec<Option<CFRetained<CFType>>>> {
    let names: Vec<_> = names.iter().map(|name| CFString::from_str(name)).collect();
    let names = CFArray::from_retained_objects(&names);
    let mut values = ptr::null_mut();
    // SAFETY: `element` is an `AXUIElement`, the array holds strings, and `values` is a
    // valid place for the result. Options 0 means carry on past missing attributes.
    let error = unsafe {
        AXUIElementCopyMultipleAttributeValues(element, names.as_opaque(), 0, &mut values)
    };
    if error != AX_SUCCESS {
        return None;
    }
    // SAFETY: on success this is a new reference, and `from_raw` takes it over.
    let values = unsafe { CFRetained::from_raw(NonNull::new(values)?) };
    let values = objects(values);
    (values.len() == names.len()).then(|| values.into_iter().map(Some).collect())
}

/// The elements in an attribute that holds a list of them.
fn elements(list: CFRetained<CFType>) -> Vec<CFRetained<CFType>> {
    let Ok(list) = list.downcast::<CFArray>() else {
        return Vec::new();
    };
    let mut items = objects(list);
    items.retain(|item| is_element(item));
    items
}

fn objects(array: CFRetained<CFArray>) -> Vec<CFRetained<CFType>> {
    // SAFETY: arrays from the accessibility API always hold Core Foundation objects.
    let array = unsafe { array.cast_unchecked::<CFType>() };
    array.to_vec()
}

fn is_element(value: &CFType) -> bool {
    // SAFETY: the function only returns a constant.
    CFGetTypeID(Some(value)) == unsafe { AXUIElementGetTypeID() }
}

fn string(value: CFRetained<CFType>) -> Option<String> {
    value.downcast_ref::<CFString>().map(ToString::to_string)
}

fn point(value: &CFType) -> Option<CGPoint> {
    let mut point = CGPoint::ZERO;
    // SAFETY: `AX_VALUE_POINT` means `out` is a `CGPoint`, which it is.
    unsafe { unwrap_value(value, AX_VALUE_POINT, (&raw mut point).cast()) }.then_some(point)
}

fn dimensions(value: &CFType) -> Option<CGSize> {
    let mut size = CGSize::ZERO;
    // SAFETY: `AX_VALUE_SIZE` means `out` is a `CGSize`, which it is.
    unsafe { unwrap_value(value, AX_VALUE_SIZE, (&raw mut size).cast()) }.then_some(size)
}

/// Copies the structure out of an `AXValue`. Returns false if it holds something else.
///
/// # Safety
///
/// `out` must point to the structure that `value_type` stands for.
unsafe fn unwrap_value(value: &CFType, value_type: u32, out: *mut c_void) -> bool {
    // SAFETY: the type is checked first, and the caller vouches for `out`.
    unsafe {
        CFGetTypeID(Some(value)) == AXValueGetTypeID()
            && AXValueGetValue(value, value_type, out) != 0
    }
}
