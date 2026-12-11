//! Проба прозрачного оверлея и карточки подсказки.

#[cfg(windows)]
mod affinity;
#[cfg(windows)]
mod card;
#[cfg(windows)]
mod monitors;

use std::{env, error::Error, io, process::ExitCode, thread, time::Duration};
use tauri::{App, WebviewUrl, WebviewWindowBuilder};

const DISPLAY_TIME: Duration = Duration::from_secs(120);

enum Mode {
    Overlay,
    Block,
    Card,
    Monitors,
    VerifyMonitors,
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let mode = match (args.next(), args.next()) {
        (None, None) => Mode::Overlay,
        (Some(flag), None) if flag == "--block" => Mode::Block,
        (Some(flag), None) if flag == "--card" => Mode::Card,
        (Some(flag), None) if flag == "--monitors" => Mode::Monitors,
        (Some(flag), None) if flag == "--verify-monitors" => Mode::VerifyMonitors,
        _ => {
            eprintln!(
                "Использование: overlay-spike [--block | --card | --monitors | --verify-monitors]"
            );
            return ExitCode::FAILURE;
        }
    };
    if cfg!(not(windows)) && matches!(mode, Mode::Card | Mode::Monitors | Mode::VerifyMonitors) {
        eprintln!("Этот режим пробы поддерживается только на Windows");
        return ExitCode::FAILURE;
    }

    match tauri::Builder::default()
        .setup(move |app| {
            if let Err(error) = show_windows(app, mode) {
                eprintln!("Не удалось открыть окна пробы: {error}");
                app.handle().exit(1);
            }
            Ok(())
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

fn show_windows(app: &App, mode: Mode) -> Result<(), Box<dyn Error>> {
    start_exit_timer(app)?;
    #[cfg(windows)]
    if matches!(mode, Mode::Monitors | Mode::VerifyMonitors) {
        return monitors::show(app, matches!(mode, Mode::VerifyMonitors));
    }
    show_overlay(app, !matches!(mode, Mode::Block))?;
    #[cfg(windows)]
    if matches!(mode, Mode::Card) {
        card::show(app)?;
    }
    Ok(())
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
    let window = build_overlay(app, "overlay", "index.html")?;
    window.set_position(*monitor.position())?;
    window.set_size(*monitor.size())?;
    window.set_ignore_cursor_events(ignore_cursor)?;
    window.show()?;
    Ok(())
}

fn build_overlay(app: &App, label: &str, page: &str) -> tauri::Result<tauri::WebviewWindow> {
    WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()))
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
        .build()
}
