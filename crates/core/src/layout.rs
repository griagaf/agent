//! Раскладка подсказок в физических пикселях монитора.

mod geometry;

use self::geometry::Bounds;
use crate::observation::PxRect;

const EDGE_MARGIN: i64 = 6;
const TARGET_GAP: i64 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Размер окна подсказки в физических пикселях.
pub struct Size {
    /// Ширина окна.
    pub width: u32,
    /// Высота окна.
    pub height: u32,
}

impl Size {
    fn axes(self) -> [i64; 2] {
        [i64::from(self.width), i64::from(self.height)]
    }
}

/// Размещает карточку на стороне с наибольшей свободной площадью.
///
/// При равной площади приоритет у правой, нижней, левой, верхней стороны.
/// Возвращает `None`, если цель невидима, размеры недопустимы или карточка
/// не помещается с зазорами по краю монитора и вокруг цели.
pub fn place(monitor: PxRect, target: PxRect, card: Size) -> Option<PxRect> {
    let monitor = Bounds::from_rect(monitor);
    if monitor
        .end
        .into_iter()
        .any(|edge| edge > i64::from(i32::MAX))
    {
        return None;
    }

    let target = monitor.intersection(Bounds::from_rect(target));
    if !target.fits([1, 1]) {
        return None;
    }
    let working_area = monitor.inset(EDGE_MARGIN);
    let protected_target = target.inset(-TARGET_GAP);
    let card_size = card.axes();

    let (side, strip) = [Side::Above, Side::Left, Side::Below, Side::Right]
        .into_iter()
        .map(|side| (side, side.free_strip(working_area, protected_target)))
        .filter(|(_, strip)| strip.fits(card_size))
        .max_by_key(|(_, strip)| strip.area())?;
    side.place_card(strip, card_size, target).rect()
}

#[derive(Clone, Copy)]
enum Side {
    Right,
    Below,
    Left,
    Above,
}

impl Side {
    fn axis(self) -> usize {
        usize::from(matches!(self, Self::Below | Self::Above))
    }

    fn precedes_target(self) -> bool {
        matches!(self, Self::Left | Self::Above)
    }

    fn free_strip(self, mut area: Bounds, target: Bounds) -> Bounds {
        let axis = self.axis();
        if self.precedes_target() {
            area.end[axis] = area.end[axis].min(target.start[axis]);
        } else {
            area.start[axis] = area.start[axis].max(target.end[axis]);
        }
        area
    }

    fn place_card(self, strip: Bounds, size: [i64; 2], target: Bounds) -> Bounds {
        let axis = self.axis();
        let across = 1 - axis;
        let mut origin = strip.start;
        if self.precedes_target() {
            origin[axis] = strip.end[axis] - size[axis];
        }
        origin[across] = (target.center(across) - size[across] / 2)
            .clamp(strip.start[across], strip.end[across] - size[across]);
        Bounds::with_size(origin, size)
    }
}
