use std::{error::Error, io};

use tauri::WebviewWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowDisplayAffinity, SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE,
};

pub(super) fn exclude(window: &WebviewWindow) -> Result<(), Box<dyn Error>> {
    let hwnd = window.hwnd()?.0;
    let mut affinity = 0;
    // SAFETY: HWND принадлежит живому окну текущего процесса, результат пишется в affinity.
    unsafe {
        if SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) == 0
            || GetWindowDisplayAffinity(hwnd, &mut affinity) == 0
        {
            return Err(io::Error::last_os_error().into());
        }
    }
    if affinity != WDA_EXCLUDEFROMCAPTURE {
        return Err(io::Error::other("Windows не применила WDA_EXCLUDEFROMCAPTURE").into());
    }
    Ok(())
}
