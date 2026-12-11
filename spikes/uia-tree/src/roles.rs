use mentor_core::observation::{Element, Role, TreeQuality};
use windows::Win32::UI::Accessibility::*;

pub(super) fn quality(elements: &[Element]) -> TreeQuality {
    if elements.is_empty() {
        return TreeQuality::Empty;
    }
    let identified = elements
        .iter()
        .filter(|element| !element.name.trim().is_empty() && element.role != Role::Other)
        .count();
    if identified >= elements.len().div_ceil(2) {
        TreeQuality::Good
    } else {
        TreeQuality::Sparse
    }
}

pub(super) fn actionable(role: Role) -> bool {
    matches!(
        role,
        Role::Button
            | Role::Link
            | Role::Edit
            | Role::CheckBox
            | Role::RadioButton
            | Role::ComboBox
            | Role::ListItem
            | Role::TreeItem
            | Role::MenuItem
            | Role::Tab
    )
}

#[allow(non_upper_case_globals)]
pub(super) fn role(control: UIA_CONTROLTYPE_ID) -> Role {
    match control {
        UIA_ButtonControlTypeId | UIA_SplitButtonControlTypeId => Role::Button,
        UIA_HyperlinkControlTypeId => Role::Link,
        UIA_EditControlTypeId => Role::Edit,
        UIA_CheckBoxControlTypeId => Role::CheckBox,
        UIA_RadioButtonControlTypeId => Role::RadioButton,
        UIA_ComboBoxControlTypeId => Role::ComboBox,
        UIA_ListItemControlTypeId | UIA_DataItemControlTypeId => Role::ListItem,
        UIA_TreeItemControlTypeId => Role::TreeItem,
        UIA_MenuItemControlTypeId => Role::MenuItem,
        UIA_TabItemControlTypeId => Role::Tab,
        UIA_TextControlTypeId => Role::Text,
        UIA_ImageControlTypeId => Role::Image,
        UIA_DocumentControlTypeId => Role::Document,
        UIA_WindowControlTypeId => Role::Window,
        _ => Role::Other,
    }
}
