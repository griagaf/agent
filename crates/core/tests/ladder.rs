//! Воспроизводимая проба S2-01 на сохранённых наблюдениях.

use std::{fs, path::Path};

use mentor_core::{
    observation::{ElementRef, Observation},
    plan::TargetSpec,
};
use serde::Deserialize;

#[path = "ladder/matcher.rs"]
mod matcher;

#[derive(Deserialize)]
struct Case {
    title: String,
    observation: String,
    target: TargetSpec,
    element: Option<ElementRef>,
    stage: Option<u8>,
}

#[test]
fn ladder_on_twenty_saved_targets() {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../testdata/ladder_targets.json")).unwrap();
    assert_eq!(cases.len(), 20);
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/observations");
    let mut outcomes = [0; 3];
    let mut mismatches = Vec::new();
    println!("| Цель | Снимок | Результат |");
    println!("|---|---|---|");
    for case in &cases {
        let path = directory.join(format!("{}.json", case.observation));
        let json = fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let observation: Observation = serde_json::from_slice(&json)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        if let Some(id) = case.element {
            assert!(observation.elements.iter().any(|element| element.id == id));
        }
        let expected = case.stage.map(|stage| (stage, case.element.unwrap()));
        let actual = matcher::find(&case.target, &observation);
        let result = match actual {
            Some((2, id)) if Some(id) == case.element => {
                outcomes[0] += 1;
                "Ступень 2"
            }
            Some((3, id)) if Some(id) == case.element => {
                outcomes[1] += 1;
                "Ступень 3"
            }
            Some(_) => "Ошибка выбора",
            None => {
                outcomes[2] += 1;
                "Не найдено"
            }
        };
        println!("| {} | `{}` | {result} |", case.title, case.observation);
        if actual != expected {
            mismatches.push(format!(
                "{}: ожидалось {expected:?}, получено {actual:?}",
                case.title
            ));
        }
    }

    let [exact, scored, missing] = outcomes;
    let found = exact + scored;
    println!("Ступень 2: {exact}. Ступень 3: {scored}. Не найдено: {missing}.");
    println!(
        "Найдено {found}/{}. Больше половины: {}.",
        cases.len(),
        found * 2 > cases.len()
    );
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
