use std::{env, ops::Range, time::Duration};

pub(super) const TRIALS: usize = 50;

pub(super) struct Batch {
    pub(super) trials: Range<usize>,
    pub(super) interval: Duration,
    pub(super) timeout: Duration,
}

impl Batch {
    pub(super) fn from_env() -> Result<Self, String> {
        let start = number("PICK_TRIAL_START", 1)?;
        let end = number("PICK_TRIAL_END", TRIALS)?;
        if start == 0 || start > end || end > TRIALS {
            return Err(format!(
                "Диапазон сценариев должен быть в пределах 1–{TRIALS}."
            ));
        }
        let millis = number("PICK_INTERVAL_MS", 0)?;
        let seconds = number("PICK_TIMEOUT_SECS", 30)?;
        if seconds == 0 {
            return Err("PICK_TIMEOUT_SECS должен быть больше нуля.".into());
        }
        Ok(Self {
            trials: start - 1..end,
            interval: Duration::from_millis(millis as u64),
            timeout: Duration::from_secs(seconds as u64),
        })
    }
}

fn number(name: &str, default: usize) -> Result<usize, String> {
    match env::var(name) {
        Ok(value) => value
            .parse()
            .map_err(|_| format!("{name}: ожидается целое число.")),
        Err(env::VarError::NotPresent) => Ok(default),
        Err(env::VarError::NotUnicode(_)) => Err(format!("{name}: ожидается целое число.")),
    }
}
