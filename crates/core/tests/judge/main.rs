//! Проверка условий действия через публичный API ядра.

use mentor_core::{
    condition::{Condition::*, TextMatch, Verdict::*},
    judge::{Judge, judge},
    observation::{AppId, Observation, Role, TreeQuality},
    plan::TargetSpec,
};

mod boundaries;
mod elements;
mod groups;

fn screen() -> Observation {
    let mut screen: Observation = serde_json::from_str(include_str!(
        "../../../../fixtures/observations/chrome-example-toolbar.json"
    ))
    .unwrap();
    screen.windows[0].foreground = true;
    screen.elements.truncate(2);
    screen.elements[1].name = "Ёлка".into();
    screen
}

fn target() -> TargetSpec {
    serde_json::from_str(r#"{"names":["елка"],"roles":["button"]}"#).unwrap()
}

#[test]
fn windows_require_a_transition() {
    let before = screen();
    let mut after = screen();
    after.windows[0].title = "Мой отчёт".into();
    let title = TextMatch::Contains("ОТЧЕТ".into());
    let opened = WindowAppeared {
        title: title.clone(),
    };
    let closed = WindowClosed { title };
    assert_eq!(judge(&opened, &before, &after), Met);
    assert_eq!(judge(&closed, &after, &before), Met);
    for condition in [opened, closed] {
        assert_eq!(judge(&condition, &after, &after), NotYet);
        assert_eq!(judge(&condition, &before, &before), NotYet);
    }
}

#[test]
fn foreground_requires_the_requested_app() {
    let mut after = screen();
    let condition = ForegroundIs {
        app: AppId("chrome.exe".into()),
    };
    assert_eq!(judge(&condition, &screen(), &after), Met);
    after.windows[0].foreground = false;
    assert_eq!(judge(&condition, &screen(), &after), NotYet);
    after.windows[0].foreground = true;
    after.windows[0].app = AppId("other".into());
    assert_eq!(judge(&condition, &screen(), &after), NotYet);
}
