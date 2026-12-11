//! Измеряет доставку тестовых щелчков и сопоставление через UI Automation.

#[cfg(windows)]
mod benchmark;
#[cfg(windows)]
mod events;
#[cfg(windows)]
mod fixture;
#[cfg(windows)]
mod hooks;
#[cfg(windows)]
mod inject;
#[cfg(windows)]
mod metrics;
#[cfg(windows)]
mod pump;

#[cfg(windows)]
type ProbeResult<T = ()> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Проба ввода завершилась с ошибкой: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(windows)]
fn run() -> ProbeResult {
    use std::{io, thread};
    use windows::Win32::System::Threading::GetCurrentThreadId;

    uia_tree_spike::use_physical_coordinates()?;
    let fixture = fixture::Fixture::open()?;
    let (window, buttons) = fixture.handles();
    // SAFETY: поток уже создал окно и имеет очередь Win32.
    let ui_thread = unsafe { GetCurrentThreadId() };
    let worker = thread::Builder::new()
        .name("input-benchmark".into())
        .spawn(move || {
            let result = benchmark::run(window, buttons);
            pump::quit(ui_thread)?;
            result
        })?;
    pump::run()?;
    worker
        .join()
        .map_err(|_| io::Error::other("поток замера завершился с паникой"))?
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("Проба низкоуровневых хуков поддерживается только на Windows");
    std::process::ExitCode::FAILURE
}
