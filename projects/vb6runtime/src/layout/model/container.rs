//! Container node hierarchy: `LayoutContainer`, `LayoutLeaf`, `LayoutNode`.

#![allow(missing_docs)]

use std::fmt;

use super::style::LayoutStyle;
use super::types::{LayoutControlType, LayoutPosition, LayoutSize, NodeId};

/// Links a layout node to the VB6 procedure that handles its events.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventProcedure {
    /// The node ID of the control in the layout tree.
    pub node_id: NodeId,
    /// The VB6 control name (e.g. "cmdOK").
    pub control: String,
    /// The VB6 event name (e.g. "Click").
    pub event: String,
    /// The full procedure name (e.g. "cmdOK_Click").
    pub procedure: String,
}

// ===========================================================================
// Layout structs — one per leaf control type
// ===========================================================================

/// Layout data for a Label control.
#[derive(Debug, Clone, PartialEq)]
pub struct LabelLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    /// The caption text displayed by the label.
    pub caption: String,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub use_mnemonic: bool,
}

impl Default for LabelLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            caption: String::new(),
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            use_mnemonic: false,
        }
    }
}

/// Layout data for a TextBox control.
#[derive(Debug, Clone, PartialEq)]
pub struct TextBoxLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    /// The text content of the TextBox.
    pub value: String,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub is_default: bool,
    pub is_cancel: bool,
    pub locked: bool,
    pub max_length: i32,
    pub password_char: Option<char>,
    pub hide_selection: bool,
    pub scroll_bars: Option<String>,
}

impl Default for TextBoxLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            value: String::new(),
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            is_default: false,
            is_cancel: false,
            locked: false,
            max_length: 0,
            password_char: None,
            hide_selection: false,
            scroll_bars: None,
        }
    }
}

/// Layout data for a CommandButton control.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandButtonLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    /// The caption displayed on the button.
    pub caption: String,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub is_default: bool,
    pub is_cancel: bool,
}

impl Default for CommandButtonLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            caption: String::new(),
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            is_default: false,
            is_cancel: false,
        }
    }
}

/// Layout data for a CheckBox control.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckBoxLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    /// "True", "False", or "Grayed".
    pub checked: String,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub caption: Option<String>,
    /// "left" or "right" — whether the checkbox appears on the left or right.
    pub alignment: Option<String>,
    /// `Style = Graphical`: the checkbox draws a classic button face with its
    /// caption instead of a check square.
    pub graphical: bool,
    /// `Appearance = Flat`: the check square keeps its frame but VB6 drops
    /// the 3D bevels — a plain dark border carries the check.
    pub flat: bool,
    /// `RightToLeft`: the caption's reading order flips; the box stays left.
    pub right_to_left: bool,
}

impl Default for CheckBoxLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            checked: "False".to_string(),
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            caption: None,
            alignment: None,
            graphical: false,
            flat: false,
            right_to_left: false,
        }
    }
}

/// Layout data for an OptionButton (radio button) control.
#[derive(Debug, Clone, PartialEq)]
pub struct OptionButtonLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    /// "True" (selected) or "False" (not selected).
    pub selected: String,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub caption: Option<String>,
    /// "left" or "right".
    pub alignment: Option<String>,
}

impl Default for OptionButtonLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            selected: "False".to_string(),
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            caption: None,
            alignment: None,
        }
    }
}

/// Layout data for a ComboBox control.
#[derive(Debug, Clone, PartialEq)]
pub struct ComboBoxLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    /// The currently selected text.
    pub value: String,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub is_default: bool,
    pub is_cancel: bool,
    /// "dropdown", "dropdown-readonly", or "simple".
    pub style_name: Option<String>,
    pub items: Vec<String>,
}

impl Default for ComboBoxLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            value: String::new(),
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            is_default: false,
            is_cancel: false,
            style_name: None,
            items: vec![],
        }
    }
}

/// Layout data for a ListBox control.
#[derive(Debug, Clone, PartialEq)]
pub struct ListBoxLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    /// Selected item text (first selection).
    pub value: Option<String>,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub is_default: bool,
    pub is_cancel: bool,
    pub use_mnemonic: bool,
    /// "checkbox" for checkbox mode.
    pub listbox_style: Option<String>,
    pub items: Vec<String>,
}

impl Default for ListBoxLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            value: None,
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            is_default: false,
            is_cancel: false,
            use_mnemonic: false,
            listbox_style: None,
            items: vec![],
        }
    }
}

/// Layout data for ScrollBar controls (HScrollBar / VScrollBar).
#[derive(Debug, Clone, PartialEq)]
pub struct ScrollBarLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    /// The current scroll position.
    pub value: i32,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub is_default: bool,
    pub is_cancel: bool,
    pub min: i32,
    pub max: i32,
    pub step: i32,
}

impl Default for ScrollBarLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            value: 0,
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            is_default: false,
            is_cancel: false,
            min: 0,
            max: 100,
            step: 1,
        }
    }
}

