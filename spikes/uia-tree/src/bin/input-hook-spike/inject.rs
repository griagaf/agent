use std::{io, mem::size_of, time::Instant};

use windows::Win32::{
    Foundation::{HWND, POINT},
    UI::{
        Input::KeyboardAndMouse::{
            INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT,
            KEYEVENTF_KEYUP, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEINPUT, SendInput,
            VK_F24,
        },
        WindowsAndMessaging::{GetCursorPos, GetForegroundWindow, SetCursorPos, WindowFromPoint},
    },
};

use super::{ProbeResult, events::MARKER};

pub(super) struct Cursor(POINT);

impl Cursor {
    pub(super) fn remember() -> ProbeResult<Self> {
        let mut point = POINT::default();
        // SAFETY: point — выходной буфер позиции курсора.
        unsafe { GetCursorPos(&mut point)? };
        Ok(Self(point))
    }
}

impl Drop for Cursor {
    fn drop(&mut self) {
        // SAFETY: позиция получена из текущего виртуального рабочего стола.
        let _ = unsafe { SetCursorPos(self.0.x, self.0.y) };
    }
}

pub(super) fn check_keyboard(window: HWND) -> ProbeResult {
    ensure_foreground(window)?;
    let inputs = [KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP].map(|flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VK_F24,
                dwFlags: flags,
                dwExtraInfo: MARKER,
                ..Default::default()
            },
        },
    });
    send(&inputs)
}

pub(super) fn click(window: HWND, button: HWND, point: POINT) -> ProbeResult<Instant> {
    ensure_foreground(window)?;
    // SAFETY: координаты получены из окна пробы. Перед вводом проверяется окно под мышью.
    unsafe {
        SetCursorPos(point.x, point.y)?;
        if WindowFromPoint(point) != button {
            return Err(io::Error::other("тестовая кнопка перекрыта").into());
        }
    }
    ensure_foreground(window)?;
    let inputs = [MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP].map(|flags| INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dwFlags: flags,
                dwExtraInfo: MARKER,
                ..Default::default()
            },
        },
    });
    let start = Instant::now();
    send(&inputs)?;
    Ok(start)
}

fn ensure_foreground(window: HWND) -> ProbeResult {
    // SAFETY: вызов только читает HWND активного окна.
    if unsafe { GetForegroundWindow() } != window {
        return Err(io::Error::other("окно пробы потеряло фокус").into());
    }
    Ok(())
}

fn send(inputs: &[INPUT; 2]) -> ProbeResult {
    // SAFETY: буфер INPUT валиден, каждый элемент инициализирует поле своего типа.
    if unsafe { SendInput(inputs, size_of::<INPUT>() as i32) } != 2 {
        return Err(io::Error::other("Win32 не доставила обе части тестового ввода").into());
    }
    Ok(())
}
