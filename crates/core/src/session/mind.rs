//! Роли модели и данные, которые она возвращает в сессию.

use serde::{Deserialize, Serialize};

use crate::condition::Verdict;
use crate::observation::{ElementRef, PxRect};
use crate::plan::{CardText, PlanDraft};

/// Роль, в которой движок обращается к модели.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MindRole {
    /// Составить план.
    Plan,
    /// Перестроить план.
    Replan,
    /// Выбрать цель среди кандидатов.
    Pick,
    /// Проверить выполнение условия.
    Judge,
    /// Найти цель на снимке.
    Look,
    /// Переформулировать подсказку.
    Rephrase,
    /// Понять описание затруднения.
    Understand,
}

/// Ответ модели после составления первого плана.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MindReply {
    /// Модель предложила новый план.
    Replanned {
        /// Черновик плана.
        draft: PlanDraft,
    },
    /// Модель выбрала цель среди элементов наблюдения.
    Picked {
        /// Ссылка на выбранный элемент, если модель его нашла.
        element: Option<ElementRef>,
    },
    /// Модель проверила выполнение условия.
    Judged {
        /// Итог проверки.
        verdict: Verdict,
    },
    /// Модель искала цель на снимке.
    Located {
        /// Прямоугольник цели в физических пикселях, если она найдена.
        rect: Option<PxRect>,
    },
    /// Модель предложила другую формулировку.
    Rephrased {
        /// Новый текст карточки.
        card: CardText,
    },
    /// Модель разобрала описание затруднения.
    Understood {
        /// Как модель поняла затруднение.
        explanation: String,
    },
}

/// Причина, по которой ответ модели не получен.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MindFailure {
    /// Сервис отклонил учётные данные.
    Auth,
    /// Исчерпана квота.
    Quota,
    /// Сервис недоступен.
    Unreachable,
    /// Сервис занят.
    Busy,
    /// Сбой соединения.
    Network,
    /// Превышено время ожидания.
    Timeout,
    /// Ответ не отвечает контракту.
    BadOutput,
}