/// Layout data for an Image control.
#[derive(Debug, Clone, PartialEq)]
pub struct ImageLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub is_default: bool,
    pub is_cancel: bool,
    /// Base64-encoded image data URL.
    pub src: Option<String>,
}

impl Default for ImageLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            is_default: false,
            is_cancel: false,
            src: None,
        }
    }
}

/// Layout data for a Line control.
#[derive(Debug, Clone, PartialEq)]
pub struct LineLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub is_default: bool,
    pub is_cancel: bool,
}

impl Default for LineLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            is_default: false,
            is_cancel: false,
        }
    }
}

/// Layout data for a Shape control.
#[derive(Debug, Clone, PartialEq)]
pub struct ShapeLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub is_default: bool,
    pub is_cancel: bool,
}

impl Default for ShapeLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            is_default: false,
            is_cancel: false,
        }
    }
}

/// Layout data for a Timer control (no visual output).
#[derive(Debug, Clone, PartialEq)]
pub struct TimerLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    /// The interval in milliseconds.
    pub interval: i32,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub is_default: bool,
    pub is_cancel: bool,
}

impl Default for TimerLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            interval: 0,
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            is_default: false,
            is_cancel: false,
        }
    }
}

/// Layout data for a Data control (no visual output).
#[derive(Debug, Clone, PartialEq)]
pub struct DataLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub is_default: bool,
    pub is_cancel: bool,
    pub connection: String,
}

impl Default for DataLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            is_default: false,
            is_cancel: false,
            connection: String::new(),
        }
    }
}

/// Layout data for a DriveListBox control.
#[derive(Debug, Clone, PartialEq)]
pub struct DriveListBoxLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub is_default: bool,
    pub is_cancel: bool,
}

impl Default for DriveListBoxLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            is_default: false,
            is_cancel: false,
        }
    }
}

/// Layout data for a DirListBox control.
#[derive(Debug, Clone, PartialEq)]
pub struct DirListBoxLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub is_default: bool,
    pub is_cancel: bool,
}

impl Default for DirListBoxLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            is_default: false,
            is_cancel: false,
        }
    }
}

/// Layout data for a FileListBox control.
#[derive(Debug, Clone, PartialEq)]
pub struct FileListBoxLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
    pub is_default: bool,
    pub is_cancel: bool,
}

impl Default for FileListBoxLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
            is_default: false,
            is_cancel: false,
        }
    }
}

/// Layout data for a Custom/OLE control.
#[derive(Debug, Clone, PartialEq)]
pub struct CustomLayout {
    pub name: String,
    pub index: i32,
    pub position: LayoutPosition,
    pub size: LayoutSize,
    pub style: LayoutStyle,
    pub visible: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub tabindex: Option<i32>,
}

impl Default for CustomLayout {
    fn default() -> Self {
        Self {
            name: String::new(),
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            visible: true,
            enabled: true,
            tooltip: None,
            tabindex: None,
        }
    }
}

// ===========================================================================
// LayoutLeaf enum
// ===========================================================================

/// A leaf control with no children (Label, Button, TextBox, etc.).
///
/// Each variant holds a typed layout struct with only the fields relevant
/// to that control type, providing compile-time safety over the previous
/// flat struct with 30+ optional fields.
#[derive(Debug, Clone, PartialEq)]
pub enum LayoutLeaf {
    Label(LabelLayout),
    TextBox(TextBoxLayout),
    CommandButton(CommandButtonLayout),
    CheckBox(CheckBoxLayout),
    OptionButton(OptionButtonLayout),
    ComboBox(ComboBoxLayout),
    ListBox(ListBoxLayout),
    HScrollBar(ScrollBarLayout),
    VScrollBar(ScrollBarLayout),
    Image(ImageLayout),
    Line(LineLayout),
    Shape(ShapeLayout),
    Timer(TimerLayout),
    Data(DataLayout),
    DriveListBox(DriveListBoxLayout),
    DirListBox(DirListBoxLayout),
    FileListBox(FileListBoxLayout),
    Custom(CustomLayout),
}

impl LayoutLeaf {
    /// Returns the node ID for this leaf.
    #[must_use]
    pub fn node_id(&self) -> NodeId {
        match self {
            Self::Label(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::Label,
                index: l.index,
            },
            Self::TextBox(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::TextBox,
                index: l.index,
            },
            Self::CommandButton(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::CommandButton,
                index: l.index,
            },
            Self::CheckBox(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::CheckBox,
                index: l.index,
            },
            Self::OptionButton(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::OptionButton,
                index: l.index,
            },
            Self::ComboBox(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::ComboBox,
                index: l.index,
            },
            Self::ListBox(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::ListBox,
                index: l.index,
            },
            Self::HScrollBar(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::HScrollBar,
                index: l.index,
            },
            Self::VScrollBar(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::VScrollBar,
                index: l.index,
            },
            Self::Image(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::Image,
                index: l.index,
            },
            Self::Line(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::Line,
                index: l.index,
            },
            Self::Shape(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::Shape,
                index: l.index,
            },
            Self::Timer(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::Timer,
                index: l.index,
            },
            Self::Data(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::Data,
                index: l.index,
            },
            Self::DriveListBox(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::DriveListBox,
                index: l.index,
            },
            Self::DirListBox(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::DirListBox,
                index: l.index,
            },
            Self::FileListBox(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::FileListBox,
                index: l.index,
            },
            Self::Custom(l) => NodeId {
                name: l.name.clone(),
                kind: LayoutControlType::Custom,
                index: l.index,
            },
        }
    }

