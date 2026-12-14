use mentor_core::observation::Epoch;
use mentor_core::plan::PlanDraft;
use mentor_core::session::{
    RequestId, TimerId,
    event::Event,
    mind::{MindFailure, MindReply},
};

#[test]
fn model_events() {
    snapshot!(
        Event::PlanReady {
            request_id: RequestId(7),
            epoch: Epoch(2),
            draft: PlanDraft {
                task_title: "Загрузки".into(),
                steps: vec![]
            }
        },
        r#"{"type":"plan_ready","request_id":7,"epoch":2,"draft":{"task_title":"Загрузки","steps":[]}}"#
    );
    snapshot!(
        Event::MindReady {
            request_id: RequestId(7),
            epoch: Epoch(2),
            reply: MindReply::Understood {
                explanation: "Нет папки".into()
            }
        },
        r#"{"type":"mind_ready","request_id":7,"epoch":2,"reply":{"type":"understood","explanation":"Нет папки"}}"#
    );
    snapshot!(
        Event::MindFailed {
            request_id: RequestId(7),
            epoch: Epoch(2),
            error: MindFailure::Network
        },
        r#"{"type":"mind_failed","request_id":7,"epoch":2,"error":"network"}"#
    );
}

#[test]
fn system_events() {
    snapshot!(
        Event::TimerElapsed {
            timer_id: TimerId(4)
        },
        r#"{"type":"timer_elapsed","timer_id":4}"#
    );
    snapshot!(Event::Sleeping, r#"{"type":"sleeping"}"#);
    snapshot!(Event::WokeUp, r#"{"type":"woke_up"}"#);
    snapshot!(Event::ConnectionLost, r#"{"type":"connection_lost"}"#);
    snapshot!(
        Event::ConnectionRestored,
        r#"{"type":"connection_restored"}"#
    );
}
