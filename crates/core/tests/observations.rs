//! Проверка формата сохранённых наблюдений через публичный контракт ядра.

use std::{collections::HashMap, fs, path::Path};

use mentor_core::observation::Observation;

#[test]
fn saved_observations_can_be_used_without_windows() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/observations");
    let mut count = 0;
    for entry in fs::read_dir(&directory).expect("каталог сохранённых наблюдений")
    {
        let path = entry.expect("запись каталога").path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }

        let json = fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let observation: Observation = serde_json::from_slice(&json)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert!(!observation.windows.is_empty(), "{}", path.display());
        let windows: HashMap<_, _> = observation
            .elements
            .iter()
            .map(|element| (element.id, element.window))
            .collect();
        assert_eq!(
            windows.len(),
            observation.elements.len(),
            "{}",
            path.display()
        );
        for element in &observation.elements {
            assert!(
                usize::from(element.window) < observation.windows.len(),
                "{}",
                path.display()
            );
            if let Some(parent) = element.parent {
                assert_ne!(parent, element.id, "{}", path.display());
                assert_eq!(
                    windows.get(&parent),
                    Some(&element.window),
                    "{}",
                    path.display()
                );
            }
            assert!(
                !element.password || element.value.is_none(),
                "{}",
                path.display()
            );
        }
        count += 1;
    }

    assert!((15..=20).contains(&count), "наблюдений: {count}");
}
