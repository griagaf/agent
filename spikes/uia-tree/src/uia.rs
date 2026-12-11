use mentor_core::observation::{Epoch, Observation};
use uia_tree_spike::Automation;
use windows::{
    Win32::{Foundation::HWND, UI::Accessibility::*},
    core::Result,
};

use crate::{elements, roles, window};

pub(super) fn observe(hwnd: HWND) -> std::io::Result<Observation> {
    let automation = Automation::new().map_err(|error| failure("создание клиента UIA", error))?;
    let client = automation.client();
    // SAFETY: COM уже инициализирован. Объекты освобождаются до клиента.
    let (info, elements) = unsafe {
        let info = window::info(hwnd).map_err(|error| failure("метаданные окна", error))?;
        let cache = cache(client).map_err(|error| failure("запрос кеша", error))?;
        let root = client
            .ElementFromHandleBuildCache(hwnd, &cache)
            .map_err(|error| failure("снимок дерева UIA", error))?;
        (
            info,
            elements::collect(root).map_err(|error| failure("обход кеша UIA", error))?,
        )
    };
    Ok(Observation {
        epoch: Epoch(0),
        windows: vec![info],
        quality: roles::quality(&elements),
        elements,
    })
}

fn failure(stage: &str, error: windows::core::Error) -> std::io::Error {
    std::io::Error::other(format!("{stage}: {error}"))
}

fn cache(automation: &IUIAutomation) -> Result<IUIAutomationCacheRequest> {
    // SAFETY: объект Automation и запрос используются только в текущем COM apartment.
    unsafe {
        let request = automation.CreateCacheRequest()?;
        request.SetTreeScope(TreeScope_Subtree)?;
        request.SetTreeFilter(&automation.ControlViewCondition()?)?;
        request.SetAutomationElementMode(AutomationElementMode_None)?;
        for property in [
            UIA_NamePropertyId,
            UIA_ControlTypePropertyId,
            UIA_AutomationIdPropertyId,
            UIA_ClassNamePropertyId,
            UIA_BoundingRectanglePropertyId,
            UIA_IsEnabledPropertyId,
            UIA_IsOffscreenPropertyId,
            UIA_HasKeyboardFocusPropertyId,
            UIA_IsPasswordPropertyId,
        ] {
            request.AddProperty(property)?;
        }
        Ok(request)
    }
}
