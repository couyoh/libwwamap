use crate::{consts::CHUNK_WORD, coord::AbsCoord, error::Error};
use core::fmt::{self, Debug, Formatter};

pub struct Image(pub AbsCoord, pub AbsCoord);

impl Default for Image {
    fn default() -> Self {
        Self(Default::default(), Default::default())
    }
}

impl PartialEq for Image {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0 && self.1 == other.1
    }
}

impl Debug for Image {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "[{:?}, {:?}]", self.0, self.1)
    }
}

impl TryFrom<&[u16]> for Image {
    type Error = Error;
    fn try_from(e: &[u16]) -> Result<Self, Self::Error> {
        Ok(Self(e[0..].try_into()?, e[2..].try_into()?))
    }
}

impl TryFrom<&[u16; CHUNK_WORD]> for Image {
    type Error = Error;
    fn try_from(e: &[u16; CHUNK_WORD]) -> Result<Self, Self::Error> {
        Self::try_from(&e[6..])
    }
}
