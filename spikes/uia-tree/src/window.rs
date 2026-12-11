use std::{mem::size_of, path::Path};

use mentor_core::observation::{AppId, PxRect, WindowInfo};
use windows::{
    Win32::{
        Foundation::{CloseHandle, HWND, RECT},
        Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFOEXW, MonitorFromWindow,
        },
        System::Threading::{
            OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
            QueryFullProcessImageNameW,
        },
        UI::WindowsAndMessaging::{
            GetForegroundWindow, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId,
        },
    },
    core::{Error, PWSTR, Result},
};

pub(super) fn info(hwnd: HWND) -> Result<WindowInfo> {
    let mut bounds = RECT::default();
    let mut title = [0; 1024];
    let mut pid = 0;
    // SAFETY: выходные буферы живут на протяжении вызовов. HWND проверяет Win32.
    let (length, foreground) = unsafe {
        GetWindowRect(hwnd, &mut bounds)?;
        if GetWindowThreadProcessId(hwnd, Some(&mut pid)) == 0 {
            return Err(Error::from_thread());
        }
        (
            GetWindowTextW(hwnd, &mut title),
            GetForegroundWindow() == hwnd,
        )
    };
    Ok(WindowInfo {
        title: String::from_utf16_lossy(&title[..length as usize]),
        app: AppId(process_name(pid)?),
        rect: rect(bounds),
        monitor: monitor_number(hwnd)?,
        foreground,
        unreadable: false,
    })
}

fn process_name(pid: u32) -> Result<String> {
    let mut buffer = vec![0; 32768];
    let mut length = buffer.len() as u32;
    // SAFETY: дескриптор процесса принадлежит этому вызову и закрывается после запроса.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)?;
        let result = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        );
        let closed = CloseHandle(process);
        result?;
        closed?;
    }
    let path = String::from_utf16_lossy(&buffer[..length as usize]);
    Ok(Path::new(&path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&path)
        .to_owned())
}

fn monitor_number(hwnd: HWND) -> Result<u32> {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    // SAFETY: GetMonitorInfoW принимает MONITORINFOEXW при указанном размере структуры.
    unsafe {
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        GetMonitorInfoW(monitor, &mut info.monitorInfo).ok()?;
    }
    let device = String::from_utf16_lossy(&info.szDevice);
    Ok(device
        .trim_end_matches('\0')
        .rsplit("DISPLAY")
        .next()
        .and_then(|number| number.parse().ok())
        .unwrap_or(0))
}

pub(super) fn rect(bounds: RECT) -> PxRect {
    PxRect {
        x: bounds.left,
        y: bounds.top,
        w: u32::try_from(i64::from(bounds.right) - i64::from(bounds.left)).unwrap_or(0),
        h: u32::try_from(i64::from(bounds.bottom) - i64::from(bounds.top)).unwrap_or(0),
    }
}
