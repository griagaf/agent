mod api;
mod batch;
mod cases;
mod replay;
mod report;

use std::{
    collections::HashSet,
    env,
    process::ExitCode,
    thread,
    time::{Duration, Instant},
};

use reqwest::{Url, blocking::Client, redirect::Policy};

use batch::{Batch, TRIALS};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let models: Vec<_> = env::args().skip(1).collect();
    if models
        .first()
        .is_some_and(|argument| argument == "--summarize")
    {
        return replay::summarize(&models[1..]);
    }
    if !(2..=3).contains(&models.len())
        || models.iter().collect::<HashSet<_>>().len() != models.len()
        || models
            .iter()
            .any(|id| id.is_empty() || id.contains(char::is_whitespace))
    {
        return Err("Передайте два или три разных идентификатора моделей.".into());
    }
    let endpoint = endpoint()?;
    let batch = Batch::from_env()?;
    let disable_reasoning = env::var("PICK_DISABLE_REASONING").as_deref() == Ok("1");
    let key = env::var("PICK_API_KEY").ok().filter(|key| !key.is_empty());
    let client = Client::builder()
        .redirect(Policy::none())
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|_| "Не удалось создать HTTP-клиент.")?;

    let mut stats: Vec<_> = models.iter().map(|_| report::Stats::default()).collect();
    println!("{}", report::HEADER);
    let complete = batch.trials.len() == TRIALS;
    let mut previous_start: Option<Instant> = None;
    for trial in batch.trials {
        let (prompt, expected) = cases::trial(trial);
        for offset in 0..models.len() {
            let index = (trial + offset) % models.len();
            let model = &models[index];
            if let Some(previous_start) = previous_start {
                thread::sleep(batch.interval.saturating_sub(previous_start.elapsed()));
            }
            let start = Instant::now();
            previous_start = Some(start);
            let result = api::pick(
                &client,
                &endpoint,
                key.as_deref(),
                model,
                &prompt,
                disable_reasoning,
            );
            stats[index].record(
                model,
                trial + 1,
                expected,
                start.elapsed().as_millis(),
                result,
                true,
            );
        }
    }

    if !complete {
        return Ok(());
    }
    choose_model(&models, &mut stats)
}

fn choose_model(models: &[String], stats: &mut [report::Stats]) -> Result<(), String> {
    let mut scores: Vec<_> = stats
        .iter_mut()
        .zip(models)
        .map(|(stats, model)| (stats.summarize(model), model))
        .collect();
    scores.sort_unstable();
    let ((misses, _, _), winner) = scores[0];
    if misses == TRIALS || scores[0].0 == scores[1].0 {
        return Err("Замеры не выделили модель для лёгкого слота.".into());
    }
    eprintln!("Модель для лёгкого слота: {winner}");
    Ok(())
}

fn endpoint() -> Result<Url, String> {
    let value = env::var("PICK_API_URL")
        .map_err(|_| "Задайте PICK_API_URL с полным адресом chat/completions.")?;
    let url = Url::parse(&value).map_err(|_| "Некорректный PICK_API_URL.")?;
    let loopback = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if !(url.scheme() == "https" || url.scheme() == "http" && loopback)
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(
            "PICK_API_URL должен использовать HTTPS или локальный HTTP без логина и пароля.".into(),
        );
    }
    Ok(url)
}
