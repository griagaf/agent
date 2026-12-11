use windows::{
    Win32::{
        Foundation::{LPARAM, WPARAM},
        UI::WindowsAndMessaging::{
            DispatchMessageW, GetMessageW, MSG, PostThreadMessageW, TranslateMessage, WM_QUIT,
        },
    },
    core::{Error, Result},
};

pub(super) fn run() -> Result<()> {
    let mut message = MSG::default();
    loop {
        // SAFETY: буфер принадлежит потоку, фильтры включают всю его очередь.
        match unsafe { GetMessageW(&mut message, None, 0, 0) }.0 {
            -1 => return Err(Error::from_thread()),
            0 => return Ok(()),
            _ => {}
        }
        // SAFETY: сообщение успешно извлечено из очереди этого потока.
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

pub(super) fn quit(thread_id: u32) -> Result<()> {
    // SAFETY: получатель создал очередь до выдачи идентификатора.
    unsafe { PostThreadMessageW(thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) }
}
