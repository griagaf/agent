//! Версия представления назначается при публикации и не зависит от версии плана.

use serde::Serialize;

use crate::texts;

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
}
