//! Шаблоны подсказок и проверка тона.

use mentor_core::texts::{
    SLIP, STEP_SUCCEEDED, TASK_DONE, TextKind, ToneError, WAITING_FOR_PLAN, WAITING_FOR_REPLY,
    check_tone,
};

#[test]
fn templates_match_scenes_and_pass_tone_check() {
    for (template, expected) in [
        (STEP_SUCCEEDED, "Получилось"),
        (TASK_DONE, "Готово"),
        (SLIP, "Ничего страшного"),
        (WAITING_FOR_PLAN, "Составляю план"),
        (WAITING_FOR_REPLY, "Ещё немного"),
    ] {
        assert_eq!(template, expected);
        assert_eq!(check_tone(template, TextKind::Message), Ok(()));
    }
}

#[test]
fn rejects_exclamation_mark_in_message() {
    assert_eq!(
        check_tone("Готово!", TextKind::Message),
        Err(ToneError::ExclamationMark)
    );
}

#[test]
fn rejects_each_forbidden_phrase_at_word_boundaries() {
    for (text, phrase) in [
        ("Это «ОШИБКА».", "ошибка"),
        ("Сделано НЕПРАВИЛЬНО.", "неправильно"),
        ("Открылась другая папка.", "другая"),
        ("Открылась НЕ\u{a0}ТА папка.", "не та"),
    ] {
        assert_eq!(
            check_tone(text, TextKind::Message),
            Err(ToneError::ForbiddenPhrase(phrase))
        );
    }
}

#[test]
fn accepts_neutral_text_and_does_not_match_word_fragments() {
    for text in [
        "Открылись «Изображения», такое бывает.",
        "Не таблица",
        "неправильность",
        "",
    ] {
        assert_eq!(check_tone(text, TextKind::Message), Ok(()));
    }
}

#[test]
fn accepts_step_titles_starting_with_a_listed_verb() {
    for title in [
        "  Нажмите на «Загрузки»",
        "ЗАКРОЙТЕ окно крестиком",
        "Введите адрес",
        "ЩЁЛКНИТЕ по кнопке",
    ] {
        assert_eq!(check_tone(title, TextKind::StepTitle), Ok(()));
    }
}

#[test]
fn rejects_step_titles_without_an_initial_listed_verb() {
    for title in ["", "  ", "Сначала нажмите", "Нажмите123", "1. Нажмите"]
    {
        assert_eq!(
            check_tone(title, TextKind::StepTitle),
            Err(ToneError::StepTitleMustStartWithVerb)
        );
    }
}

#[test]
fn checks_general_tone_rules_before_the_step_title_verb() {
    for (title, error) in [
        ("Ошибка!", ToneError::ExclamationMark),
        ("Сначала ошибка", ToneError::ForbiddenPhrase("ошибка")),
    ] {
        assert_eq!(check_tone(title, TextKind::StepTitle), Err(error));
    }
}
