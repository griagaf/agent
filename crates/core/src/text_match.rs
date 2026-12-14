//! Нормализация и сравнение текста по условиям.

use crate::condition::TextMatch;

/// Приводит текст к нижнему регистру, заменяет «ё» на «е», а «» на прямые кавычки.
/// Удаляет пробелы по краям и сводит группы пробельных символов к одному пробелу.
pub fn normalize(text: &str) -> String {
    let mut normalized = String::new();
    for word in text.split_whitespace() {
        if !normalized.is_empty() {
            normalized.push(' ');
        }
        normalized.extend(word.chars().flat_map(char::to_lowercase).map(
            |character| match character {
                'ё' => 'е',
                '«' | '»' => '"',
                other => other,
            },
        ));
    }
    normalized
}

/// Сравнивает нормализованный текст с нормализованным правилом.
/// Пустой шаблон подходит для любого текста в Contains и StartsWith.
pub fn matches(rule: &TextMatch, text: &str) -> bool {
    let text = normalize(text);
    match rule {
        TextMatch::Exact(value) => text == normalize(value),
        TextMatch::Contains(value) => text.contains(&normalize(value)),
        TextMatch::StartsWith(value) => text.starts_with(&normalize(value)),
        TextMatch::AnyOf(values) => values.iter().any(|value| text == normalize(value)),
    }
}
