//! События от человека, восприятия, модели и системы.

use serde::{Deserialize, Serialize};

use crate::observation::{Epoch, Observation};
use crate::plan::PlanDraft;
use crate::session::mind::{MindFailure, MindReply};
use crate::session::{RequestId, TimerId};

/// Сообщение, которое движок передаёт в автомат сессии.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// Человек попросил помочь с задачей.
    TaskRequested {
        /// Описание задачи.
        task: String,
    },
    /// Человек нажал кнопку карточки.
    CardButton {
        /// Нажатая кнопка.
        button: CardButton,
    },
    /// Человек выбрал ответ на вопрос.
    AnswerChosen {
        /// Индекс ответа, начиная с нуля.
        option: u32,
    },
    /// Человек попросил остановить помощь.
    StopRequested,
    /// Человек ответил на запрос об остановке.
    StopConfirmed {
        /// Согласие на остановку.
        confirmed: bool,
    },
    /// Человек щёлкнул мышью.
    Clicked {
        /// Координаты `[x, y]` в физических пикселях виртуального рабочего стола.
        at: [i32; 2],
        /// Снимок, актуальный в момент щелчка.
        epoch: Epoch,
    },
    /// Поступил сигнал о нажатии клавиши без данных ввода.
    KeyPressed {
        /// Снимок, актуальный в момент нажатия.
        epoch: Epoch,
    },
    /// Восприятие сообщило, что экран стабилизировался после изменений.
    ScreenSettled {
        /// Поколение экрана после изменений.
        epoch: Epoch,
    },
    /// Адаптер вернул наблюдение.
    Observed {
        /// Запрос, для которого снято наблюдение.
        request_id: RequestId,
        /// Дерево и окна вместе с номером снимка.
        observation: Observation,
    },
    /// Снимок экрана готов и доступен адаптеру модели.
    ScreenCaptured {
        /// Запрос на съёмку.
        request_id: RequestId,
        /// Поколение снятого экрана.
        epoch: Epoch,
    },
    /// Готов первый черновик плана.
    PlanReady {
        /// Запрос к модели.
        request_id: RequestId,
        /// Снимок, на котором основан ответ.
        epoch: Epoch,
        /// Черновик до назначения номеров пунктов.
        draft: PlanDraft,
    },
    /// Получен ответ модели для принятого плана.
    MindReady {
        /// Запрос к модели.
        request_id: RequestId,
        /// Снимок, на котором основан ответ.
        epoch: Epoch,
        /// Данные от модели.
        reply: MindReply,
    },
    /// Запрос к модели завершился сбоем.
    MindFailed {
        /// Запрос к модели.
        request_id: RequestId,
        /// Снимок, на котором основан запрос.
        epoch: Epoch,
        /// Причина сбоя.
        error: MindFailure,
    },
    /// Истекла задержка таймера.
    TimerElapsed {
        /// Сработавший таймер.
        timer_id: TimerId,
    },
    /// Компьютер переходит в сон.
    Sleeping,
    /// Компьютер проснулся.
    WokeUp,
    /// Связь пропала.
    ConnectionLost,
    /// Связь восстановилась.
    ConnectionRestored,
}

/// Кнопка на карточке подсказки.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardButton {
    /// «Не получается».
    Stuck,
    /// «Объяснить иначе».
    Rephrase,
}
