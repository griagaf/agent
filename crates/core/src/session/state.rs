//! Состояние сессии помощи.

use serde::{Deserialize, Serialize};

use crate::observation::Epoch;
use crate::plan::{Plan, StepId};
use crate::session::RequestId;

/// Текущая фаза сессии и данные, необходимые в этой фазе.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Session {
    /// Человек ещё не начал задачу.
    Idle,
    /// Запрос принят, модель составляет план.
    Planning {
        /// Запрос человека.
        task: String,
        /// Ожидаемый запрос к модели.
        request_id: RequestId,
        /// Снимок, на котором основан запрос.
        epoch: Epoch,
    },
    /// Человек выполняет действия по плану.
    Guiding {
        /// Текущий пункт плана и действие.
        progress: Progress,
    },
    /// Помощь приостановлена.
    Waiting {
        /// Причина ожидания.
        reason: WaitReason,
        /// Данные для продолжения, если ожидание прервало задачу.
        resume: Option<SuspendedActivity>,
    },
    /// Задача выполнена.
    Finished,
}

/// Данные прерванной задачи для возобновления помощи.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SuspendedActivity {
    /// План ещё не принят.
    Planning {
        /// Исходный запрос для повторного планирования.
        task: String,
    },
    /// План уже принят.
    Guiding {
        /// Позиция для продолжения помощи.
        progress: Progress,
    },
}

/// Позиция человека в принятом плане.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    /// Принятый план.
    pub plan: Plan,
    /// Номер текущего пункта.
    pub step: StepId,
    /// Индекс действия в пункте, начиная с нуля.
    pub action_index: u32,
}

/// Причина приостановки помощи.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaitReason {
    /// Связь пропала.
    Offline,
    /// Компьютер перешёл в сон.
    Sleeping,
    /// Сервис модели занят.
    ModelBusy,
}
