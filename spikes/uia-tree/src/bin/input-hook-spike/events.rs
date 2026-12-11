use std::{cell::RefCell, sync::mpsc::SyncSender, time::Instant};

use windows::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
    UI::WindowsAndMessaging::{
        CallNextHookEx, GetForegroundWindow, HC_ACTION, KBDLLHOOKSTRUCT, MSLLHOOKSTRUCT,
        WM_KEYDOWN, WM_LBUTTONDOWN, WindowFromPoint,
    },
};

pub(super) const MARKER: usize = 0x4D_45_4E_54;

pub(super) enum Event {
    Mouse {
        point: POINT,
        tick: u32,
        observed_at: Instant,
    },
    Keyboard,
}

struct Scope {
    window: HWND,
    buttons: [HWND; 2],
    sender: SyncSender<Event>,
}

thread_local! {
    static SCOPE: RefCell<Option<Scope>> = const { RefCell::new(None) };
}

pub(super) fn configure(window: HWND, buttons: [HWND; 2], sender: SyncSender<Event>) {
    SCOPE.replace(Some(Scope {
        window,
        buttons,
        sender,
    }));
}

fn scoped(event: impl FnOnce(&Scope) -> Option<Event>) {
    SCOPE.with_borrow(|scope| {
        if let Some(scope) = scope {
            // SAFETY: GetForegroundWindow не принимает указателей.
            if unsafe { GetForegroundWindow() } == scope.window
                && let Some(message) = event(scope)
            {
                let _ = scope.sender.try_send(message);
            }
        }
    });
}

pub(super) unsafe extern "system" fn mouse(code: i32, kind: WPARAM, data: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && kind.0 == WM_LBUTTONDOWN as usize {
        scoped(|scope| {
            // SAFETY: для HC_ACTION Win32 передаёт MSLLHOOKSTRUCT на время callback.
            let click = unsafe { &*(data.0 as *const MSLLHOOKSTRUCT) };
            // SAFETY: точка взята из события мыши и передаётся по значению.
            if click.dwExtraInfo == MARKER
                && scope
                    .buttons
                    .contains(&unsafe { WindowFromPoint(click.pt) })
            {
                return Some(Event::Mouse {
                    point: click.pt,
                    tick: click.time,
                    observed_at: Instant::now(),
                });
            }
            None
        });
    }
    // SAFETY: передаём следующему хуку исходные аргументы Win32.
    unsafe { CallNextHookEx(None, code, kind, data) }
}

pub(super) unsafe extern "system" fn keyboard(code: i32, kind: WPARAM, data: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && kind.0 == WM_KEYDOWN as usize {
        scoped(|_| {
            // SAFETY: для HC_ACTION Win32 передаёт KBDLLHOOKSTRUCT на время callback.
            let event = unsafe { &*(data.0 as *const KBDLLHOOKSTRUCT) };
            (event.dwExtraInfo == MARKER).then_some(Event::Keyboard)
        });
    }
    // SAFETY: передаём следующему хуку исходные аргументы Win32.
    unsafe { CallNextHookEx(None, code, kind, data) }
}
