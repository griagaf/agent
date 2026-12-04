//! Запуск отдельного приложения для пробы оверлея.

use tauri::{WebviewUrl, WebviewWindowBuilder};

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .setup(|app| {
            WebviewWindowBuilder::new(app, "overlay", WebviewUrl::App("index.html".into()))
                .title("Overlay Spike")
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
}