    /// Returns the display value for this leaf (text, caption, checked state, etc.).
    pub fn value(&self) -> Option<String> {
        match self {
            Self::Label(l) => Some(l.caption.clone()),
            Self::TextBox(l) => Some(l.value.clone()),
            Self::CommandButton(l) => Some(l.caption.clone()),
            Self::CheckBox(l) => Some(l.checked.clone()),
            Self::OptionButton(l) => Some(l.selected.clone()),
            Self::ComboBox(l) => Some(l.value.clone()),
            Self::ListBox(l) => l.value.clone(),
            Self::HScrollBar(l) | Self::VScrollBar(l) => Some(l.value.to_string()),
            Self::Image(_) => None,
            Self::Line(_) => None,
            Self::Shape(_) => None,
            Self::Timer(l) => Some(l.interval.to_string()),
            Self::Data(l) => Some(l.connection.clone()),
            Self::DriveListBox(_) | Self::DirListBox(_) | Self::FileListBox(_) => {
                Some(String::new())
            }
            Self::Custom(_) => None,
        }
    }

    /// Returns whether this leaf is visible.
    #[must_use]
    pub fn visible(&self) -> bool {
        match self {
            Self::Label(l) => l.visible,
            Self::TextBox(l) => l.visible,
            Self::CommandButton(l) => l.visible,
            Self::CheckBox(l) => l.visible,
            Self::OptionButton(l) => l.visible,
            Self::ComboBox(l) => l.visible,
            Self::ListBox(l) => l.visible,
            Self::HScrollBar(l) | Self::VScrollBar(l) => l.visible,
            Self::Image(l) => l.visible,
            Self::Line(l) => l.visible,
            Self::Shape(l) => l.visible,
            Self::Timer(l) => l.visible,
            Self::Data(l) => l.visible,
            Self::DriveListBox(l) => l.visible,
            Self::DirListBox(l) => l.visible,
            Self::FileListBox(l) => l.visible,
            Self::Custom(l) => l.visible,
        }
    }

    /// The enabled flag fed to the generic `opacity: 0.5` style override.
    ///
    /// Labels and checkboxes express their disabled state as a gray-text
    /// caption instead, matching VB6, so they keep full opacity.
    #[must_use]
    pub fn style_enabled(&self) -> bool {
        self.enabled() || matches!(self, Self::Label(_) | Self::CheckBox(_))
    }

    /// Returns whether this leaf is enabled.
    #[must_use]
    pub fn enabled(&self) -> bool {
        match self {
            Self::Label(l) => l.enabled,
            Self::TextBox(l) => l.enabled,
            Self::CommandButton(l) => l.enabled,
            Self::CheckBox(l) => l.enabled,
            Self::OptionButton(l) => l.enabled,
            Self::ComboBox(l) => l.enabled,
            Self::ListBox(l) => l.enabled,
            Self::HScrollBar(l) | Self::VScrollBar(l) => l.enabled,
            Self::Image(l) => l.enabled,
            Self::Line(l) => l.enabled,
            Self::Shape(l) => l.enabled,
            Self::Timer(l) => l.enabled,
            Self::Data(l) => l.enabled,
            Self::DriveListBox(l) => l.enabled,
            Self::DirListBox(l) => l.enabled,
            Self::FileListBox(l) => l.enabled,
            Self::Custom(l) => l.enabled,
        }
    }

    /// Returns the layout style for this leaf.
    #[must_use]
    pub fn style(&self) -> &LayoutStyle {
        match self {
            Self::Label(l) => &l.style,
            Self::TextBox(l) => &l.style,
            Self::CommandButton(l) => &l.style,
            Self::CheckBox(l) => &l.style,
            Self::OptionButton(l) => &l.style,
            Self::ComboBox(l) => &l.style,
            Self::ListBox(l) => &l.style,
            Self::HScrollBar(l) | Self::VScrollBar(l) => &l.style,
            Self::Image(l) => &l.style,
            Self::Line(l) => &l.style,
            Self::Shape(l) => &l.style,
            Self::Timer(l) => &l.style,
            Self::Data(l) => &l.style,
            Self::DriveListBox(l) => &l.style,
            Self::DirListBox(l) => &l.style,
            Self::FileListBox(l) => &l.style,
            Self::Custom(l) => &l.style,
        }
    }

