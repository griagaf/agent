//! Проба прозрачного окна поверх рабочего стола.

use std::{env, error::Error, io, process::ExitCode, thread, time::Duration};
use tauri::{App, WebviewUrl, WebviewWindowBuilder};

const DISPLAY_TIME: Duration = Duration::from_secs(120);

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let ignore_cursor = match args.next() {
        None => true,
        Some(flag) if flag == "--block" && args.next().is_none() => false,
        _ => {
            eprintln!("Использование: overlay-spike [--block]");
            return ExitCode::FAILURE;
        }
    };

    match tauri::Builder::default()
        .setup(move |app| {
            start_exit_timer(app)?;
            show_overlay(app, ignore_cursor)
        })
        .run(tauri::generate_context!())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Не удалось запустить пробу: {error}");
            ExitCode::FAILURE
        }
    }
}

fn start_exit_timer(app: &App) -> io::Result<()> {
    let handle = app.handle().clone();
    thread::Builder::new().spawn(move || {
        thread::sleep(DISPLAY_TIME);
        handle.exit(0);
    })?;
    Ok(())
}

fn show_overlay(app: &App, ignore_cursor: bool) -> Result<(), Box<dyn Error>> {
    let monitor = app
        .primary_monitor()?
        .ok_or_else(|| io::Error::other("основной монитор недоступен"))?;
    let window = WebviewWindowBuilder::new(app, "overlay", WebviewUrl::App("index.html".into()))
        .title("Overlay Spike")
        .decorations(false)
        .shadow(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .focusable(false)
        .visible(false)
        .build()?;

    window.set_position(*monitor.position())?;
    window.set_size(*monitor.size())?;
    window.set_ignore_cursor_events(ignore_cursor)?;

    window.show()?;
    Ok(())
}
