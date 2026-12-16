//! Переходы между способами помощи в рамках одного пункта плана.

use mentor_core::outcome::Escalation::{AskHuman, Replan, ShortCall, VisionCall};
use mentor_core::plan::StepId;
use mentor_core::session::policy::StepFailures;

#[test]
fn escalates_after_each_failure_and_stays_with_human() {
    let mut failures = StepFailures::new(StepId(1));
    for level in [ShortCall, VisionCall, Replan] {
        assert_eq!(failures.escalation(), level);
        assert_eq!(failures.message(), None);
        failures.record_failure();
    }
    for _ in 0..=u8::MAX {
        assert_eq!(failures.escalation(), AskHuman);
        assert_eq!(failures.message(), Some("Этот шаг не даётся"));
        failures.record_failure();
    }
}

#[test]
fn only_a_change_of_step_resets_failures() {
    let mut failures = StepFailures::new(StepId(1));
    for _ in 0..3 {
        failures.record_failure();
    }
    failures.enter(StepId(1));
    assert_eq!(failures.escalation(), AskHuman);
    failures.enter(StepId(2));
    assert_eq!(failures.escalation(), ShortCall);
    assert_eq!(failures.message(), None);
    failures.record_failure();
    failures.enter(StepId(1));
    assert_eq!(failures.escalation(), ShortCall);
}