    /// Returns the tooltip for this leaf, if any.
    #[must_use]
    pub fn tooltip(&self) -> &Option<String> {
        match self {
            Self::Label(l) => &l.tooltip,
            Self::TextBox(l) => &l.tooltip,
            Self::CommandButton(l) => &l.tooltip,
            Self::CheckBox(l) => &l.tooltip,
            Self::OptionButton(l) => &l.tooltip,
            Self::ComboBox(l) => &l.tooltip,
            Self::ListBox(l) => &l.tooltip,
            Self::HScrollBar(l) | Self::VScrollBar(l) => &l.tooltip,
            Self::Image(l) => &l.tooltip,
            Self::Line(l) => &l.tooltip,
            Self::Shape(l) => &l.tooltip,
            Self::Timer(l) => &l.tooltip,
            Self::Data(l) => &l.tooltip,
            Self::DriveListBox(l) => &l.tooltip,
            Self::DirListBox(l) => &l.tooltip,
            Self::FileListBox(l) => &l.tooltip,
            Self::Custom(l) => &l.tooltip,
        }
    }

    /// Returns the tabindex for this leaf, if any.
    #[must_use]
    pub fn tabindex(&self) -> Option<i32> {
        match self {
            Self::Label(l) => l.tabindex,
            Self::TextBox(l) => l.tabindex,
            Self::CommandButton(l) => l.tabindex,
            Self::CheckBox(l) => l.tabindex,
            Self::OptionButton(l) => l.tabindex,
            Self::ComboBox(l) => l.tabindex,
            Self::ListBox(l) => l.tabindex,
            Self::HScrollBar(l) | Self::VScrollBar(l) => l.tabindex,
            Self::Image(l) => l.tabindex,
            Self::Line(l) => l.tabindex,
            Self::Shape(l) => l.tabindex,
            Self::Timer(l) => l.tabindex,
            Self::Data(l) => l.tabindex,
            Self::DriveListBox(l) => l.tabindex,
            Self::DirListBox(l) => l.tabindex,
            Self::FileListBox(l) => l.tabindex,
            Self::Custom(l) => l.tabindex,
        }
    }

