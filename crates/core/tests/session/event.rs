use mentor_core::observation::{Epoch, Observation, TreeQuality};
use mentor_core::session::{
    RequestId,
    event::{CardButton, Event},
};

#[test]
fn human_events() {
    snapshot!(
        Event::TaskRequested {
            task: "Открыть загрузки".into()
        },
        r#"{"type":"task_requested","task":"Открыть загрузки"}"#
    );
    snapshot!(
        Event::CardButton {
            button: CardButton::Stuck
        },
        r#"{"type":"card_button","button":"stuck"}"#
    );
    snapshot!(
        Event::CardButton {
            button: CardButton::Rephrase
        },
        r#"{"type":"card_button","button":"rephrase"}"#
    );
    snapshot!(
        Event::AnswerChosen { option: 2 },
        r#"{"type":"answer_chosen","option":2}"#
    );
    snapshot!(Event::StopRequested, r#"{"type":"stop_requested"}"#);
    snapshot!(
        Event::StopConfirmed { confirmed: true },
        r#"{"type":"stop_confirmed","confirmed":true}"#
    );
}

#[test]
fn perception_events() {
    snapshot!(
        Event::Clicked {
            at: [-12, 57],
            epoch: Epoch(2)
        },
        r#"{"type":"clicked","at":[-12,57],"epoch":2}"#
    );
    snapshot!(
        Event::KeyPressed { epoch: Epoch(2) },
        r#"{"type":"key_pressed","epoch":2}"#
    );
    snapshot!(
        Event::ScreenSettled { epoch: Epoch(2) },
        r#"{"type":"screen_settled","epoch":2}"#
    );
    snapshot!(
        Event::Observed {
            request_id: RequestId(7),
            observation: Observation {
                epoch: Epoch(2),
                windows: vec![],
                elements: vec![],
                quality: TreeQuality::Empty
            }
        },
        r#"{"type":"observed","request_id":7,"observation":{"epoch":2,"windows":[],"elements":[],"quality":"empty"}}"#
    );
    snapshot!(
        Event::ScreenCaptured {
            request_id: RequestId(7),
            epoch: Epoch(2)
        },
        r#"{"type":"screen_captured","request_id":7,"epoch":2}"#
    );
}

#[test]
fn rejects_unknown_event_type() {
    assert!(serde_json::from_str::<Event>(r#"{"type":"unknown"}"#).is_err());
}
