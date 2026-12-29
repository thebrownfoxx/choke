use crate::Offset;

#[derive(Eq, PartialEq, Ord, PartialOrd, Copy, Clone, Hash, Debug)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub fn delta(self) -> Offset {
        match self {
            Direction::North => Offset {
                horizontal: 0,
                vertical: 1,
            },
            Direction::East => Offset {
                horizontal: 1,
                vertical: 0,
            },
            Direction::South => Offset {
                horizontal: 0,
                vertical: -1,
            },
            Direction::West => Offset {
                horizontal: -1,
                vertical: 0,
            },
        }
    }
}
