//! Данные автомата сессии и его обмена с движком.

use serde::{Deserialize, Serialize};

pub mod effect;
pub mod event;
pub mod mind;
pub mod policy;
pub mod state;

/// Номер запроса к адаптеру. Связывает поручение, ответ и отмену.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RequestId(pub u64);

/// Номер таймера. Связывает постановку, отмену и срабатывание.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TimerId(pub u64);
