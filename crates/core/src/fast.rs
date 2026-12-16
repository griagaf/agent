//! Локальный поиск цели на снимке экрана.

use crate::{
    condition::TextMatch,
    grounding::{Candidate, GroundedBy, Grounding},
    observation::{Element, Observation, PxRect},
    plan::{Region, TargetSpec},
};

/// Ищет сначала точное совпадение, затем единственного лидера по баллам.
#[must_use]
pub fn ground(target: &TargetSpec, observation: &Observation) -> Grounding {
    let epoch = observation.epoch;
    let names: Vec<_> = target
        .names
        .iter()
        .map(|name| name.trim().to_lowercase())
        .filter(|name| !name.is_empty())
        .collect();
    let mut exact = Vec::new();
    let mut scored = Vec::new();
    for element in &observation.elements {
        let Some(window) = observation.windows.get(usize::from(element.window)) else {
            continue;
        };
        if !element.enabled
            || element.offscreen
            || window.unreadable
            || element.rect.w == 0
            || element.rect.h == 0
            || target
                .scope
                .app
                .as_ref()
                .is_some_and(|app| app != &window.app)
            || target
                .scope
                .window
                .as_ref()
                .is_some_and(|rule| !matches_title(rule, &window.title))
        {
            continue;
        }
        let name = element.name.trim().to_lowercase();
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
        let region_matches = target
            .region
            .is_some_and(|region| in_region(region, element.rect, window.rect));
        let score = name_score + 2 * u8::from(role_matches) + u8::from(region_matches);
        if score >= 4 {
            scored.push((score, element));
        }
    }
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

fn matches_title(rule: &TextMatch, title: &str) -> bool {
    match rule {
        TextMatch::Exact(value) => title == value,
        TextMatch::Contains(value) => title.contains(value),
        TextMatch::StartsWith(value) => title.starts_with(value),
        TextMatch::AnyOf(values) => values.iter().any(|value| title == value),
    }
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
