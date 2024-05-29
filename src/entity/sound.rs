use crate::{consts::CHUNK_WORD, error::Error};
use core::fmt::{self, Debug, Formatter};

pub struct Sound(u8);

impl Default for Sound {
    fn default() -> Self {
        Self(0)
    }
}

impl PartialEq for Sound {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Debug for Sound {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl TryFrom<u16> for Sound {
    type Error = Error;
    fn try_from(v: u16) -> Result<Self, Self::Error> {
        Ok(Self(v.to_le_bytes()[0]))
    }
}

impl TryFrom<&[u16; CHUNK_WORD]> for Sound {
    type Error = Error;
    fn try_from(v: &[u16; CHUNK_WORD]) -> Result<Self, Self::Error> {
        Self::try_from(v[9])
    }
}
