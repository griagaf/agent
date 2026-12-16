//! Локальный поиск цели на снимке экрана.

use crate::{
    grounding::{Candidate, GroundedBy, Grounding},
    observation::{Element, Observation, PxRect, WindowInfo},
    plan::{Region, Scope, TargetSpec},
    text_match,
};

/// Ищет сначала точное совпадение, затем единственного лидера по баллам.
#[must_use]
pub fn ground(target: &TargetSpec, observation: &Observation) -> Grounding {
    choose(observation.epoch, rank(target, observation))
}

struct Ranking<'a> {
    exact: Vec<&'a Element>,
    scored: Vec<(u8, &'a Element)>,
}

pub(crate) fn in_scope(scope: &Scope, window: &WindowInfo) -> bool {
    scope.app.as_ref().is_none_or(|app| app == &window.app)
        && scope
            .window
            .as_ref()
            .is_none_or(|rule| text_match::matches(rule, &window.title))
}

pub(crate) fn names(target: &TargetSpec) -> Vec<String> {
    target
        .names
        .iter()
        .map(|name| text_match::normalize(name))
        .filter(|name| !name.is_empty())
        .collect()
}

pub(crate) fn location_score<'a>(
    target: &TargetSpec,
    observation: &'a Observation,
) -> impl Fn(&Element, &WindowInfo) -> u8 + use<'a> {
    let labels = neighbors(target, observation);
    let region = target.region;
    move |element, window| {
        let in_area = region.is_some_and(|region| in_region(region, element.rect, window.rect));
        let near = labels.iter().any(|label| adjacent(element, label));
        u8::from(in_area) + u8::from(near)
    }
}

fn rank<'a>(target: &TargetSpec, observation: &'a Observation) -> Ranking<'a> {
    let names = names(target);
    let location = location_score(target, observation);
    let mut exact = Vec::new();
    let mut scored = Vec::new();
    for element in &observation.elements {
        let Some(window) = observation.windows.get(usize::from(element.window)) else {
            continue;
        };
        if !element.enabled
            || !visible(element)
            || window.unreadable
            || !in_scope(&target.scope, window)
        {
            continue;
        }
        let name = text_match::normalize(&element.name);
        let name_score = if names.contains(&name) {
            4
        } else if names.iter().any(|variant| name.contains(variant)) {
            2
        } else {
            continue;
        };
        let role_matches = target.roles.contains(&element.role);
        if name_score == 4 && (target.roles.is_empty() || role_matches) {
            exact.push(element);
        }
        let score = name_score + 2 * u8::from(role_matches) + location(element, window);
        if score >= 4 {
            scored.push((score, element));
        }
    }
    Ranking { exact, scored }
}

fn choose(epoch: crate::observation::Epoch, ranking: Ranking<'_>) -> Grounding {
    let Ranking { exact, scored } = ranking;
    let found = |element: &Element, by| Grounding::Found {
        element: element.id,
        rect: element.rect,
        by,
        epoch,
    };
    if let [element] = exact.as_slice() {
        return found(element, GroundedBy::ExactMatch);
    }
    let Some(&(best, element)) = scored.iter().max_by_key(|(score, _)| score) else {
        return Grounding::NotFound { epoch };
    };
    let candidates: Vec<_> = scored
        .into_iter()
        .filter(|(score, _)| *score == best)
        .map(|(score, item)| Candidate {
            element: item.id,
            score: f32::from(score),
        })
        .collect();
    if candidates.len() > 1 {
        return Grounding::Ambiguous { candidates, epoch };
    }
    found(element, GroundedBy::Scored)
}

pub(crate) fn visible(element: &Element) -> bool {
    !element.offscreen && element.rect.w > 0 && element.rect.h > 0
}

fn neighbors<'a>(target: &TargetSpec, observation: &'a Observation) -> Vec<&'a Element> {
    let Some(name) = target
        .near
        .as_deref()
        .map(text_match::normalize)
        .filter(|s| !s.is_empty())
    else {
        return Vec::new();
    };
    observation
        .elements
        .iter()
        .filter(|item| visible(item) && text_match::normalize(&item.name) == name)
        .collect()
}

fn adjacent(element: &Element, label: &Element) -> bool {
    if label.window != element.window || label.id == element.id {
        return false;
    }
    let a = element.rect;
    let b = label.rect;
    let gap = i64::from(a.h.min(b.h));
    let right = |r: PxRect| i64::from(r.x) + i64::from(r.w);
    let bottom = |r: PxRect| i64::from(r.y) + i64::from(r.h);
    i64::from(a.x.max(b.x)) <= right(a).min(right(b)) + gap
        && i64::from(a.y.max(b.y)) <= bottom(a).min(bottom(b)) + gap
}

fn in_region(region: Region, element: PxRect, window: PxRect) -> bool {
    let center_x = f64::from(element.x) + f64::from(element.w) / 2.0;
    let center_y = f64::from(element.y) + f64::from(element.h) / 2.0;
    let x = (center_x - f64::from(window.x)) / f64::from(window.w);
    let y = (center_y - f64::from(window.y)) / f64::from(window.h);
    if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
        return false;
    }
    let left = x < 1.0 / 3.0;
    let right = x >= 2.0 / 3.0;
    let top = y < 1.0 / 3.0;
    let bottom = y >= 2.0 / 3.0;
    match region {
        Region::Top => top,
        Region::Bottom => bottom,
        Region::Left => left,
        Region::Right => right,
        Region::Center => !(left || right || top || bottom),
        Region::TopLeft => top && left,
        Region::TopRight => top && right,
        Region::BottomLeft => bottom && left,
        Region::BottomRight => bottom && right,
    }
}

#[cfg(test)]
mod tests;
