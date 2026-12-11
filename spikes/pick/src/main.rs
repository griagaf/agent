mod api;
mod cases;
mod report;

use std::{
    collections::HashSet,
    env,
    process::ExitCode,
    time::{Duration, Instant},
};

use reqwest::{Url, blocking::Client, redirect::Policy};

const TRIALS: usize = 50;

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
    if !(2..=3).contains(&models.len())
        || models.iter().collect::<HashSet<_>>().len() != models.len()
        || models
            .iter()
            .any(|id| id.is_empty() || id.contains(char::is_whitespace))
    {
        return Err("Передайте два или три разных идентификатора моделей.".into());
    }
    let endpoint = endpoint()?;
    let key = env::var("PICK_API_KEY").ok().filter(|key| !key.is_empty());
    let client = Client::builder()
        .redirect(Policy::none())
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|_| "Не удалось создать HTTP-клиент.")?;

    let mut stats: Vec<_> = models.iter().map(|_| report::Stats::default()).collect();
    println!(
        "model\ttrial\texpected\tanswer\tstatus\tlatency_ms\tprompt_tokens\tcompletion_tokens"
    );
    for trial in 0..TRIALS {
        let (prompt, expected) = cases::trial(trial);
        for offset in 0..models.len() {
            let index = (trial + offset) % models.len();
            let model = &models[index];
            let start = Instant::now();
            let result = api::pick(&client, &endpoint, key.as_deref(), model, &prompt);
            stats[index].record(
                model,
                trial + 1,
                expected,
                start.elapsed().as_millis(),
                result,
            );
        }
    }

    let scores: Vec<_> = stats
        .iter_mut()
        .zip(&models)
        .map(|(stats, model)| stats.summarize(model).map(|score| (score, model)))
        .collect();
    let scores: Option<Vec<_>> = scores.into_iter().collect();
    let Some(mut scores) = scores else {
        return Err("Выбор модели требует полных замеров по всем моделям.".into());
    };
    scores.sort_unstable();
    if scores[0].0.0 == TRIALS || scores[0].0 == scores[1].0 {
        return Err("Замеры не выделили модель для лёгкого слота.".into());
    }
    eprintln!("Модель для лёгкого слота: {}", scores[0].1);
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
