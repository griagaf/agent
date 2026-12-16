use super::*;

#[test]
fn empty_trees_cannot_prove_a_transition() {
    let condition = ElementAppeared { target: target() };
    let mut empty = screen();
    empty.quality = TreeQuality::Empty;
    assert_eq!(judge(&condition, &empty, &screen()), Unknown);
    empty.quality = TreeQuality::Good;
    empty.elements.clear();
    assert_eq!(judge(&condition, &empty, &screen()), Unknown);
    assert_eq!(
        judge(&ElementGone { target: target() }, &screen(), &empty),
        Unknown
    );
    assert_eq!(
        judge(
            &WindowClosed {
                title: TextMatch::Contains("Окно".into())
            },
            &screen(),
            &empty
        ),
        Unknown
    );
}

#[test]
fn answer_is_known_only_from_an_explicit_choice() {
    let screen = screen();
    assert_eq!(judge(&Answered, &screen, &screen), Unknown);
    let context = Judge {
        before: &screen,
        after: &screen,
        answer: Some(0),
    };
    assert_eq!(context.check(&All { of: vec![Answered] }), Met);
}

#[test]
fn nested_groups_propagate_only_undecided_unknowns() {
    let screen = screen();
    let check = |condition| judge(&condition, &screen, &screen);
    let yes = Visible { target: target() };
    let no = Selected { target: target() };
    let unknown = Unclear {
        hint: "Проверить".into(),
    };
    assert_eq!(check(unknown.clone()), Unknown);
    assert_eq!(check(All { of: vec![] }), Unknown);
    assert_eq!(check(Any { of: vec![] }), Unknown);
    assert_eq!(
        check(All {
            of: vec![yes.clone(), unknown.clone()]
        }),
        Unknown
    );
    assert_eq!(
        check(Any {
            of: vec![no.clone(), unknown.clone()]
        }),
        Unknown
    );
    let any = Any {
        of: vec![unknown.clone(), yes.clone()],
    };
    let all = All {
        of: vec![unknown, no.clone()],
    };
    assert_eq!(check(All { of: vec![any, yes] }), Met);
    assert_eq!(check(Any { of: vec![all, no] }), NotYet);
}

#[test]
fn deep_groups_do_not_exhaust_the_call_stack() {
    let mut condition = Visible { target: target() };
    for _ in 0..4096 {
        condition = All {
            of: vec![condition],
        };
    }
    assert_eq!(judge(&condition, &screen(), &screen()), Met);
    while let All { mut of } = condition {
        condition = of.pop().unwrap();
    }
}
