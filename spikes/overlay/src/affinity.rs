use std::{error::Error, io, thread};

use tauri::{App, WebviewWindow};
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

pub(super) fn verify(app: &App, windows: Vec<WebviewWindow>) -> io::Result<()> {
    let handle = app.handle().clone();
    thread::Builder::new().spawn(move || {
        let mut command = String::new();
        if io::stdin().read_line(&mut command).is_err()
            || command.trim_start_matches('\u{feff}').trim_end() != "exclude"
        {
            eprintln!("Не получена команда exclude для контрольного снимка");
            handle.exit(1);
            return;
        }
        let exit = handle.clone();
        if let Err(error) =
            handle.run_on_main_thread(move || match windows.iter().try_for_each(exclude) {
                Ok(()) => println!("excluded"),
                Err(error) => {
                    eprintln!("Не удалось исключить окна пробы: {error}");
                    exit.exit(1);
                }
            })
        {
            eprintln!("Не удалось передать запрос на UI-поток: {error}");
            handle.exit(1);
        }
    })?;
    println!("ready");
    Ok(())
}