    /// Returns the display name for this leaf.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::Label(l) => &l.name,
            Self::TextBox(l) => &l.name,
            Self::CommandButton(l) => &l.name,
            Self::CheckBox(l) => &l.name,
            Self::OptionButton(l) => &l.name,
            Self::ComboBox(l) => &l.name,
            Self::ListBox(l) => &l.name,
            Self::HScrollBar(l) => &l.name,
            Self::VScrollBar(l) => &l.name,
            Self::Image(l) => &l.name,
            Self::Line(l) => &l.name,
            Self::Shape(l) => &l.name,
            Self::Timer(l) => &l.name,
            Self::Data(l) => &l.name,
            Self::DriveListBox(l) => &l.name,
            Self::DirListBox(l) => &l.name,
            Self::FileListBox(l) => &l.name,
            Self::Custom(l) => &l.name,
        }
    }

    /// Sets the visibility flag of the leaf, whatever its kind.
    pub fn set_visible(&mut self, visible: bool) {
        match self {
            Self::Label(l) => l.visible = visible,
            Self::TextBox(l) => l.visible = visible,
            Self::CommandButton(l) => l.visible = visible,
            Self::CheckBox(l) => l.visible = visible,
            Self::OptionButton(l) => l.visible = visible,
            Self::ComboBox(l) => l.visible = visible,
            Self::ListBox(l) => l.visible = visible,
            Self::HScrollBar(l) => l.visible = visible,
            Self::VScrollBar(l) => l.visible = visible,
            Self::Image(l) => l.visible = visible,
            Self::Line(l) => l.visible = visible,
            Self::Shape(l) => l.visible = visible,
            Self::Timer(l) => l.visible = visible,
            Self::Data(l) => l.visible = visible,
            Self::DriveListBox(l) => l.visible = visible,
            Self::DirListBox(l) => l.visible = visible,
            Self::FileListBox(l) => l.visible = visible,
            Self::Custom(l) => l.visible = visible,
        }
    }

    /// Sets the enabled flag of the leaf, whatever its kind.
    pub fn set_enabled(&mut self, enabled: bool) {
        match self {
            Self::Label(l) => l.enabled = enabled,
            Self::TextBox(l) => l.enabled = enabled,
            Self::CommandButton(l) => l.enabled = enabled,
            Self::CheckBox(l) => l.enabled = enabled,
            Self::OptionButton(l) => l.enabled = enabled,
            Self::ComboBox(l) => l.enabled = enabled,
            Self::ListBox(l) => l.enabled = enabled,
            Self::HScrollBar(l) => l.enabled = enabled,
            Self::VScrollBar(l) => l.enabled = enabled,
            Self::Image(l) => l.enabled = enabled,
            Self::Line(l) => l.enabled = enabled,
            Self::Shape(l) => l.enabled = enabled,
            Self::Timer(l) => l.enabled = enabled,
            Self::Data(l) => l.enabled = enabled,
            Self::DriveListBox(l) => l.enabled = enabled,
            Self::DirListBox(l) => l.enabled = enabled,
            Self::FileListBox(l) => l.enabled = enabled,
            Self::Custom(l) => l.enabled = enabled,
        }
    }

    /// Returns the position of this leaf.
    #[must_use]
    pub fn position(&self) -> LayoutPosition {
        match self {
            Self::Label(l) => l.position,
            Self::TextBox(l) => l.position,
            Self::CommandButton(l) => l.position,
            Self::CheckBox(l) => l.position,
            Self::OptionButton(l) => l.position,
            Self::ComboBox(l) => l.position,
            Self::ListBox(l) => l.position,
            Self::HScrollBar(l) => l.position,
            Self::VScrollBar(l) => l.position,
            Self::Image(l) => l.position,
            Self::Line(l) => l.position,
            Self::Shape(l) => l.position,
            Self::Timer(l) => l.position,
            Self::Data(l) => l.position,
            Self::DriveListBox(l) => l.position,
            Self::DirListBox(l) => l.position,
            Self::FileListBox(l) => l.position,
            Self::Custom(l) => l.position,
        }
    }

    /// Returns the size of this leaf.
    #[must_use]
    pub fn size(&self) -> LayoutSize {
        match self {
            Self::Label(l) => l.size,
            Self::TextBox(l) => l.size,
            Self::CommandButton(l) => l.size,
            Self::CheckBox(l) => l.size,
            Self::OptionButton(l) => l.size,
            Self::ComboBox(l) => l.size,
            Self::ListBox(l) => l.size,
            Self::HScrollBar(l) => l.size,
            Self::VScrollBar(l) => l.size,
            Self::Image(l) => l.size,
            Self::Line(l) => l.size,
            Self::Shape(l) => l.size,
            Self::Timer(l) => l.size,
            Self::Data(l) => l.size,
            Self::DriveListBox(l) => l.size,
            Self::DirListBox(l) => l.size,
            Self::FileListBox(l) => l.size,
            Self::Custom(l) => l.size,
        }
    }

    /// Returns the control type for this leaf.
    #[must_use]
    pub fn control_type(&self) -> LayoutControlType {
        match self {
            Self::Label(_) => LayoutControlType::Label,
            Self::TextBox(_) => LayoutControlType::TextBox,
            Self::CommandButton(_) => LayoutControlType::CommandButton,
            Self::CheckBox(_) => LayoutControlType::CheckBox,
            Self::OptionButton(_) => LayoutControlType::OptionButton,
            Self::ComboBox(_) => LayoutControlType::ComboBox,
            Self::ListBox(_) => LayoutControlType::ListBox,
            Self::HScrollBar(_) => LayoutControlType::HScrollBar,
            Self::VScrollBar(_) => LayoutControlType::VScrollBar,
            Self::Image(_) => LayoutControlType::Image,
            Self::Line(_) => LayoutControlType::Line,
            Self::Shape(_) => LayoutControlType::Shape,
            Self::Timer(_) => LayoutControlType::Timer,
            Self::Data(_) => LayoutControlType::Data,
            Self::DriveListBox(_) => LayoutControlType::DriveListBox,
            Self::DirListBox(_) => LayoutControlType::DirListBox,
            Self::FileListBox(_) => LayoutControlType::FileListBox,
            Self::Custom(_) => LayoutControlType::Custom,
        }
    }
}

impl fmt::Display for LayoutLeaf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}[{}] ({}x{} @ {}/{})",
            self.name(),
            match self {
                Self::Label(l) => l.index,
                Self::TextBox(l) => l.index,
                Self::CommandButton(l) => l.index,
                Self::CheckBox(l) => l.index,
                Self::OptionButton(l) => l.index,
                Self::ComboBox(l) => l.index,
                Self::ListBox(l) => l.index,
                Self::HScrollBar(l) => l.index,
                Self::VScrollBar(l) => l.index,
                Self::Image(l) => l.index,
                Self::Line(l) => l.index,
                Self::Shape(l) => l.index,
                Self::Timer(l) => l.index,
                Self::Data(l) => l.index,
                Self::DriveListBox(l) => l.index,
                Self::DirListBox(l) => l.index,
                Self::FileListBox(l) => l.index,
                Self::Custom(l) => l.index,
            },
            self.size().width,
            self.size().height,
            match self {
                Self::Label(l) => l.position.left,
                Self::TextBox(l) => l.position.left,
                Self::CommandButton(l) => l.position.left,
                Self::CheckBox(l) => l.position.left,
                Self::OptionButton(l) => l.position.left,
                Self::ComboBox(l) => l.position.left,
                Self::ListBox(l) => l.position.left,
                Self::HScrollBar(l) => l.position.left,
                Self::VScrollBar(l) => l.position.left,
                Self::Image(l) => l.position.left,
                Self::Line(l) => l.position.left,
                Self::Shape(l) => l.position.left,
                Self::Timer(l) => l.position.left,
                Self::Data(l) => l.position.left,
                Self::DriveListBox(l) => l.position.left,
                Self::DirListBox(l) => l.position.left,
                Self::FileListBox(l) => l.position.left,
                Self::Custom(l) => l.position.left,
            },
            match self {
                Self::Label(l) => l.position.top,
                Self::TextBox(l) => l.position.top,
                Self::CommandButton(l) => l.position.top,
                Self::CheckBox(l) => l.position.top,
                Self::OptionButton(l) => l.position.top,
                Self::ComboBox(l) => l.position.top,
                Self::ListBox(l) => l.position.top,
                Self::HScrollBar(l) => l.position.top,
                Self::VScrollBar(l) => l.position.top,
                Self::Image(l) => l.position.top,
                Self::Line(l) => l.position.top,
                Self::Shape(l) => l.position.top,
                Self::Timer(l) => l.position.top,
                Self::Data(l) => l.position.top,
                Self::DriveListBox(l) => l.position.top,
                Self::DirListBox(l) => l.position.top,
                Self::FileListBox(l) => l.position.top,
                Self::Custom(l) => l.position.top,
            }
        )
    }
}

