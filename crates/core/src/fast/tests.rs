use crate::{observation::Observation, plan::TargetSpec};
use serde::Deserialize;
use std::{fs, path::Path};

#[derive(Deserialize)]
struct Case {
    title: String,
    observation: String,
    target: TargetSpec,
}

#[test]
fn candidate_scores_for_saved_targets() {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../../testdata/ladder_targets.json")).unwrap();
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/observations");
    let mut scores = Vec::new();
    for case in cases {
        let path = directory.join(format!("{}.json", case.observation));
        let observation: Observation = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        let candidates: Vec<_> = super::rank(&case.target, &observation)
            .scored
            .into_iter()
            .map(|(score, element)| (element.id.0, score))
            .collect();
        scores.push(format!("{} {candidates:?}", case.title));
    }
    insta::assert_snapshot!(scores.join("\n"));
}
