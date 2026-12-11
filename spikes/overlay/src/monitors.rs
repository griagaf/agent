use std::{error::Error, io};

use tauri::{
    App, Monitor, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

use crate::build_overlay;

const WIDTH: u32 = 640;
const HEIGHT: u32 = 340;

pub(super) fn show(app: &App) -> Result<(), Box<dyn Error>> {
    let monitors = app.available_monitors()?;
    if monitors.len() < 2 {
        return Err(io::Error::other("нужны два монитора в режиме расширения").into());
    }
    for (index, monitor) in monitors.iter().enumerate() {
        let target = show_target(app, monitor, index)?;
        show_outline(app, monitor, index, &target)?;
    }
    Ok(())
}

fn show_target(app: &App, monitor: &Monitor, index: usize) -> tauri::Result<WebviewWindow> {
    let window = WebviewWindowBuilder::new(
        app,
        format!("target-{index}"),
        WebviewUrl::App("monitor-target.html".into()),
    )
    .title("Overlay Target")
    .decorations(false)
    .shadow(false)
    .always_on_top(true)
    .resizable(false)
    .skip_taskbar(true)
    .focused(false)
    .focusable(false)
    .visible(false)
    .build()?;
    let origin = monitor.position();
    let size = monitor.size();
    let offset_x = (i64::from(size.width) - i64::from(WIDTH)) / 2;
    let offset_y = (i64::from(size.height) - i64::from(HEIGHT)) / 2;
    window.set_position(PhysicalPosition::new(
        origin.x + offset_x as i32,
        origin.y + offset_y as i32,
    ))?;
    window.set_size(PhysicalSize::new(WIDTH, HEIGHT))?;
    window.show()?;
    Ok(window)
}

fn show_outline(
    app: &App,
    monitor: &Monitor,
    index: usize,
    target: &WebviewWindow,
) -> Result<WebviewWindow, Box<dyn Error>> {
    let origin = monitor.position();
    let position = target.inner_position()?;
    let size = target.inner_size()?;
    let page = format!(
        "index.html?rect={},{},{},{}",
        position.x - origin.x,
        position.y - origin.y,
        size.width,
        size.height
    );
    let window = build_overlay(app, &format!("overlay-{index}"), &page)?;
    window.set_position(*origin)?;
    window.set_size(*monitor.size())?;
    window.set_ignore_cursor_events(true)?;
    if window.inner_position()? != *origin || window.inner_size()? != *monitor.size() {
        return Err(
            io::Error::other("клиентская область оверлея отличается от границ монитора").into(),
        );
    }
    window.show()?;
    Ok(window)
}
