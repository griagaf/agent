use crate::api::Pick;

pub(super) const HEADER: &str =
    "model\ttrial\texpected\tanswer\tstatus\tlatency_ms\tprompt_tokens\tcompletion_tokens";

#[derive(Default)]
pub(super) struct Stats {
    times: Vec<u128>,
    correct: usize,
    valid: usize,
    errors: usize,
    usage_count: usize,
    input: u128,
    output: u128,
}

impl Stats {
    pub(super) fn record(
        &mut self,
        model: &str,
        trial: usize,
        expected: usize,
        millis: u128,
        result: Result<Pick, String>,
        print: bool,
    ) {
        self.times.push(millis);
        let (answer, input, output, status) = match result {
            Ok(pick) => {
                let status = match pick.answer {
                    Some(answer) if answer == expected => {
                        self.correct += 1;
                        "correct"
                    }
                    Some(_) => "wrong",
                    None => "invalid_answer",
                };
                self.valid += usize::from(pick.answer.is_some());
                let (input, output) = pick.usage.map_or_else(
                    || (String::new(), String::new()),
                    |usage| {
                        self.usage_count += 1;
                        self.input += u128::from(usage.prompt_tokens);
                        self.output += u128::from(usage.completion_tokens);
                        (
                            usage.prompt_tokens.to_string(),
                            usage.completion_tokens.to_string(),
                        )
                    },
                );
                (
                    pick.answer
                        .map(|value| value.to_string())
                        .unwrap_or_default(),
                    input,
                    output,
                    status.to_owned(),
                )
            }
            Err(error) => {
                self.errors += 1;
                (String::new(), String::new(), String::new(), error)
            }
        };
        if print {
            println!(
                "{model}\t{trial}\t{expected}\t{answer}\t{status}\t{millis}\t{input}\t{output}"
            );
        }
    }

    pub(super) fn summarize(&mut self, model: &str) -> Option<(usize, u128, u128)> {
        self.times.sort_unstable();
        let count = self.times.len();
        let p50 = self.times[(count * 50).div_ceil(100) - 1];
        let p95 = self.times[(count * 95).div_ceil(100) - 1];
        let total = self.input + self.output;
        eprintln!(
            "{model}: верно {}/{count} ({:.1}%), числовых ответов {}, ошибок API {}; p50 {p50} мс, p95 {p95} мс; токены вход {}/выход {} (данные по {}/{count})",
            self.correct,
            100.0 * self.correct as f64 / count as f64,
            self.valid,
            self.errors,
            self.input,
            self.output,
            self.usage_count
        );
        (self.errors == 0 && self.usage_count == count).then_some((
            count - self.correct,
            p95,
            total,
        ))
    }
}
