use std::{env, error::Error, fs};

use tauri::{App, Manager};

use crate::{overlay_builder, place_overlay};

#[derive(Clone, Copy)]
pub(super) enum Mode {
    Static,
    Transform,
    Redraw,
}

impl Mode {
    pub(super) fn parse(value: &str) -> Option<Self> {
        match value {
            "static" => Some(Self::Static),
            "transform" => Some(Self::Transform),
            "redraw" => Some(Self::Redraw),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Static => "static",
            Self::Transform => "transform",
            Self::Redraw => "redraw",
        }
    }
}

pub(super) fn show(app: &App, mode: Mode) -> Result<(), Box<dyn Error>> {
    let name = mode.name();
    let page = format!("breathing.html?mode={name}");
    let mut builder = overlay_builder(app, "breathing", &page);
    if let Some(profile) = env::var_os("OVERLAY_BREATH_PROFILE") {
        builder = builder.data_directory(profile.into());
    }
    if let Some(marker) = env::var_os("OVERLAY_BREATH_READY") {
        let title = format!("breathing-ready:{name}");
        builder = builder.on_document_title_changed(move |window, actual| {
            if actual == title
                && let Err(error) = fs::write(&marker, name)
            {
                eprintln!("Не удалось записать готовность пробы: {error}");
                window.app_handle().exit(1);
            }
        });
    }
    place_overlay(app, &builder.build()?, true)
}
