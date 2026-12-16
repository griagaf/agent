use super::*;

#[test]
fn presence_is_independent_of_visibility_and_enabled_state() {
    let mut before = screen();
    before.elements.pop();
    let mut after = screen();
    let appeared = ElementAppeared { target: target() };
    let gone = ElementGone { target: target() };
    assert_eq!(judge(&appeared, &before, &after), Met);
    assert_eq!(judge(&gone, &after, &before), Met);
    after.elements[1].enabled = false;
    after.elements[1].offscreen = true;
    assert_eq!(judge(&gone, &screen(), &after), NotYet);
    assert_eq!(judge(&appeared, &after, &screen()), NotYet);
    before.windows[0].unreadable = true;
    assert_eq!(judge(&gone, &after, &before), Unknown);
    assert_eq!(judge(&appeared, &before, &after), Unknown);
}

#[test]
fn flags_belong_to_the_matching_element_after_the_action() {
    let mut after = screen();
    after.elements[1].focused = true;
    after.elements[1].selected = true;
    after.elements[1].toggled = Some(false);
    for condition in [
        FocusIn { target: target() },
        Selected { target: target() },
        Visible { target: target() },
        Toggled {
            target: target(),
            on: false,
        },
    ] {
        assert_eq!(judge(&condition, &screen(), &after), Met);
        let mut other = after.clone();
        other.elements[1].role = Role::Link;
        assert_eq!(judge(&condition, &after, &other), NotYet);
    }
    let toggle = Toggled {
        target: target(),
        on: true,
    };
    assert_eq!(judge(&toggle, &screen(), &after), NotYet);
    assert_eq!(judge(&toggle, &after, &screen()), Unknown);
    after.elements[1].offscreen = true;
    assert_eq!(
        judge(&Visible { target: target() }, &screen(), &after),
        NotYet
    );
}

#[test]
fn ambiguous_or_invalid_targets_do_not_confirm_selection() {
    let mut after = screen();
    after.elements[1].selected = true;
    let condition = Selected { target: target() };
    after.elements.push(after.elements[1].clone());
    assert_eq!(judge(&condition, &screen(), &after), Unknown);
    after.elements.pop();
    after.elements[1].window = 42;
    assert_ne!(judge(&condition, &screen(), &after), Met);
}

#[test]
fn values_are_normalized_and_passwords_are_never_matched() {
    let mut after = screen();
    let condition = ValueMatches {
        field: target(),
        text: TextMatch::Exact("счёт".into()),
    };
    assert_eq!(judge(&condition, &screen(), &after), Unknown);
    after.elements[1].value = Some(" СЧЕТ ".into());
    assert_eq!(judge(&condition, &screen(), &after), Met);
    after.elements[1].password = true;
    assert_eq!(judge(&condition, &screen(), &after), Unknown);
}

#[test]
fn address_is_read_only_from_the_foreground_address_bar() {
    let mut after = screen();
    let condition = AddressMatches {
        text: TextMatch::StartsWith("https://example".into()),
    };
    after.elements[1].role = Role::Edit;
    after.elements[1].value = Some("https://example.org".into());
    assert_ne!(judge(&condition, &screen(), &after), Met);
    for name in ["Адресная строка", "Address and search bar"] {
        after.elements[1].name = name.into();
        assert_eq!(judge(&condition, &screen(), &after), Met);
    }
    after.windows[0].foreground = false;
    assert_ne!(judge(&condition, &screen(), &after), Met);
}
