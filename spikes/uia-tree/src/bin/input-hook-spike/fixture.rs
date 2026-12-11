use windows::{
    Win32::{
        Foundation::{HWND, POINT, RECT},
        UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, GetWindowRect, SW_SHOW, SetForegroundWindow,
            ShowWindow, WINDOW_EX_STYLE, WS_CHILD, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
        },
    },
    core::{PCWSTR, Result, w},
};

pub(super) struct Fixture {
    window: HWND,
    buttons: [HWND; 2],
}

impl Fixture {
    pub(super) fn open() -> Result<Self> {
        // SAFETY: STATIC и BUTTON зарегистрированы системой и не требуют нашего WndProc.
        unsafe {
            let window = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("Проба ввода UIA"),
                WS_OVERLAPPEDWINDOW,
                100,
                100,
                460,
                180,
                None,
                None,
                None,
                None,
            )?;
            let mut fixture = Self {
                window,
                buttons: [HWND::default(); 2],
            };
            fixture.buttons[0] = button(window, w!("Цель A"), 30)?;
            fixture.buttons[1] = button(window, w!("Цель B"), 240)?;
            let _ = ShowWindow(window, SW_SHOW);
            let _ = SetForegroundWindow(window);
            Ok(fixture)
        }
    }

    pub(super) fn handles(&self) -> (usize, [usize; 2]) {
        (
            self.window.0 as usize,
            self.buttons.map(|button| button.0 as usize),
        )
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        // SAFETY: главное окно и его дочерние кнопки принадлежат этому UI-потоку.
        let _ = unsafe { DestroyWindow(self.window) };
    }
}

fn button(window: HWND, label: PCWSTR, x: i32) -> Result<HWND> {
    // SAFETY: родитель — окно пробы, label указывает на статическую UTF-16 строку.
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("BUTTON"),
            label,
            WS_CHILD | WS_VISIBLE,
            x,
            35,
            155,
            65,
            Some(window),
            None,
            None,
            None,
        )
    }
}

pub(super) fn center(button: HWND) -> Result<POINT> {
    let mut rect = RECT::default();
    // SAFETY: выходной RECT валиден, HWND проверяет Win32.
    unsafe { GetWindowRect(button, &mut rect)? };
    Ok(POINT {
        x: i32::midpoint(rect.left, rect.right),
        y: i32::midpoint(rect.top, rect.bottom),
    })
}
