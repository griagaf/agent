use windows::{
    Win32::{
        Foundation::HINSTANCE,
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{
            HHOOK, HOOKPROC, SetWindowsHookExW, UnhookWindowsHookEx, WINDOWS_HOOK_ID,
        },
    },
    core::{PCWSTR, Result},
};

pub(super) struct Hook(HHOOK);

impl Hook {
    pub(super) fn install(kind: WINDOWS_HOOK_ID, callback: HOOKPROC) -> Result<Self> {
        // SAFETY: указатель callback принадлежит текущему модулю и живёт до снятия хука.
        unsafe {
            let module = GetModuleHandleW(PCWSTR::null())?;
            SetWindowsHookExW(kind, callback, Some(HINSTANCE(module.0)), 0).map(Self)
        }
    }
}

impl Drop for Hook {
    fn drop(&mut self) {
        // SAFETY: дескриптор принадлежит этому guard.
        let _ = unsafe { UnhookWindowsHookEx(self.0) };
    }
}
