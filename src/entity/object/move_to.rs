use crate::{consts::CHUNK_WORD, error::Error};
use core::fmt::{self, Debug, Formatter};
use core::mem::discriminant;

pub enum MoveTo {
    None,
    Player,
    Escape,
    Random,
}

impl Default for MoveTo {
    fn default() -> Self {
        Self::None
    }
}

impl PartialEq for MoveTo {
    fn eq(&self, other: &Self) -> bool {
        discriminant(self) == discriminant(other)
    }
}

impl Debug for MoveTo {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::None => write!(f, "None"),
            Self::Player => write!(f, "Player"),
            Self::Escape => write!(f, "Escape"),
            Self::Random => write!(f, "Random"),
        }
    }
}

impl TryFrom<u16> for MoveTo {
    type Error = Error;
    fn try_from(v: u16) -> Result<Self, Self::Error> {
        match v {
            0 => Ok(Self::None),
            1 => Ok(Self::Player),
            2 => Ok(Self::Escape),
            3 => Ok(Self::Random),
            _ => Err(Error::InvalidByte { byte: v }),
        }
    }
}

impl TryFrom<&[u16; CHUNK_WORD]> for MoveTo {
    type Error = Error;
    fn try_from(v: &[u16; CHUNK_WORD]) -> Result<Self, Self::Error> {
        Self::try_from(v[32])
    }
}
