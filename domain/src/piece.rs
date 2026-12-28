use crate::IdLengthError;
use arrayvec::ArrayString;
use std::rc::Rc;

const LENGTH: usize = 16;

#[derive(Eq, PartialEq, Ord, PartialOrd, Clone, Hash, Debug)]
pub struct PieceKindId(Rc<ArrayString<LENGTH>>);

impl<'a> TryFrom<&'a str> for PieceKindId {
    type Error = IdLengthError<'a>;

    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        ArrayString::try_from(value)
            .map(|value| PieceKindId(Rc::from(value)))
            .map_err(|error| Self::Error::new(error.element(), LENGTH))
    }
}

impl PieceKindId {
    pub fn value(&self) -> &str {
        self.0.as_str()
    }
}
