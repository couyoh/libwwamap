use crate::{consts::CHUNK_WORD, error::Error};
use core::fmt::{self, Debug, Formatter};

pub struct WaitTime(u8);

impl Default for WaitTime {
    fn default() -> Self {
        Self(0)
    }
}

impl PartialEq for WaitTime {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Debug for WaitTime {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl TryFrom<u16> for WaitTime {
    type Error = Error;
    fn try_from(v: u16) -> Result<Self, Self::Error> {
        Ok(Self(v.to_le_bytes()[0]))
    }
}

impl TryFrom<&[u16; CHUNK_WORD]> for WaitTime {
    type Error = Error;
    fn try_from(v: &[u16; CHUNK_WORD]) -> Result<Self, Self::Error> {
        Self::try_from(v[7])
    }
}
