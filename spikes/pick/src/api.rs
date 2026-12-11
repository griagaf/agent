use reqwest::blocking::Client;
use serde::Deserialize;
use serde_json::json;

const INSTRUCTION: &str =
    "Выбери один элемент интерфейса для указанной цели. Ответь только его номером.";

#[derive(Deserialize)]
struct Response {
    choices: Vec<Choice>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Deserialize)]
struct Message {
    content: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct Usage {
    pub(super) prompt_tokens: u64,
    pub(super) completion_tokens: u64,
}

pub(super) struct Pick {
    pub(super) answer: Option<usize>,
    pub(super) usage: Option<Usage>,
}

pub(super) fn pick(
    client: &Client,
    endpoint: &reqwest::Url,
    key: Option<&str>,
    model: &str,
    prompt: &str,
    disable_reasoning: bool,
) -> Result<Pick, String> {
    let mut body = json!({
        "model": model,
        "messages": [
            {"role": "system", "content": INSTRUCTION},
            {"role": "user", "content": prompt}
        ],
        "stream": false
    });
    if disable_reasoning {
        body["reasoning_effort"] = json!("none");
        body["max_completion_tokens"] = json!(256);
    } else {
        body["temperature"] = json!(0);
        body["max_tokens"] = json!(256);
    }
    let request = client.post(endpoint.clone()).json(&body);
    let request = match key {
        Some(key) => request.bearer_auth(key),
        None => request,
    };
    let response = request.send().map_err(|error| {
        if error.is_timeout() {
            "timeout"
        } else {
            "transport"
        }
        .to_owned()
    })?;
    if !response.status().is_success() {
        return Err(format!("http_{}", response.status().as_u16()));
    }
    let response: Response = response.json().map_err(|_| "invalid_response".to_owned())?;
    let answer = response
        .choices
        .first()
        .and_then(|choice| choice.message.content.as_deref())
        .and_then(parse_answer);
    Ok(Pick {
        answer,
        usage: response.usage,
    })
}

fn parse_answer(content: &str) -> Option<usize> {
    match content.trim() {
        answer @ ("1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "10") => {
            answer.parse().ok()
        }
        _ => None,
    }
}

#[test]
fn only_a_bare_candidate_number_is_valid() {
    assert_eq!(parse_answer(" 10\n"), Some(10));
    for text in ["0", "11", "03", "+3", "Ответ: 3", "3."] {
        assert_eq!(parse_answer(text), None, "{text}");
    }
}
