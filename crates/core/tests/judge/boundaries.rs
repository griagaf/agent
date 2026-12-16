use super::*;

#[test]
fn a_page_field_cannot_impersonate_the_address_bar() {
    let mut after = screen();
    let condition = AddressMatches {
        text: TextMatch::Exact("example.org".into()),
    };
    let field = &mut after.elements[1];
    field.name = "Address bar".into();
    field.role = Role::Edit;
    field.value = Some("example.org".into());
    after.elements[0].role = Role::Document;
    assert_eq!(judge(&condition, &screen(), &after), Unknown);
    after.elements[0].role = Role::Other;
    after.elements[0].parent = Some(after.elements[1].id);
    assert_eq!(judge(&condition, &screen(), &after), Unknown);
    after.elements[0].parent = Some(mentor_core::observation::ElementRef(42));
    assert_eq!(judge(&condition, &screen(), &after), Unknown);
}

#[test]
fn switching_windows_does_not_prove_a_change_in_the_background_tree() {
    let active = screen();
    let mut background = screen();
    let mut other = background.windows[0].clone();
    other.app = AppId("other.exe".into());
    background.windows[0].foreground = false;
    background.windows.push(other);
    background.elements.pop();
    background.elements[0].window = 1;
    let gone = ElementGone { target: target() };
    let appeared = ElementAppeared { target: target() };
    assert_eq!(judge(&gone, &active, &background), Unknown);
    assert_eq!(judge(&appeared, &background, &active), Unknown);
}
