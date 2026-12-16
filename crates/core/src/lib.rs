//! Ядро агента: типы задачи и шага, автомат сессии, поиск цели на экране,
//! проверка условий и тексты подсказок.
//!
//! Ядро не зависит от асинхронной среды, сети, ОС, Tauri и системных часов:
//! оно получает события и возвращает новое состояние и список поручений.
//! Поэтому пакет собирается и тестируется на любой системе.

#![forbid(unsafe_code)]

pub mod condition;
pub mod text_match;

pub mod fast;
pub mod grounding;
pub mod judge;
pub mod layout;
pub mod observation;
pub mod outcome;
pub mod plan;
pub mod session;
pub mod texts;
pub mod view;
