use mentor_core::{
    condition::Condition,
    plan::{Action, ActionKind, CardText, Certainty, Plan, PlanStep, StepId, TextToType},
    session::state::Progress,
    view::{StepContext, View},
};

fn progress() -> Progress {
    let steps = ["Отметить хлеб", "Добавить молоко", "Нажать «Готово»"]
        .into_iter()
        .zip(10..)
        .map(|(title, id)| PlanStep {
            id: StepId(id),
            title: title.into(),
            actions: vec![],
        })
        .collect();
    Progress {
        plan: Plan {
            version: 1,
            task_title: "Список покупок".into(),
            steps,
        },
        step: StepId(10),
        action_index: 0,
    }
}

fn action() -> Action {
    Action {
        target: None,
        kind: ActionKind::Click,
        success: Condition::Unclear {
            hint: "Хлеб отмечен".into(),
        },
        card: CardText {
            title: "Нажмите на клетку".into(),
            body: "Она {где}.".into(),
        },
        certainty: Certainty::Exact,
    }
}

#[test]
fn missing_position_has_no_card() {
    let mut current = progress();
    let context = StepContext::default();
    assert!(View::step(2, &current, context).is_none());
    current.plan.steps[0].actions.push(action());
    current.action_index = 1;
    assert!(View::step(2, &current, context).is_none());
    current.action_index = 0;
    current.step = StepId(99);
    assert!(View::step(2, &current, context).is_none());
    current.plan.steps.clear();
    assert!(View::step(2, &current, context).is_none());
}

#[test]
fn current_action_without_highlight_keeps_plan_and_buttons() {
    let mut current = progress();
    current.step = StepId(11);
    current.action_index = 1;
    let mut entry = action();
    entry.kind = ActionKind::TypeText {
        text: TextToType::Exact("Молоко".into()),
    };
    entry.card.title = "Введите «Молоко»".into();
    entry.card.body = "В пустой строке.".into();
    current.plan.steps[1].actions = vec![action(), entry];
    super::snapshot(
        "entry.json",
        View::step(5, &current, StepContext::default()).unwrap(),
    );
}
