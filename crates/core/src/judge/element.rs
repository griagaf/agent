use crate::{
    fast,
    observation::{Element, Observation},
    plan::TargetSpec,
    text_match,
};

pub(super) enum Lookup<'a> {
    Found(&'a Element),
    Missing,
    Unknown,
}

impl Lookup<'_> {
    pub(super) fn present(self) -> Option<bool> {
        match self {
            Self::Found(_) => Some(true),
            Self::Missing => Some(false),
            Self::Unknown => None,
        }
    }

    pub(super) fn check(self, test: impl FnOnce(&Element) -> Option<bool>) -> Option<bool> {
        match self {
            Self::Found(element) => test(element),
            Self::Missing => Some(false),
            Self::Unknown => None,
        }
    }
}

// Для проверки важны и скрытые, и отключённые элементы. Имя и роль должны совпасть.
pub(super) fn find<'a>(target: &TargetSpec, screen: &'a Observation) -> Lookup<'a> {
    let names = fast::names(target);
    if names.is_empty()
        || screen
            .windows
            .iter()
            .any(|w| w.unreadable && fast::in_scope(&target.scope, w))
    {
        return Lookup::Unknown;
    }
    let location = fast::location_score(target, screen);
    let mut best = None;
    let mut result = Lookup::Missing;
    for element in &screen.elements {
        if !target.roles.is_empty() && !target.roles.contains(&element.role) {
            continue;
        }
        if !names.contains(&text_match::normalize(&element.name)) {
            continue;
        }
        let Some(window) = screen.windows.get(usize::from(element.window)) else {
            return Lookup::Unknown;
        };
        if !fast::in_scope(&target.scope, window) {
            continue;
        }
        let score = Some(location(element, window));
        if score > best {
            result = Lookup::Found(element);
            best = score;
        } else if score == best {
            result = Lookup::Unknown;
        }
    }
    result
}
