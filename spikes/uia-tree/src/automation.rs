use std::{marker::PhantomData, rc::Rc};

use windows::{
    Win32::{
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
            CoUninitialize,
        },
        UI::{
            Accessibility::{CUIAutomation, IUIAutomation},
            HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext},
        },
    },
    core::Result,
};

/// Клиент UI Automation и владеющий им COM apartment на текущем потоке.
pub struct Automation {
    client: IUIAutomation,
    _apartment: Apartment,
}

impl Automation {
    /// Создаёт клиент на потоке без окон. Ссылки на COM-объекты должны жить
    /// только на этом потоке и освобождаться прежде клиента.
    pub fn new() -> Result<Self> {
        // SAFETY: результат проверяется. Успешная инициализация имеет парный Drop.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
        let apartment = Apartment(PhantomData);
        // SAFETY: COM инициализирован на этом потоке.
        let client = unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)? };
        Ok(Self {
            client,
            _apartment: apartment,
        })
    }

    /// Даёт доступ к интерфейсу в пределах времени жизни COM apartment.
    pub fn client(&self) -> &IUIAutomation {
        &self.client
    }
}

struct Apartment(PhantomData<Rc<()>>);

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: соответствует успешной инициализации COM на этом же потоке.
        unsafe { CoUninitialize() };
    }
}

/// Настраивает физические координаты до создания окон и объектов UI Automation.
pub fn use_physical_coordinates() -> Result<()> {
    // SAFETY: вызывается при запуске CLI, до использования оконных API.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) }
}
