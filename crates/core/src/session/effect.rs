//! Поручения ядра движку.

use serde::{Deserialize, Serialize};

use crate::observation::Epoch;
use crate::outcome::Outcome;
use crate::session::mind::MindRole;
use crate::session::state::Progress;
use crate::session::{RequestId, TimerId};

/// Действие, которое выполняет движок или его адаптер.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Effect {
    /// Получить наблюдение экрана.
    Observe {
        /// Номер запроса для ответа и отмены.
        request_id: RequestId,
    },
    /// Снять изображение экрана для модели.
    CaptureScreen {
        /// Номер запроса для ответа и отмены.
        request_id: RequestId,
        /// Поколение экрана, для которого нужен снимок.
        epoch: Epoch,
    },
    /// Включить или выключить наблюдение за вводом.
    WatchInput {
        /// Нужно ли наблюдать за вводом.
        enabled: bool,
    },
    /// Запросить модель в заданной роли.
    AskMind {
        /// Номер запроса для ответа и отмены.
        request_id: RequestId,
        /// Снимок, на котором основан запрос.
        epoch: Epoch,
        /// Роль модели.
        role: MindRole,
    },
    /// Отменить выполняемый запрос.
    Cancel {
        /// Номер отменяемого запроса.
        request_id: RequestId,
    },
    /// Запустить таймер с относительной задержкой.
    SetTimer {
        /// Номер таймера.
        timer_id: TimerId,
        /// Задержка в миллисекундах.
        after_ms: u64,
    },
    /// Снять таймер.
    CancelTimer {
        /// Номер таймера.
        timer_id: TimerId,
    },
    /// Опубликовать представление нового состояния для окон.
    Show,
    /// Сохранить прогресс в журнале.
    Journal {
        /// Принятый план и позиция в нём.
        progress: Progress,
        /// Исход действия, если переход завершил его проверку.
        outcome: Option<Outcome>,
    },
}