// ===========================================================================
// LayoutContainer and LayoutNode (unchanged)
// ===========================================================================

impl Default for LayoutContainer {
    fn default() -> Self {
        Self {
            name: String::new(),
            control_type: LayoutControlType::Form,
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            children: vec![],
            caption: None,
            visible: true,
            enabled: true,
            current_value: None,
        }
    }
}

/// Top-level form container that wraps the root node of a VB6 form.
///
/// This struct holds form-level metadata (name, position, size, style) alongside
/// a `root_node` that contains all child controls. Runtime-writable state
/// (caption, visible, enabled, current_value) is stored here.
///
/// Diffing support: [`snapshot`] captures the form state after each render for
/// incremental diff-based updates; [`render_id`] increments on each render call.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutForm {
    /// The name of the form (e.g. "Form1").
    pub name: String,
    /// The type of control (always `Form` for this struct).
    pub control_type: LayoutControlType,
    /// The index in a control array (0 for non-indexed forms).
    pub index: i32,
    /// Position of the form, in pixels.
    pub position: LayoutPosition,
    /// Size of the form, in pixels.
    pub size: LayoutSize,
    /// Computed CSS-compatible style properties.
    pub style: LayoutStyle,
    /// The root node containing all child controls.
    pub root_node: LayoutNode,
    /// Form caption / title text.
    pub caption: String,
    /// Whether the form is visible.
    pub visible: bool,
    /// Whether the form is enabled.
    pub enabled: bool,
    /// Runtime-writable current value (e.g. form caption).
    pub current_value: Option<String>,
    /// Snapshot of the form state captured after the last render, used for
    /// incremental diff-based rendering. `None` before the first render.
    pub snapshot: Option<super::super::snapshot::SnapshotNode>,
    /// Monotonically increasing render counter. Increments on each call to
    /// [`capture_snapshot`][super::super::capture_snapshot].
    pub render_id: u64,
    /// Event procedures for controls on this form.
    pub event_procedures: Vec<EventProcedure>,
}

impl Default for LayoutForm {
    fn default() -> Self {
        Self {
            name: String::new(),
            control_type: LayoutControlType::Form,
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize::default(),
            style: LayoutStyle::default(),
            root_node: LayoutNode::Container(LayoutContainer::default()),
            caption: String::new(),
            visible: true,
            enabled: true,
            current_value: None,
            snapshot: None,
            render_id: 0,
            event_procedures: vec![],
        }
    }
}

impl LayoutForm {
    /// Returns the node ID for this form.
    #[must_use]
    pub fn node_id(&self) -> NodeId {
        NodeId {
            name: self.name.clone(),
            kind: self.control_type,
            index: self.index,
        }
    }

    /// Returns an iterator over the visible children of the root node.
    pub fn visible_children(&self) -> impl Iterator<Item = &LayoutNode> {
        self.root_node.visible_children()
    }
}

/// A node in the layout tree — either a container with children or a leaf control.
#[derive(Debug, Clone, PartialEq)]
pub enum LayoutNode {
    /// A container control that can have child controls.
    Container(LayoutContainer),
    /// A leaf control with no children.
    Leaf(LayoutLeaf),
}

impl LayoutNode {
    /// Returns the node ID for this node.
    #[must_use]
    pub fn node_id(&self) -> NodeId {
        match self {
            Self::Container(c) => c.node_id(),
            Self::Leaf(l) => l.node_id(),
        }
    }

    /// Returns the control type of this node.
    #[must_use]
    pub fn control_type(&self) -> LayoutControlType {
        match self {
            Self::Container(c) => c.control_type,
            Self::Leaf(l) => l.control_type(),
        }
    }

