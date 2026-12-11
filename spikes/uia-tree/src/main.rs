//! Записывает наблюдение выбранного окна Windows.

#[cfg(windows)]
mod elements;
#[cfg(windows)]
mod roles;
#[cfg(windows)]
mod uia;
#[cfg(windows)]
mod window;

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Не удалось снять наблюдение: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(windows)]
fn run() -> Result<(), Box<dyn std::error::Error>> {
    use std::{fs::File, io, io::BufWriter, io::Write, time::Instant};
    use windows::Win32::UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
    };

    let mut args = std::env::args_os().skip(1);
    let (Some(handle), Some(output), None) = (args.next(), args.next(), args.next()) else {
        return Err(io::Error::other("Использование: uia-tree-spike HWND observation.json").into());
    };
    let handle = handle
        .to_str()
        .ok_or_else(|| io::Error::other("Некорректный HWND"))?;
    let handle = handle.parse::<usize>()?;
    if handle == 0 {
        return Err(io::Error::other("HWND должен быть ненулевым").into());
    }

    // SAFETY: настройка выполняется до создания клиента UI Automation.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) }
        .map_err(|error| io::Error::other(format!("настройка координат DPI: {error}")))?;
    let start = Instant::now();
    let observation = uia::observe(windows::Win32::Foundation::HWND(handle as *mut _))?;
    let elapsed = start.elapsed().as_micros();
    let mut file = BufWriter::new(File::create_new(output)?);
    serde_json::to_writer_pretty(&mut file, &observation)?;
    file.flush()?;
    println!("{elapsed}");
    Ok(())
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("Проба UI Automation поддерживается только на Windows");
    std::process::ExitCode::FAILURE
}
