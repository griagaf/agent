use std::{
    io,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use uia_tree_spike::Automation;
use windows::Win32::{
    Foundation::{HWND, POINT},
    System::SystemInformation::GetTickCount,
    UI::Accessibility::IUIAutomation,
};

use super::{
    ProbeResult,
    events::Event,
    fixture,
    hooks::HookThread,
    inject,
    metrics::{self, Sample},
};

const COUNT: usize = 100;
const WAIT: Duration = Duration::from_secs(3);

pub(super) fn run(window: usize, buttons: [usize; 2]) -> ProbeResult {
    let automation = Automation::new()?;
    let (sender, receiver) = mpsc::sync_channel(4);
    let hook = HookThread::start(window, buttons, sender)?;
    let window = HWND(window as *mut _);
    let buttons = buttons.map(|button| HWND(button as *mut _));
    let points = [fixture::center(buttons[0])?, fixture::center(buttons[1])?];
    let _cursor = inject::Cursor::remember()?;
    inject::check_keyboard(window)?;
    if !matches!(receiver.recv_timeout(WAIT)?, Event::Keyboard) {
        return Err(io::Error::other("клавиатурный хук не подтвердил пробный ввод").into());
    }

    let mut samples = Vec::with_capacity(COUNT);
    for index in 0..COUNT {
        let target = index % buttons.len();
        let requested_at = inject::click(window, buttons[target], points[target])?;
        let Event::Mouse {
            point,
            tick,
            observed_at,
        } = receiver.recv_timeout(WAIT)?
        else {
            return Err(io::Error::other("вместо щелчка получено другое событие").into());
        };
        let received_at = Instant::now();
        // SAFETY: таймер Win32 читается без указателей. Вычитание учитывает переполнение DWORD.
        let event_ms = unsafe { GetTickCount() }.wrapping_sub(tick);
        let start = Instant::now();
        let matched = find(automation.client(), point, buttons[target]);
        samples.push(Sample {
            matched,
            event_ms: u128::from(event_ms),
            dispatch_us: received_at.duration_since(observed_at).as_micros(),
            injection_us: received_at.duration_since(requested_at).as_micros(),
            resolve_us: start.elapsed().as_micros(),
        });
        thread::sleep(Duration::from_millis(20));
    }

    hook.stop()?;
    metrics::print(&samples);
    if samples.iter().all(|sample| sample.matched == Some(true)) {
        Ok(())
    } else {
        Err(io::Error::other("есть несовпадения с тестовыми кнопками").into())
    }
}

fn find(client: &IUIAutomation, point: POINT, expected: HWND) -> Option<bool> {
    // SAFETY: клиент COM создан на этом потоке. Сопоставляем HWND, не читаем имена элементов.
    unsafe {
        let element = client.ElementFromPoint(point).ok()?;
        Some(element.CurrentNativeWindowHandle().ok()? == expected)
    }
}
