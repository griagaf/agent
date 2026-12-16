//! Локальная проверка условий действия.

mod element;

use crate::{
    condition::{
        Condition, TextMatch,
        Verdict::{self, Met, NotYet, Unknown},
    },
    fast,
    observation::{Element, Observation, Role, TreeQuality},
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
    /// Обходит вложенные группы без рекурсии. Пустая группа не подтверждает успех.
    #[must_use]
    pub fn check(&self, mut condition: &Condition) -> Verdict {
        if empty(self.after) {
            return Unknown;
        }
        let mut stack = Vec::new();
        loop {
            let mut result = match condition {
                Condition::All { of } | Condition::Any { of } => {
                    if let Some((first, rest)) = of.split_first() {
                        let neutral = if matches!(condition, Condition::All { .. }) {
                            Met
                        } else {
                            NotYet
                        };
                        stack.push((rest, neutral, neutral));
                        condition = first;
                        continue;
                    }
                    Unknown
                }
                _ => verdict(self.leaf(condition)),
            };
            loop {
                let Some((rest, neutral, partial)) = stack.pop() else {
                    return result;
                };
                if result != neutral && result != Unknown {
                    continue;
                }
                if result == neutral {
                    result = partial;
                }
                if let Some((next, rest)) = rest.split_first() {
                    stack.push((rest, neutral, result));
                    condition = next;
                    break;
                }
            }
        }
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
            ElementAppeared { target } | ElementGone { target } => {
                if empty(self.before) {
                    return None;
                }
                let appears = matches!(condition, ElementAppeared { .. });
                let before = element::find(target, self.before).present()?;
                let after = element::find(target, self.after).present()?;
                Some(before != appears && after == appears)
            }
            FocusIn { target } => element::find(target, self.after).check(|e| Some(e.focused)),
            Visible { target } => {
                element::find(target, self.after).check(|e| Some(fast::visible(e)))
            }
            Selected { target } => element::find(target, self.after).check(|e| Some(e.selected)),
            Toggled { target, on } => {
                element::find(target, self.after).check(|e| Some(e.toggled? == *on))
            }
            ValueMatches { field, text } => {
                element::find(field, self.after).check(|e| value_matches(e, text))
            }
            AddressMatches { text } => value_matches(address_bar(self.after)?, text),
            Unclear { .. } | All { .. } | Any { .. } => None,
        }
    }
}

fn value_matches(element: &Element, text: &TextMatch) -> Option<bool> {
    if element.password {
        return None;
    }
    Some(text_match::matches(text, element.value.as_deref()?))
}

fn address_bar(screen: &Observation) -> Option<&Element> {
    let mut bars = screen.elements.iter().filter(|e| {
        e.role == Role::Edit
            && fast::visible(e)
            && screen
                .windows
                .get(usize::from(e.window))
                .is_some_and(|w| w.foreground && !w.unreadable)
            && matches!(
                text_match::normalize(&e.name).as_str(),
                "адресная строка" | "address and search bar" | "address bar"
            )
    });
    let bar = bars.next()?;
    if bars.next().is_some() {
        return None;
    }
    // У страницы может быть своё поле с таким же именем.
    let elements: std::collections::HashMap<_, _> =
        screen.elements.iter().map(|e| (e.id, e)).collect();
    if elements.len() != screen.elements.len() {
        return None;
    }
    let mut current = bar;
    for _ in 0..elements.len() {
        let Some(parent) = current.parent else {
            return Some(bar);
        };
        current = elements.get(&parent)?;
        if current.window != bar.window || current.role == Role::Document {
            return None;
        }
    }
    None
}

fn verdict(result: Option<bool>) -> Verdict {
    match result {
        Some(true) => Met,
        Some(false) => NotYet,
        None => Unknown,
    }
}