    /// Returns `true` if this node is visible.
    #[must_use]
    pub fn visible(&self) -> bool {
        match self {
            Self::Container(c) => c.visible,
            Self::Leaf(l) => l.visible(),
        }
    }

    /// Returns `true` if this node is enabled.
    #[must_use]
    pub fn enabled(&self) -> bool {
        match self {
            Self::Container(c) => c.enabled,
            Self::Leaf(l) => l.enabled(),
        }
    }

    /// Returns an iterator over the visible children of this node (if it is a container).
    pub fn visible_children(&self) -> Box<dyn Iterator<Item = &LayoutNode> + '_> {
        match self {
            Self::Container(c) => Box::new(c.children.iter().filter(|child| child.visible())),
            Self::Leaf(_) => Box::new(std::iter::empty()),
        }
    }

    /// Returns a reference to the visible children of this node (if it is a container).
    #[must_use]
    pub fn children(&self) -> &[LayoutNode] {
        match self {
            Self::Container(c) => &c.children,
            Self::Leaf(_) => &[],
        }
    }
}

/// A container control that can have child controls (Form, Frame, PictureBox).
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutContainer {
    /// The name of the control.
    pub name: String,
    /// The type of control.
    pub control_type: LayoutControlType,
    /// The index in a control array (0 for non-indexed controls).
    pub index: i32,
    /// Position within the parent container, in pixels.
    pub position: LayoutPosition,
    /// Size of the control, in pixels.
    pub size: LayoutSize,
    /// Computed CSS-compatible style properties.
    pub style: LayoutStyle,
    /// Child controls.
    pub children: Vec<LayoutNode>,
    /// Caption / title text (may be None for controls without captions).
    pub caption: Option<String>,
    /// Whether the control is visible.
    pub visible: bool,
    /// Whether the control is enabled.
    pub enabled: bool,
    /// Runtime-writable current value (e.g. form caption).
    pub current_value: Option<String>,
}

impl LayoutContainer {
    /// Returns the node ID for this container.
    #[must_use]
    pub fn node_id(&self) -> NodeId {
        NodeId {
            name: self.name.clone(),
            kind: self.control_type,
            index: self.index,
        }
    }

    /// Returns an iterator over the visible children.
    pub fn visible_children(&self) -> impl Iterator<Item = &LayoutNode> {
        self.children.iter().filter(|child| child.visible())
    }
}

