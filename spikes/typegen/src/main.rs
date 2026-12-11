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
fn commands() -> tauri_specta::Builder<MockRuntime> {
    tauri_specta::Builder::new().commands(tauri_specta::collect_commands![current_view])
}

fn main() -> Result<(), Box<dyn Error>> {
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("generated");
    fs::create_dir_all(&output)?;
    commands().export(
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tauri::ipc::{CallbackFn, InvokeBody};
    use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder, mock_context, noop_assets};
    use tauri::webview::InvokeRequest;

    #[test]
    fn command_accepts_the_argument_used_by_both_clients() {
        let app = mock_builder()
            .invoke_handler(commands().invoke_handler())
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = tauri::WebviewWindowBuilder::new(&app, "test", Default::default())
            .build()
            .unwrap();
        let response = get_ipc_response(
            &window,
            InvokeRequest {
                cmd: "current_view".into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: "http://tauri.localhost".parse().unwrap(),
                body: InvokeBody::Json(json!({"stepId": 2})),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.into(),
            },
        )
        .unwrap();
        assert_eq!(
            response.deserialize::<View>().unwrap(),
            current_view(Some(StepId(2)))
        );
    }

    #[test]
    fn serde_checks_the_character_length() {
        assert_eq!(
            serde_json::from_value::<plan::Key>(json!({"char": "Ж"})).unwrap(),
            plan::Key::Char('Ж')
        );
        assert!(serde_json::from_value::<plan::Key>(json!({"char": "ЖЖ"})).is_err());
    }
}
