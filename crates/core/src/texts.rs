//! Короткие сообщения интерфейса и правила тона для текстов подсказок.

/// Сообщение об успешном действии.
pub const STEP_SUCCEEDED: &str = "Получилось";
/// Сообщение о завершении задачи.
pub const TASK_DONE: &str = "Готово";
/// Заголовок карточки после промаха.
pub const SLIP: &str = "Ничего страшного";
/// Сообщение во время составления плана.
pub const WAITING_FOR_PLAN: &str = "Составляю план";
/// Сообщение при задержке ответа.
pub const WAITING_FOR_REPLY: &str = "Ещё немного";

const FORBIDDEN_WORDS: &[&str] = &["ошибка", "неправильно", "другая"];
const STEP_VERBS: &[&str] = &[
    "выберите",
    "введите",
    "вставьте",
    "закройте",
    "нажмите",
    "напечатайте",
    "откройте",
    "ответьте",
    "перетащите",
    "прокрутите",
    "создайте",
    "сохраните",
    "скопируйте",
    "щёлкните",
];

/// Назначение текста определяет правила проверки.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextKind {
    /// Сообщение, пояснение или заголовок состояния.
    Message,
    /// Заголовок карточки с действием человека.
    StepTitle,
}

/// Нарушение правил тона подсказки.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToneError {
    /// В тексте есть восклицательный знак.
    ExclamationMark,
    /// В тексте встречается слово или фраза из списка запретов.
    ForbiddenPhrase(&'static str),
    /// Заголовок действия не начинается с глагола из списка.
    StepTitleMustStartWithVerb,
}

/// Проверяет готовую строку подсказки независимо от её источника.
///
/// Общие запреты на восклицательный знак и слова проверяются первыми.
/// Слова сравниваются целиком, без учёта регистра.
pub fn check_tone(text: &str, kind: TextKind) -> Result<(), ToneError> {
    if text.contains('!') {
        return Err(ToneError::ExclamationMark);
    }
    if let Some(phrase) = forbidden_phrase(text) {
        return Err(ToneError::ForbiddenPhrase(phrase));
    }
    if kind == TextKind::StepTitle && !starts_with_step_verb(text) {
        return Err(ToneError::StepTitleMustStartWithVerb);
    }
    Ok(())
}

fn forbidden_phrase(text: &str) -> Option<&'static str> {
    let mut previous_is_ne = false;
    for word in text.split(is_word_boundary).filter(|word| !word.is_empty()) {
        if let Some(phrase) = FORBIDDEN_WORDS
            .iter()
            .find(|phrase| eq_lowercase(word, phrase))
        {
            return Some(phrase);
        }
        if previous_is_ne && eq_lowercase(word, "та") {
            return Some("не та");
        }
        previous_is_ne = eq_lowercase(word, "не");
    }
    None
}

fn starts_with_step_verb(text: &str) -> bool {
    text.trim_start()
        .split(is_word_boundary)
        .next()
        .is_some_and(|word| STEP_VERBS.iter().any(|verb| eq_lowercase(word, verb)))
}

fn is_word_boundary(character: char) -> bool {
    !character.is_alphanumeric()
}

fn eq_lowercase(actual: &str, lowercase: &str) -> bool {
    actual
        .chars()
        .flat_map(char::to_lowercase)
        .eq(lowercase.chars())
}
