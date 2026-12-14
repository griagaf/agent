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

/// Точка в физических пикселях виртуального рабочего стола.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    /// Горизонтальная координата.
    pub x: i32,
    /// Вертикальная координата.
    pub y: i32,
}

impl Point {
    fn from_axes(axes: [i64; 2]) -> Option<Self> {
        Some(Self {
            x: axes[0].try_into().ok()?,
            y: axes[1].try_into().ok()?,
        })
    }
}

/// Геометрия подсказки для видимой цели.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// Карточка шага.
    pub card: PxRect,
    /// План, если для него нашёлся свободный угол.
    pub plan: Option<PxRect>,
    /// Начало стрелки на карточке и конец на видимой границе цели.
    pub arrow: [Point; 2],
}

/// Размещает карточку на стороне с наибольшей свободной площадью.
///
/// Если запрошен план, проверяет углы монитора сверху справа, сверху слева,
/// снизу справа и снизу слева. План помещается в первый свободный угол.
///
/// При равной площади приоритет у правой, нижней, левой, верхней стороны.
/// Возвращает `None`, если цель невидима, размеры недопустимы или карточка
/// не помещается с зазорами по краю монитора и вокруг цели.
pub fn place(monitor: PxRect, target: PxRect, card: Size, plan: Option<Size>) -> Option<Layout> {
    let monitor = Bounds::from_rect(monitor);
    if monitor
        .end
        .into_iter()
        .any(|edge| edge > i64::from(i32::MAX))
    {
        return None;
    }

    let target = monitor.intersection(Bounds::from_rect(target));
    if !target.has_area() {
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
    let card = side.place_card(strip, card_size, target);
    Some(Layout {
        card: card.rect()?,
        plan: plan.and_then(|size| place_plan(working_area, size, protected_target, card)),
        arrow: side.arrow(card, target)?,
    })
}

fn place_plan(area: Bounds, size: Size, target: Bounds, card: Bounds) -> Option<PxRect> {
    let size = size.axes();
    if !area.fits(size) {
        return None;
    }

    let [left, top] = area.start;
    let [right, bottom] = std::array::from_fn(|axis| area.end[axis] - size[axis]);
    [[right, top], [left, top], [right, bottom], [left, bottom]]
        .into_iter()
        .map(|origin| Bounds::with_size(origin, size))
        .find(|plan| !plan.intersection(target).has_area() && !plan.intersection(card).has_area())
        .and_then(Bounds::rect)
}

#[derive(Clone, Copy)]
enum Side {
    Right,
    Below,
    Left,
    Above,
}

impl Side {
    fn arrow(self, card: Bounds, target: Bounds) -> Option<[Point; 2]> {
        let axis = self.axis();
        let across = 1 - axis;
        let mut from = card.start;
        let mut to = target.start;
        if self.precedes_target() {
            from[axis] = card.end[axis];
        } else {
            to[axis] = target.end[axis];
        }
        to[across] = target.center(across);
        from[across] = to[across].clamp(card.start[across], card.end[across]);
        Some([Point::from_axes(from)?, Point::from_axes(to)?])
    }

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
