//! Локальная проверка условий действия.

use crate::{
    condition::{
        Condition,
        Verdict::{self, Met, NotYet, Unknown},
    },
    observation::{Observation, TreeQuality},
    text_match,
};

/// Проверяет условие по снимкам. Сам выбор ответа на снимках не виден.
#[must_use]
pub fn judge(condition: &Condition, before: &Observation, after: &Observation) -> Verdict {
    Judge {
        before,
        after,
        answer: None,
    }
    .check(condition)
}

/// Данные одного действия, включая выбор из события AnswerChosen.
pub struct Judge<'a> {
    /// Экран перед действием.
    pub before: &'a Observation,
    /// Экран после действия.
    pub after: &'a Observation,
    /// Индекс выбранного ответа, если получено событие выбора.
    pub answer: Option<u32>,
}

fn empty(screen: &Observation) -> bool {
    screen.quality == TreeQuality::Empty || screen.elements.is_empty()
}

impl Judge<'_> {
    /// Проверяет условие по данным действия.
    #[must_use]
    pub fn check(&self, condition: &Condition) -> Verdict {
        if empty(self.after) {
            return Unknown;
        }
        verdict(self.leaf(condition))
    }

    fn leaf(&self, condition: &Condition) -> Option<bool> {
        use Condition::*;
        match condition {
            WindowAppeared { title } | WindowClosed { title } => {
                if empty(self.before) {
                    return None;
                }
                let present = |screen: &Observation| {
                    screen
                        .windows
                        .iter()
                        .any(|w| text_match::matches(title, &w.title))
                };
                let appears = matches!(condition, WindowAppeared { .. });
                Some(present(self.before) != appears && present(self.after) == appears)
            }
            ForegroundIs { app } => Some(
                self.after
                    .windows
                    .iter()
                    .any(|w| w.foreground && w.app == *app),
            ),
            Answered => self.answer.map(|_| true),
            _ => None,
        }
    }
}

fn verdict(result: Option<bool>) -> Verdict {
    match result {
        Some(true) => Met,
        Some(false) => NotYet,
        None => Unknown,
    }
}