impl fmt::Display for LayoutContainer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}[{}] ({}x{} @ {}/{} {} children)",
            self.name,
            self.index,
            self.size.width,
            self.size.height,
            self.position.left,
            self.position.top,
            self.children.len()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_label_leaf(name: &str, caption: &str) -> LayoutLeaf {
        LayoutLeaf::Label(LabelLayout {
            name: name.to_string(),
            caption: caption.to_string(),
            ..Default::default()
        })
    }

    fn make_textbox_leaf(name: &str, value: &str) -> LayoutLeaf {
        LayoutLeaf::TextBox(TextBoxLayout {
            name: name.to_string(),
            value: value.to_string(),
            ..Default::default()
        })
    }

    #[test]
    fn leaf_node_id() {
        let leaf = LayoutLeaf::Label(LabelLayout {
            name: "Label1".into(),
            index: 2,
            ..Default::default()
        });
        let id = leaf.node_id();
        assert_eq!(id.name, "Label1");
        assert_eq!(id.kind, LayoutControlType::Label);
        assert_eq!(id.index, 2);
    }

    #[test]
    fn leaf_value() {
        let label = make_label_leaf("lbl1", "Hello");
        assert_eq!(label.value(), Some("Hello".to_string()));

        let textbox = make_textbox_leaf("txt1", "World");
        assert_eq!(textbox.value(), Some("World".to_string()));

        let button = LayoutLeaf::CommandButton(CommandButtonLayout {
            name: "cmd1".into(),
            caption: "OK".into(),
            ..Default::default()
        });
        assert_eq!(button.value(), Some("OK".to_string()));
    }

    #[test]
    fn leaf_visible_enabled() {
        let leaf = LayoutLeaf::Label(LabelLayout {
            name: "lbl1".into(),
            visible: false,
            enabled: false,
            ..Default::default()
        });
        assert!(!leaf.visible());
        assert!(!leaf.enabled());
    }

    #[test]
    fn container_with_children() {
        let container = LayoutContainer {
            name: "Form1".into(),
            control_type: LayoutControlType::Form,
            index: 0,
            position: LayoutPosition::default(),
            size: LayoutSize {
                width: 400.0,
                height: 300.0,
            },
            style: LayoutStyle::default(),
            children: vec![],
            caption: Some("My Form".into()),
            visible: true,
            enabled: true,
            current_value: None,
        };
        assert_eq!(container.children.len(), 0);
    }

    #[test]
    fn visible_children_filters_invisible() {
        let child = LayoutNode::Leaf(LayoutLeaf::Label(LabelLayout {
            name: "lblHidden".into(),
            visible: false,
            ..Default::default()
        }));
        let container = LayoutContainer {
            children: vec![
                LayoutNode::Leaf(make_label_leaf("lblVisible", "Hello")),
                child,
            ],
            ..Default::default()
        };
        let visible: Vec<_> = container.visible_children().collect();
        assert_eq!(visible.len(), 1);
    }

    #[test]
    fn leaf_visible_children_empty() {
        let leaf = LayoutNode::Leaf(make_label_leaf("lblOnly", "Hello"));
        let visible: Vec<_> = leaf.visible_children().collect();
        assert!(visible.is_empty());
    }

    #[test]
    fn node_id_from_leaf() {
        let leaf = LayoutNode::Leaf(LayoutLeaf::CommandButton(CommandButtonLayout {
            name: "cmdOK".into(),
            index: 1,
            ..Default::default()
        }));
        let id = leaf.node_id();
        assert_eq!(id.name, "cmdOK");
        assert_eq!(id.kind, LayoutControlType::CommandButton);
        assert_eq!(id.index, 1);
    }

    #[test]
    fn node_id_from_container() {
        let container = LayoutNode::Container(LayoutContainer {
            name: "Frame1".into(),
            control_type: LayoutControlType::Frame,
            index: 0,
            ..LayoutContainer::default()
        });
        let id = container.node_id();
        assert_eq!(id.name, "Frame1");
        assert_eq!(id.kind, LayoutControlType::Frame);
    }

    #[test]
    fn layout_form_default() {
        let form = LayoutForm::default();
        assert_eq!(form.name, "");
        assert_eq!(form.control_type, LayoutControlType::Form);
        assert_eq!(form.index, 0);
        assert!(form.visible);
        assert!(form.enabled);
        assert!(form.root_node.visible());
    }

    #[test]
    fn layout_form_node_id() {
        let form = LayoutForm {
            name: "Form1".into(),
            index: 2,
            ..LayoutForm::default()
        };
        let id = form.node_id();
        assert_eq!(id.name, "Form1");
        assert_eq!(id.kind, LayoutControlType::Form);
        assert_eq!(id.index, 2);
    }

    #[test]
    fn layout_form_visible_children() {
        let child = LayoutNode::Leaf(LayoutLeaf::CommandButton(CommandButtonLayout {
            name: "cmdOK".into(),
            ..Default::default()
        }));
        let hidden = LayoutNode::Leaf(LayoutLeaf::Label(LabelLayout {
            name: "lblHidden".into(),
            visible: false,
            ..Default::default()
        }));
        let form = LayoutForm {
            name: "Form1".into(),
            root_node: LayoutNode::Container(LayoutContainer {
                children: vec![child, hidden],
                ..LayoutContainer::default()
            }),
            ..LayoutForm::default()
        };
        let visible: Vec<_> = form.visible_children().collect();
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].node_id().name, "cmdOK");
    }

    #[test]
    fn layout_form_has_root_container() {
        let form = LayoutForm::default();
        match &form.root_node {
            LayoutNode::Container(c) => {
                assert_eq!(c.children.len(), 0);
                assert!(c.visible);
            }
            LayoutNode::Leaf(_) => panic!("root_node should be a Container"),
        }
    }

    #[test]
    fn layout_form_snapshot_default_none() {
        let form = LayoutForm::default();
        assert!(form.snapshot.is_none());
    }

    #[test]
    fn layout_form_render_id_default_zero() {
        let form = LayoutForm::default();
        assert_eq!(form.render_id, 0);
    }

    #[test]
    fn layout_form_snapshot_set_and_clone() {
        let mut form = LayoutForm {
            name: "Form1".into(),
            caption: "Form1".into(),
            ..LayoutForm::default()
        };
        if let LayoutNode::Container(ref mut rc) = form.root_node {
            rc.name = "Form1".into();
        }
        let snap = form.root_node.to_snapshot();
        form.snapshot = Some(snap);
        assert!(form.snapshot.is_some());
        assert_eq!(form.snapshot.as_ref().unwrap().id.name, "Form1");

        let cloned = form.clone();
        assert!(cloned.snapshot.is_some());
        assert_eq!(cloned.snapshot.unwrap().id.name, "Form1");
    }

    #[test]
    fn layout_form_default_has_empty_event_procedures() {
        let form = LayoutForm::default();
        assert!(form.event_procedures.is_empty());
    }

    #[test]
    fn layout_form_clone_preserves_empty_event_procedures() {
        let form = LayoutForm {
            name: "Form1".into(),
            event_procedures: vec![EventProcedure {
                node_id: NodeId {
                    name: String::new(),
                    kind: LayoutControlType::Form,
                    index: 0,
                },
                control: "cmdOK".into(),
                event: "Click".into(),
                procedure: "cmdOK_Click".into(),
            }],
            ..LayoutForm::default()
        };
        let cloned = form.clone();
        assert_eq!(cloned.event_procedures.len(), 1);
        assert_eq!(cloned.event_procedures[0].control, "cmdOK");
    }
}
