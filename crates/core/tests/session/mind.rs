use mentor_core::session::mind::{MindFailure, MindReply, MindRole};
use mentor_core::{
    condition::Verdict,
    observation::{ElementRef, PxRect},
    plan::{CardText, PlanDraft},
};

#[test]
fn model_roles() {
    snapshot!(MindRole::Plan, r#""plan""#);
    snapshot!(MindRole::Replan, r#""replan""#);
    snapshot!(MindRole::Pick, r#""pick""#);
    snapshot!(MindRole::Judge, r#""judge""#);
    snapshot!(MindRole::Look, r#""look""#);
    snapshot!(MindRole::Rephrase, r#""rephrase""#);
    snapshot!(MindRole::Understand, r#""understand""#);
}

#[test]
fn model_failures() {
    snapshot!(MindFailure::Auth, r#""auth""#);
    snapshot!(MindFailure::Quota, r#""quota""#);
    snapshot!(MindFailure::Unreachable, r#""unreachable""#);
    snapshot!(MindFailure::Busy, r#""busy""#);
    snapshot!(MindFailure::Network, r#""network""#);
    snapshot!(MindFailure::Timeout, r#""timeout""#);
    snapshot!(MindFailure::BadOutput, r#""bad_output""#);
}

#[test]
fn model_replies() {
    snapshot!(
        MindReply::Replanned {
            draft: PlanDraft {
                task_title: "Загрузки".into(),
                steps: vec![]
            }
        },
        r#"{"type":"replanned","draft":{"task_title":"Загрузки","steps":[]}}"#
    );
    snapshot!(
        MindReply::Picked {
            element: Some(ElementRef(3))
        },
        r#"{"type":"picked","element":3}"#
    );
    snapshot!(
        MindReply::Judged {
            verdict: Verdict::Met
        },
        r#"{"type":"judged","verdict":"met"}"#
    );
    snapshot!(
        MindReply::Located {
            rect: Some(PxRect {
                x: -12,
                y: 57,
                w: 40,
                h: 20
            })
        },
        r#"{"type":"located","rect":{"x":-12,"y":57,"w":40,"h":20}}"#
    );
    snapshot!(
        MindReply::Rephrased {
            card: CardText {
                title: "Откройте папку".into(),
                body: "Два щелчка".into()
            }
        },
        r#"{"type":"rephrased","card":{"title":"Откройте папку","body":"Два щелчка"}}"#
    );
    snapshot!(
        MindReply::Understood {
            explanation: "Нет папки".into()
        },
        r#"{"type":"understood","explanation":"Нет папки"}"#
    );
}
