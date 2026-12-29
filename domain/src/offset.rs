use crate::{Axis, Direction};

#[derive(Eq, PartialEq, Ord, PartialOrd, Copy, Clone, Hash, Debug)]
pub struct Offset {
    pub horizontal: i16,
    pub vertical: i16,
}

impl Offset {
    pub fn reflect(self, axis: Axis) -> Option<Self> {
        Some(match axis {
            Axis::Horizontal => Self {
                horizontal: self.horizontal.checked_neg()?,
                vertical: self.vertical,
            },
            Axis::Vertical => Self {
                horizontal: self.horizontal,
                vertical: self.vertical.checked_neg()?,
            },
        })
    }

    pub fn rotate(self, direction: Direction) -> Option<Self> {
        Some(match direction {
            Direction::North => self,
            Direction::East => Self {
                horizontal: self.vertical,
                vertical: self.horizontal.checked_neg()?,
            },
            Direction::South => Self {
                horizontal: self.horizontal.checked_neg()?,
                vertical: self.vertical.checked_neg()?,
            },
            Direction::West => Self {
                horizontal: self.vertical.checked_neg()?,
                vertical: self.horizontal,
            },
        })
    }

    pub fn scale(self, scale: i16) -> Option<Self> {
        Some(Self {
            horizontal: self.horizontal.checked_mul(scale)?,
            vertical: self.vertical.checked_mul(scale)?,
        })
    }
}
