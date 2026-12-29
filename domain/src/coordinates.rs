use crate::Offset;

#[derive(Eq, PartialEq, Ord, PartialOrd, Copy, Clone, Hash, Debug)]
pub struct Coordinates {
    pub file: u8,
    pub rank: u8,
}

impl Coordinates {
    pub fn offset(self, offset: Offset) -> Option<Self> {
        Some(Self {
            file: with_offset(self.file, offset.horizontal)?,
            rank: with_offset(self.rank, offset.vertical)?,
        })
    }
}

fn with_offset(coordinate: u8, offset: i16) -> Option<u8> {
    let coordinate: u16 = coordinate.try_into().ok()?;
    let sum = coordinate.checked_add_signed(offset)?;
    sum.try_into().ok()
}
