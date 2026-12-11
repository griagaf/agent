//! Проба прозрачного оверлея и карточки подсказки.

#[cfg(windows)]
mod affinity;
mod breathing;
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
    Breathing(breathing::Mode),
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let mode = match (args.next(), args.next(), args.next()) {
        (None, None, None) => Mode::Overlay,
        (Some(flag), None, None) if flag == "--block" => Mode::Block,
        (Some(flag), None, None) if flag == "--card" => Mode::Card,
        (Some(flag), None, None) if flag == "--monitors" => Mode::Monitors,
        (Some(flag), None, None) if flag == "--verify-monitors" => Mode::VerifyMonitors,
        (Some(flag), Some(value), None) if flag == "--breathing" => {
            match value.to_str().and_then(breathing::Mode::parse) {
                Some(mode) => Mode::Breathing(mode),
                None => {
                    eprintln!("Режим обводки: static, transform или redraw");
                    return ExitCode::FAILURE;
                }
            }
        }
        _ => {
            eprintln!(
                "Использование: overlay-spike [--block | --card | --monitors | --verify-monitors | --breathing MODE]"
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
    if let Mode::Breathing(mode) = mode {
        return breathing::show(app, mode);
    }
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
    let window = build_overlay(app, "overlay", "index.html")?;
    place_overlay(app, &window, ignore_cursor)
}

fn place_overlay(
    app: &App,
    window: &tauri::WebviewWindow,
    ignore_cursor: bool,
) -> Result<(), Box<dyn Error>> {
    let monitor = app
        .primary_monitor()?
        .ok_or_else(|| io::Error::other("основной монитор недоступен"))?;
    window.set_position(*monitor.position())?;
    window.set_size(*monitor.size())?;
    window.set_ignore_cursor_events(ignore_cursor)?;
    window.show()?;
    Ok(())
}

fn build_overlay(app: &App, label: &str, page: &str) -> tauri::Result<tauri::WebviewWindow> {
    overlay_builder(app, label, page).build()
}

fn overlay_builder<'a>(
    app: &'a App,
    label: &str,
    page: &str,
) -> WebviewWindowBuilder<'a, tauri::Wry, App> {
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
}
