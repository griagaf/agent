use std::{error::Error, io};

use tauri::{App, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows_sys::Win32::{
    Foundation::{GetLastError, SetLastError},
    UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetWindowLongPtrW, HWND_TOPMOST, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOSIZE, SWP_SHOWWINDOW, SetWindowLongPtrW, SetWindowPos, WS_EX_NOACTIVATE,
    },
};

pub(super) fn show(app: &App) -> Result<(), Box<dyn Error>> {
    show_without_activation(&build(app)?)
}

pub(super) fn build(app: &App) -> tauri::Result<WebviewWindow> {
    WebviewWindowBuilder::new(app, "card", WebviewUrl::App("card.html".into()))
        .title("Overlay Focus Card")
        .position(48.0, 100.0)
        .inner_size(300.0, 124.0)
        .decorations(false)
        .always_on_top(true)
        .resizable(false)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()
}

pub(super) fn show_without_activation(window: &WebviewWindow) -> Result<(), Box<dyn Error>> {
    let hwnd = window.hwnd()?.0;
    // SAFETY: HWND принадлежит живому окну Tauri, setup работает на потоке окна.
    unsafe {
        SetLastError(0);
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        if style == 0 && GetLastError() != 0 {
            return Err(io::Error::last_os_error().into());
        }

        SetLastError(0);
        let new_style = style as u32 | WS_EX_NOACTIVATE;
        let old_style = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_style as _);
        if old_style == 0 && GetLastError() != 0 {
            return Err(io::Error::last_os_error().into());
        }

        let flags = SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW;
        if SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, flags) == 0 {
            return Err(io::Error::last_os_error().into());
        }
    }
    Ok(())
}
