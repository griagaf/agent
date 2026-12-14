//! Снимки JSON-контрактов сессии.

use std::fmt::Debug;

use serde::{Serialize, de::DeserializeOwned};

fn assert_roundtrip<T: Debug + PartialEq + DeserializeOwned + Serialize>(value: &T) -> String {
    let json = serde_json::to_string(value).unwrap();
    let decoded: T = serde_json::from_str(&json).unwrap();
    assert_eq!(&decoded, value);
    json
}

macro_rules! snapshot {
    ($value:expr, $expected:literal) => {
        insta::assert_snapshot!(crate::assert_roundtrip(&$value), @$expected);
    };
}

mod effect;
mod event;
mod event_external;
mod mind;
mod state;
