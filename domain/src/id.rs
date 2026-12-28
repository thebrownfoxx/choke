#[derive(Eq, PartialEq, Ord, PartialOrd, Copy, Clone, Hash, Debug)]
pub struct IdLengthError<'a> {
    value: &'a str,
    max: usize,
}

impl<'a> IdLengthError<'a> {
    pub fn new(value: &'a str, max: usize) -> Self {
        Self { value, max }
    }

    pub fn value(self) -> &'a str {
        self.value
    }

    pub fn max(self) -> usize {
        self.max
    }

    pub fn length(self) -> usize {
        self.value.len()
    }
}
