use mentor_core::observation::{Element, ElementRef};
use windows::{Win32::UI::Accessibility::*, core::Result};

use crate::{roles, window};

pub(super) fn collect(root: IUIAutomationElement) -> Result<Vec<Element>> {
    let mut result = Vec::new();
    let mut pending = Vec::new();
    push_children(&mut pending, &root, None)?;
    while let Some((element, parent)) = pending.pop() {
        let id = ElementRef(result.len() as u32);
        let Some(node) = read(&element, id, parent)? else {
            push_children(&mut pending, &element, parent)?;
            continue;
        };
        result.push(node);
        push_children(&mut pending, &element, Some(id))?;
    }
    Ok(result)
}

fn push_children(
    pending: &mut Vec<(IUIAutomationElement, Option<ElementRef>)>,
    element: &IUIAutomationElement,
    parent: Option<ElementRef>,
) -> Result<()> {
    // SAFETY: узел и полученный кеш используются на потоке, где был создан запрос.
    unsafe {
        let children = match element.GetCachedChildren() {
            Ok(children) => children,
            // У листа UIA возвращает успешный HRESULT с пустым интерфейсом.
            Err(error) if error.code().is_ok() => return Ok(()),
            Err(error) => return Err(error),
        };
        for index in (0..children.Length()?).rev() {
            pending.push((children.GetElement(index)?, parent));
        }
        Ok(())
    }
}

fn read(
    element: &IUIAutomationElement,
    id: ElementRef,
    parent: Option<ElementRef>,
) -> Result<Option<Element>> {
    // SAFETY: все свойства ниже включены в запрос кеша.
    unsafe {
        let role = roles::role(element.CachedControlType()?);
        let name = element.CachedName()?.to_string();
        if name.trim().is_empty() && !roles::actionable(role) {
            return Ok(None);
        }
        Ok(Some(Element {
            id,
            window: 0,
            parent,
            role,
            name,
            stable_id: nonempty(element.CachedAutomationId()?.to_string()),
            native_kind: nonempty(element.CachedClassName()?.to_string()),
            value: None,
            rect: window::rect(element.CachedBoundingRectangle()?),
            enabled: element.CachedIsEnabled()?.as_bool(),
            offscreen: element.CachedIsOffscreen()?.as_bool(),
            focused: element.CachedHasKeyboardFocus()?.as_bool(),
            selected: false,
            password: element.CachedIsPassword()?.as_bool(),
            toggled: None,
        }))
    }
}

fn nonempty(value: String) -> Option<String> {
    (!value.is_empty()).then_some(value)
}
