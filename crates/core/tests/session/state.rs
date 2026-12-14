use mentor_core::session::{
    RequestId,
    state::{Progress, Session, WaitReason},
};
use mentor_core::{
    observation::Epoch,
    plan::{Plan, StepId},
};

#[test]
fn session_serialization() {
    let progress = Progress {
        plan: Plan {
            version: 1,
            task_title: "Загрузки".into(),
            steps: vec![mentor_core::plan::PlanStep {
                id: StepId(3),
                title: "Открыть папку".into(),
                actions: vec![],
            }],
        },
        step: StepId(3),
        action_index: 0,
    };
    snapshot!(Session::Idle, r#"{"type":"idle"}"#);
    snapshot!(
        Session::Planning {
            task: "Открыть загрузки".into(),
            request_id: RequestId(7),
            epoch: Epoch(2)
        },
        r#"{"type":"planning","task":"Открыть загрузки","request_id":7,"epoch":2}"#
    );
    snapshot!(
        Session::Guiding {
            progress: progress.clone()
        },
        r#"{"type":"guiding","progress":{"plan":{"version":1,"task_title":"Загрузки","steps":[{"id":3,"title":"Открыть папку","actions":[]}]},"step":3,"action_index":0}}"#
    );
    snapshot!(
        Session::Waiting {
            reason: WaitReason::Offline,
            progress: Some(progress)
        },
        r#"{"type":"waiting","reason":"offline","progress":{"plan":{"version":1,"task_title":"Загрузки","steps":[{"id":3,"title":"Открыть папку","actions":[]}]},"step":3,"action_index":0}}"#
    );
    snapshot!(
        Session::Waiting {
            reason: WaitReason::Sleeping,
            progress: None
        },
        r#"{"type":"waiting","reason":"sleeping","progress":null}"#
    );
    snapshot!(
        Session::Waiting {
            reason: WaitReason::ModelBusy,
            progress: None
        },
        r#"{"type":"waiting","reason":"model_busy","progress":null}"#
    );
    snapshot!(Session::Finished, r#"{"type":"finished"}"#);
}
