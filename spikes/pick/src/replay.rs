use std::{collections::BTreeMap, fs};

use crate::{
    api::{Pick, Usage},
    batch::TRIALS,
    cases, choose_model,
    report::{HEADER, Stats},
};

pub(super) fn summarize(paths: &[String]) -> Result<(), String> {
    let mut models = BTreeMap::<String, ([bool; TRIALS], Stats)>::new();
    for path in paths {
        let contents = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
        let mut lines = contents.trim_start_matches('\u{feff}').lines();
        if lines.next() != Some(HEADER) {
            return Err(format!("{path}: неизвестный заголовок TSV."));
        }
        for (index, line) in lines.enumerate() {
            let bad_row = || format!("{path}: некорректная или повторная строка {}.", index + 2);
            let fields: Vec<_> = line.split('\t').collect();
            let [
                model,
                trial,
                expected,
                answer,
                status,
                millis,
                input,
                output,
            ] = fields[..]
            else {
                return Err(bad_row());
            };
            let trial: usize = trial.parse().map_err(|_| bad_row())?;
            let expected: usize = expected.parse().map_err(|_| bad_row())?;
            let millis = millis.parse().map_err(|_| bad_row())?;
            if model.is_empty()
                || !(1..=TRIALS).contains(&trial)
                || expected != cases::trial(trial - 1).1
            {
                return Err(bad_row());
            }
            let (seen, stats) = models
                .entry(model.to_owned())
                .or_insert_with(|| ([false; TRIALS], Stats::default()));
            if std::mem::replace(&mut seen[trial - 1], true) {
                return Err(bad_row());
            }
            let pick = match status {
                "correct" | "wrong" | "invalid_answer" => {
                    let answer = match answer {
                        "" => None,
                        value => Some(value.parse::<usize>().map_err(|_| bad_row())?),
                    };
                    let expected_status = match answer {
                        Some(id) if id == expected => "correct",
                        Some(1..=10) => "wrong",
                        None => "invalid_answer",
                        Some(_) => return Err(bad_row()),
                    };
                    if status != expected_status {
                        return Err(bad_row());
                    }
                    let usage = match (input, output) {
                        ("", "") => None,
                        (prompt, completion) => Some(Usage {
                            prompt_tokens: prompt.parse().map_err(|_| bad_row())?,
                            completion_tokens: completion.parse().map_err(|_| bad_row())?,
                        }),
                    };
                    Ok(Pick { answer, usage })
                }
                error
                    if !error.is_empty()
                        && answer.is_empty()
                        && input.is_empty()
                        && output.is_empty() =>
                {
                    Err(error.to_owned())
                }
                _ => return Err(bad_row()),
            };
            stats.record(model, trial, expected, millis, pick, false);
        }
    }

    if !(2..=3).contains(&models.len()) || models.values().any(|(seen, _)| seen.contains(&false)) {
        for (model, (_, stats)) in &mut models {
            stats.summarize(model);
        }
        return Err(
            "Для сводки нужны ровно 50 сценариев для каждой из двух или трёх моделей.".into(),
        );
    }
    let (models, mut summaries): (Vec<_>, Vec<_>) = models
        .into_iter()
        .map(|(model, (_, stats))| (model, stats))
        .unzip();
    choose_model(&models, &mut summaries)
}
