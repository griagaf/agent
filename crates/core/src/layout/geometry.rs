use crate::observation::PxRect;

#[derive(Clone, Copy)]
pub(super) struct Bounds {
    pub start: [i64; 2],
    pub end: [i64; 2],
}

impl Bounds {
    pub fn from_rect(rect: PxRect) -> Self {
        Self::with_size(
            [i64::from(rect.x), i64::from(rect.y)],
            [i64::from(rect.w), i64::from(rect.h)],
        )
    }

    pub fn with_size(start: [i64; 2], size: [i64; 2]) -> Self {
        Self {
            start,
            end: [start[0] + size[0], start[1] + size[1]],
        }
    }

    pub fn rect(self) -> Option<PxRect> {
        Some(PxRect {
            x: self.start[0].try_into().ok()?,
            y: self.start[1].try_into().ok()?,
            w: self.extent(0).try_into().ok()?,
            h: self.extent(1).try_into().ok()?,
        })
    }

    pub fn inset(self, margin: i64) -> Self {
        Self {
            start: self.start.map(|coordinate| coordinate + margin),
            end: self.end.map(|coordinate| coordinate - margin),
        }
    }

    pub fn intersection(self, other: Self) -> Self {
        Self {
            start: std::array::from_fn(|axis| self.start[axis].max(other.start[axis])),
            end: std::array::from_fn(|axis| self.end[axis].min(other.end[axis])),
        }
    }

    pub fn fits(self, size: [i64; 2]) -> bool {
        (0..2).all(|axis| size[axis] > 0 && size[axis] <= self.extent(axis))
    }

    pub fn has_area(self) -> bool {
        self.extent(0) > 0 && self.extent(1) > 0
    }

    pub fn area(self) -> u64 {
        // Полосы, вмещающие карточку, ограничены размерами монитора (u32).
        (self.extent(0) as u64) * (self.extent(1) as u64)
    }

    pub fn center(self, axis: usize) -> i64 {
        self.start[axis] + self.extent(axis) / 2
    }

    fn extent(self, axis: usize) -> i64 {
        self.end[axis] - self.start[axis]
    }
}
