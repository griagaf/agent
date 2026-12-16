//! Версия представления назначается при публикации и не зависит от версии плана.

use serde::Serialize;

use crate::{
    layout::Layout,
    observation::PxRect,
    plan::{CardText, StepId},
    session::{event::CardButton, state::Progress},
    texts,
};

/// Снимок для всех окон, включая только что открывшиеся.
#[derive(Debug, Clone, Serialize)]
pub struct View {
    /// Номер публикации в пределах сессии.
    pub version: u32,
    scene: Scene,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Scene {
    Step(Step),
    Waiting { title: &'static str },
    Succeeded { title: &'static str },
    Failure { title: &'static str },
    Done { title: &'static str },
}

impl View {
    /// Ожидание плана.
    pub fn waiting(version: u32) -> Self {
        Self {
            version,
            scene: Scene::Waiting {
                title: texts::WAITING_FOR_PLAN,
            },
        }
    }

    /// Подтверждение выполненного действия.
    pub fn succeeded(version: u32) -> Self {
        Self {
            version,
            scene: Scene::Succeeded {
                title: texts::STEP_SUCCEEDED,
            },
        }
    }

    /// Приостановка помощи до восстановления связи.
    pub fn offline(version: u32) -> Self {
        Self {
            version,
            scene: Scene::Failure {
                title: "Нет связи"
            },
        }
    }

    /// Завершение задачи.
    pub fn done(version: u32) -> Self {
        Self {
            version,
            scene: Scene::Done {
                title: texts::TASK_DONE,
            },
        }
    }

    /// Возвращает None, если пункта или действия больше нет в плане.
    pub fn step(version: u32, progress: &Progress, context: StepContext<'_>) -> Option<Self> {
        let steps = &progress.plan.steps;
        let current = steps.iter().find(|step| step.id == progress.step)?;
        let action = current.actions.get(progress.action_index as usize)?;
        let card = CardText {
            title: action.card.title.clone(),
            body: action.card.body.replace("{где}", context.location),
        };
        let plan = steps
            .iter()
            .map(|step| Row {
                id: step.id,
                title: step.title.clone(),
            })
            .collect();
        let scene = Scene::Step(Step {
            card,
            buttons: BUTTONS,
            task_title: progress.plan.task_title.clone(),
            plan,
            current: current.id,
            highlight: context.highlight,
        });
        Some(Self { version, scene })
    }
}

#[derive(Debug, Clone, Serialize)]
struct Step {
    card: CardText,
    buttons: [Button; 2],
    task_title: String,
    plan: Vec<Row>,
    current: StepId,
    highlight: Option<Highlight>,
}

#[derive(Debug, Clone, Serialize)]
struct Row {
    id: StepId,
    title: String,
}

#[derive(Debug, Clone, Serialize)]
struct Button {
    id: CardButton,
    label: &'static str,
}

const BUTTONS: [Button; 2] = [
    Button {
        id: CardButton::Stuck,
        label: "Не получается",
    },
    Button {
        id: CardButton::Rephrase,
        label: "Объяснить иначе",
    },
];

/// Положение цели на текущем снимке экрана.
#[derive(Debug, Clone, Copy, Default)]
pub struct StepContext<'a> {
    /// Текст для метки «{где}».
    pub location: &'a str,
    /// Отсутствует, например, при подсказке о клавишах.
    pub highlight: Option<Highlight>,
}

/// Координаты окон и указателя в физических пикселях.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Highlight {
    target: PxRect,
    card: PxRect,
    plan: Option<PxRect>,
    arrow: [[i32; 2]; 2],
}

impl Highlight {
    /// Сохраняет расчёт раскладки для указанной цели.
    pub fn new(target: PxRect, layout: Layout) -> Self {
        Self {
            target,
            card: layout.card,
            plan: layout.plan,
            arrow: layout.arrow.map(|point| [point.x, point.y]),
        }
    }
}
