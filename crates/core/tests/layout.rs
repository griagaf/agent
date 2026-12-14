//! Проверки размещения подсказок и границ монитора.

use mentor_core::layout::{Point, Size, place};
use mentor_core::observation::PxRect;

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
