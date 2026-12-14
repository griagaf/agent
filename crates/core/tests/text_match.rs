//! Нормализация и сравнение текста по условиям.

use mentor_core::condition::TextMatch::{AnyOf, Contains, Exact, StartsWith};
use mentor_core::text_match::{matches, normalize};
use proptest::prelude::*;

#[test]
fn normalizes_case_spaces_and_quotes() {
    let cases = [
        ("ЁЛКА ÉLÉMENT", "елка élément"),
        ("\tМоя\u{a0}  \nпапка\r ", "моя папка"),
        ("\u{a0} \n\t", ""),
        ("", ""),
        ("«Моя папка»!", "\"моя папка\"!"),
        ("\"Моя папка\"!", "\"моя папка\"!"),
    ];

    for (text, expected) in cases {
        assert_eq!(normalize(text), expected, "{text:?}");
    }
}

#[test]
fn applies_each_rule_to_normalized_text() {
    let cases = [
        (Exact("елка".into()), " ЁЛКА ", true),
        (Exact("елка".into()), "моя ёлка", false),
        (Contains("МОЯ\u{a0}ЁЛКА".into()), "Тут моя ёлка", true),
        (Contains("береза".into()), "Тут моя ёлка", false),
        (StartsWith("МОЯ ЁЛКА".into()), "Моя\u{a0}ёлка здесь", true),
        (StartsWith("МОЯ ЁЛКА".into()), "Тут моя ёлка", false),
        (AnyOf(vec!["бук".into(), "Елка".into()]), " ёлка", true),
        (AnyOf(vec!["ёл".into()]), "ёлка", false),
        (AnyOf(vec![]), "", false),
        (Contains(" \t".into()), "ёлка", true),
        (StartsWith("\u{a0}".into()), "ёлка", true),
        (Exact(" ".into()), "", true),
        (Exact(" ".into()), "ёлка", false),
    ];

    for (rule, text, expected) in cases {
        assert_eq!(matches(&rule, text), expected, "{rule:?}, {text:?}");
    }
}

proptest! {
    #[test]
    fn normalization_is_idempotent(text in any::<String>()) {
        let normalized = normalize(&text);

        prop_assert_eq!(normalize(&normalized), normalized);
    }

    #[test]
    fn text_contains_itself(text in any::<String>()) {
        prop_assert!(matches(&Contains(text.clone()), &text));
    }
}
