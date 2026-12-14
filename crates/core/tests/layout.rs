//! Проверки размещения подсказок и границ монитора.

use mentor_core::layout::{Point, Size, place};
use mentor_core::observation::PxRect;
use proptest::prelude::*;

const MONITOR: PxRect = rect(0, 0, 100, 100);
const CARD: Size = size(20, 14);

const fn rect(x: i32, y: i32, w: u32, h: u32) -> PxRect {
    PxRect { x, y, w, h }
}

const fn size(width: u32, height: u32) -> Size {
    Size { width, height }
}

const fn point(x: i32, y: i32) -> Point {
    Point { x, y }
}

macro_rules! placement {
    ($name:ident, ($x:expr, $y:expr), ($card_x:expr, $card_y:expr),
     ($from_x:expr, $from_y:expr), ($to_x:expr, $to_y:expr)) => {
        #[test]
        fn $name() {
            let layout = place(MONITOR, rect($x, $y, 12, 12), CARD, None).unwrap();

            assert_eq!(layout.card, rect($card_x, $card_y, CARD.width, CARD.height));
            assert_eq!(layout.arrow, [point($from_x, $from_y), point($to_x, $to_y)]);
        }
    };
}

placement!(target_top_left, (12, 12), (30, 11), (30, 18), (24, 18));
placement!(target_top, (44, 12), (40, 30), (50, 30), (50, 24));
placement!(target_top_right, (76, 12), (72, 30), (82, 30), (82, 24));
placement!(target_left, (12, 44), (30, 43), (30, 50), (24, 50));
placement!(target_center, (44, 44), (62, 43), (62, 50), (56, 50));
placement!(target_right, (76, 44), (50, 43), (70, 50), (76, 50));
placement!(target_bottom_left, (12, 76), (30, 75), (30, 82), (24, 82));
placement!(target_bottom, (44, 76), (40, 56), (50, 70), (50, 76));
placement!(target_bottom_right, (76, 76), (50, 75), (70, 82), (76, 82));

#[test]
fn uses_a_smaller_strip_when_the_largest_is_too_narrow() {
    let layout = place(
        rect(0, 0, 150, 100),
        rect(69, 44, 12, 12),
        size(60, 14),
        None,
    )
    .unwrap();

    assert_eq!(layout.card, rect(45, 62, 60, 14));
}

#[test]
fn omits_placement_if_card_cannot_clear_target() {
    assert_eq!(place(MONITOR, rect(12, 12, 76, 76), CARD, None), None);
}

#[test]
fn places_plan_in_top_right_corner_by_default() {
    let layout = place(MONITOR, rect(44, 44, 12, 12), CARD, Some(size(18, 18))).unwrap();

    assert_eq!(layout.plan, Some(rect(76, 6, 18, 18)));
}

#[test]
fn moves_plan_to_next_corner_if_target_blocks_preferred_corner() {
    let layout = place(MONITOR, rect(76, 12, 12, 12), CARD, Some(size(18, 18))).unwrap();

    assert_eq!(layout.plan, Some(rect(6, 6, 18, 18)));
}

#[test]
fn keeps_card_when_plan_is_absent_or_cannot_fit() {
    let target = rect(44, 44, 12, 12);
    for plan in [
        None,
        Some(size(80, 80)),
        Some(size(90, 90)),
        Some(size(0, 18)),
    ] {
        let layout = place(MONITOR, target, CARD, plan).unwrap();

        assert_eq!(layout.plan, None);
        assert_eq!(layout.card, rect(62, 43, 20, 14));
    }
}

#[test]
fn aims_at_the_visible_part_of_target_on_negative_coordinate_monitor() {
    let monitor = rect(-1000, -100, 100, 100);
    let target = rect(-1010, -95, 20, 20);
    let layout = place(monitor, target, CARD, None).unwrap();

    assert_eq!(layout.card, rect(-984, -92, 20, 14));
    assert_eq!(layout.arrow, [point(-984, -85), point(-990, -85)]);
}

#[test]
fn rejects_empty_or_unrepresentable_geometry() {
    let target = rect(44, 44, 12, 12);
    let cases = [
        (rect(0, 0, 0, 100), target, CARD),
        (rect(0, 0, 12, 100), target, CARD),
        (rect(i32::MAX - 3, 0, 4, 50), target, CARD),
        (MONITOR, rect(44, 44, 12, 0), CARD),
        (MONITOR, rect(100, 20, 12, 12), CARD),
        (MONITOR, target, size(20, 0)),
    ];

    for (monitor, target, card) in cases {
        assert_eq!(place(monitor, target, card, None), None);
    }
}

#[test]
fn handles_a_monitor_spanning_the_full_coordinate_range() {
    let monitor = rect(i32::MIN, i32::MIN, u32::MAX, u32::MAX);
    let layout = place(monitor, rect(0, 0, 12, 12), CARD, None).unwrap();

    assert_eq!(layout.card, rect(-26, -1, 20, 14));
}

fn right(rect: PxRect) -> i64 {
    i64::from(rect.x) + i64::from(rect.w)
}

fn bottom(rect: PxRect) -> i64 {
    i64::from(rect.y) + i64::from(rect.h)
}

fn separated(left: PxRect, right_rect: PxRect, gap: i64) -> bool {
    right(left) + gap <= i64::from(right_rect.x)
        || right(right_rect) + gap <= i64::from(left.x)
        || bottom(left) + gap <= i64::from(right_rect.y)
        || bottom(right_rect) + gap <= i64::from(left.y)
}

fn inset_by(panel: PxRect, monitor: PxRect, margin: i64) -> bool {
    i64::from(panel.x) >= i64::from(monitor.x) + margin
        && i64::from(panel.y) >= i64::from(monitor.y) + margin
        && right(panel) + margin <= right(monitor)
        && bottom(panel) + margin <= bottom(monitor)
}

proptest! {
    #[test]
    fn fitting_card_stays_inside_monitor_and_clear_of_target(
        monitor_x in -100_000_i32..100_000,
        monitor_y in -100_000_i32..100_000,
        width in 128_i32..4096,
        height in 128_i32..4096,
        target_column in 0_i32..3,
        target_row in 0_i32..3,
        target_size in 1_u32..24,
        panel_size in 1_u32..25,
    ) {
        let monitor = rect(monitor_x, monitor_y, width as u32, height as u32);
        let target = rect(
            monitor_x + target_column * (width - 24) / 2,
            monitor_y + target_row * (height - 24) / 2,
            target_size,
            target_size,
        );
        let card = size(panel_size, panel_size + 1);
        let layout = place(monitor, target, card, Some(size(24, 26))).unwrap();

        prop_assert_eq!((layout.card.w, layout.card.h), (card.width, card.height));
        prop_assert!(inset_by(layout.card, monitor, 6));
        prop_assert!(separated(layout.card, target, 6));
        if let Some(plan) = layout.plan {
            prop_assert!(inset_by(plan, monitor, 6));
            prop_assert!(separated(plan, layout.card, 0));
            prop_assert!(separated(plan, target, 6));
        }
    }
}
