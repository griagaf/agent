//! Выбор следующего способа помощи по числу неудач на шаге.

use crate::outcome::Escalation;
use crate::plan::StepId;

struct Thresholds {
    vision: u8,
    replan: u8,
    ask_human: u8,
}

const THRESHOLDS: Thresholds = Thresholds {
    vision: 1,
    replan: 2,
    ask_human: 3,
};

/// Попытки автоматической помощи в одном пункте плана.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepFailures {
    step: StepId,
    count: u8,
}

impl StepFailures {
    /// До первой неудачи доступен короткий вызов.
    pub fn new(step: StepId) -> Self {
        Self { step, count: 0 }
    }

    /// Повторный вход в тот же пункт сохраняет число неудач.
    pub fn enter(&mut self, step: StepId) {
        if self.step != step {
            *self = Self::new(step);
        }
    }

    /// Учитывает неудачную попытку автоматической помощи.
    pub fn record_failure(&mut self) {
        self.count = self.count.saturating_add(1);
    }

    /// После исчерпания попыток остаётся обратиться к человеку.
    pub fn escalation(&self) -> Escalation {
        if self.count >= THRESHOLDS.ask_human {
            Escalation::AskHuman
        } else if self.count >= THRESHOLDS.replan {
            Escalation::Replan
        } else if self.count >= THRESHOLDS.vision {
            Escalation::VisionCall
        } else {
            Escalation::ShortCall
        }
    }

    /// Заголовок обращения к человеку при исчерпании попыток.
    pub fn message(&self) -> Option<&'static str> {
        (self.escalation() == Escalation::AskHuman).then_some("Этот шаг не даётся")
    }
}
