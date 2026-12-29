#[derive(Eq, PartialEq, Ord, PartialOrd, Copy, Clone, Hash, Debug)]
pub struct Coordinates {
    pub file: u8,
    pub rank: u8,
}

#[derive(Eq, PartialEq, Ord, PartialOrd, Copy, Clone, Hash, Debug)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

#[derive(Eq, PartialEq, Ord, PartialOrd, Copy, Clone, Hash, Debug)]
pub struct Vector {
    pub horizontal: i16,
    pub vertical: i16,
}
