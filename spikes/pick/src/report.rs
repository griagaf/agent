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
        let (answer, input, output, status) = match result {
            Ok(pick) => {
                self.times.push(millis);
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

    pub(super) fn summarize(&mut self, model: &str) -> (usize, u128, u128) {
        self.times.sort_unstable();
        let count = self.times.len() + self.errors;
        let percentile = |p: usize| {
            let rank = (self.times.len() * p).div_ceil(100);
            rank.checked_sub(1).map(|index| self.times[index])
        };
        let display =
            |value: Option<u128>| value.map_or_else(|| "—".to_owned(), |ms| format!("{ms} мс"));
        let p95 = percentile(95);
        let total = self.input + self.output;
        eprintln!(
            "{model}: верно {}/{count} ({:.1}%), числовых ответов {}, ошибок API {}; p50 {}, p95 {}; токены вход {}/выход {} (данные по {}/{count})",
            self.correct,
            100.0 * self.correct as f64 / count as f64,
            self.valid,
            self.errors,
            display(percentile(50)),
            display(p95),
            self.input,
            self.output,
            self.usage_count
        );
        (
            count - self.correct,
            p95.unwrap_or(u128::MAX),
            if self.usage_count == count {
                total
            } else {
                u128::MAX
            },
        )
    }
}
