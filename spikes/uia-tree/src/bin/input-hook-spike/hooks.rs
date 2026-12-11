mod native;

use std::{
    io,
    sync::mpsc::{self, SyncSender},
    thread::{self, JoinHandle},
};

use windows::{
    Win32::{
        Foundation::HWND,
        System::Threading::GetCurrentThreadId,
        UI::WindowsAndMessaging::{MSG, PM_NOREMOVE, PeekMessageW, WH_KEYBOARD_LL, WH_MOUSE_LL},
    },
    core::Result,
};

use super::{
    ProbeResult,
    events::{self, Event},
    pump,
};

use native::Hook;

pub(super) struct HookThread {
    id: u32,
    worker: Option<JoinHandle<Result<()>>>,
}

impl HookThread {
    pub(super) fn start(
        window: usize,
        buttons: [usize; 2],
        sender: SyncSender<Event>,
    ) -> ProbeResult<Self> {
        let (ready, startup) = mpsc::sync_channel(1);
        let worker = thread::Builder::new()
            .name("input-hooks".into())
            .spawn(move || {
                let hooks = match prepare(window, buttons, sender) {
                    Ok(hooks) => hooks,
                    Err(error) => {
                        let _ = ready.send(Err(error));
                        return Ok(());
                    }
                };
                // SAFETY: идентификатор выдаётся после создания очереди этого потока.
                if ready.send(Ok(unsafe { GetCurrentThreadId() })).is_ok() {
                    pump::run()?;
                }
                drop(hooks);
                Ok(())
            })?;
        let id = startup.recv()??;
        Ok(Self {
            id,
            worker: Some(worker),
        })
    }

    pub(super) fn stop(mut self) -> ProbeResult {
        self.finish()
    }

    fn finish(&mut self) -> ProbeResult {
        let Some(worker) = self.worker.take() else {
            return Ok(());
        };
        pump::quit(self.id)?;
        worker
            .join()
            .map_err(|_| io::Error::other("поток хуков завершился с паникой"))??;
        Ok(())
    }
}

impl Drop for HookThread {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}

fn prepare(window: usize, buttons: [usize; 2], sender: SyncSender<Event>) -> Result<[Hook; 2]> {
    // SAFETY: PeekMessage создаёт очередь текущего потока до регистрации хуков.
    unsafe {
        let _ = PeekMessageW(&mut MSG::default(), None, 0, 0, PM_NOREMOVE);
    }
    events::configure(
        HWND(window as *mut _),
        buttons.map(|button| HWND(button as *mut _)),
        sender,
    );
    Ok([
        Hook::install(WH_MOUSE_LL, Some(events::mouse))?,
        Hook::install(WH_KEYBOARD_LL, Some(events::keyboard))?,
    ])
}
