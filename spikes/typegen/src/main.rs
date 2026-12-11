use std::{error::Error, fs, path::Path};

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::test::MockRuntime;
use ts_rs::{Config, TS};

include!(concat!(env!("OUT_DIR"), "/contract.rs"));
use plan::{PlanStep, StepId};
#[derive(Debug, PartialEq, Serialize, Deserialize, Type, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
enum View {
    Idle,
    Step { step: PlanStep },
}

#[tauri::command]
#[specta::specta]
fn current_view(step_id: Option<StepId>) -> View {
    match step_id {
        Some(id) => {
            let mut step: PlanStep = serde_json::from_str(include_str!("../sample.json"))
                .expect("step fixture matches the core contract");
            step.id = id;
            View::Step { step }
        }
        None => View::Idle,
    }
}
fn main() -> Result<(), Box<dyn Error>> {
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("generated");
    fs::create_dir_all(&output)?;
    tauri_specta::Builder::<MockRuntime>::new()
        .commands(tauri_specta::collect_commands![current_view])
        .export(
            specta_typescript::Typescript::default(),
            output.join("specta.ts"),
        )?;
    let config = Config::new().with_out_dir(output.join("ts-rs"));
    View::export_all(&config)?;
    let view = serde_json::to_string_pretty(&current_view(Some(StepId(1))))?;
    fs::write(
        output.join("sample.ts"),
        format!(
            "import type {{ commands }} from './specta';\n\
             import type {{ View }} from './ts-rs/View';\n\
             export const sample = {view} satisfies Awaited<ReturnType<typeof commands.currentView>> & View;\n"
        ),
    )?;
    Ok(())
}
