use mentor_core::observation::Epoch;
use mentor_core::outcome::Outcome;
use mentor_core::plan::{Plan, StepId};
use mentor_core::session::{RequestId, TimerId, effect::Effect, mind::MindRole, state::Progress};

#[test]
fn effect_serialization() {
    snapshot!(
        Effect::Observe {
            request_id: RequestId(7)
        },
        r#"{"type":"observe","request_id":7}"#
    );
    snapshot!(
        Effect::CaptureScreen {
            request_id: RequestId(7),
            epoch: Epoch(2)
        },
        r#"{"type":"capture_screen","request_id":7,"epoch":2}"#
    );
    snapshot!(
        Effect::WatchInput { enabled: false },
        r#"{"type":"watch_input","enabled":false}"#
    );
    snapshot!(
        Effect::AskMind {
            request_id: RequestId(7),
            epoch: Epoch(2),
            role: MindRole::Plan
        },
        r#"{"type":"ask_mind","request_id":7,"epoch":2,"role":"plan"}"#
    );
    snapshot!(
        Effect::Cancel {
            request_id: RequestId(7)
        },
        r#"{"type":"cancel","request_id":7}"#
    );
    snapshot!(
        Effect::SetTimer {
            timer_id: TimerId(4),
            after_ms: 500
        },
        r#"{"type":"set_timer","timer_id":4,"after_ms":500}"#
    );
    snapshot!(
        Effect::CancelTimer {
            timer_id: TimerId(4)
        },
        r#"{"type":"cancel_timer","timer_id":4}"#
    );
    snapshot!(Effect::Show, r#"{"type":"show"}"#);
}

#[test]
fn journal_carries_progress_and_outcome() {
    snapshot!(
        Effect::Journal {
            progress: Progress {
                plan: Plan {
                    version: 1,
                    task_title: "Загрузки".into(),
                    steps: vec![],
                },
                step: StepId(3),
                action_index: 0,
            },
            outcome: Some(Outcome::Done),
        },
        r#"{"type":"journal","progress":{"plan":{"version":1,"task_title":"Загрузки","steps":[]},"step":3,"action_index":0},"outcome":"done"}"#
    );
}
