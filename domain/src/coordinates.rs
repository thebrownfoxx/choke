#[derive(Eq, PartialEq, Ord, PartialOrd, Copy, Clone, Hash, Debug)]
pub struct Coordinates {
    pub file: u8,
    pub rank: u8,
}
