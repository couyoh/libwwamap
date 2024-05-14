use crate::{consts::CHUNK_WORD, error::Error};

pub enum MoveTo {
    None,
    Player,
    Escape,
    Random,
}

impl PartialEq for MoveTo {
    fn eq(&self, other: &Self) -> bool {
        core::mem::discriminant(self) == core::mem::discriminant(other)
    }
}

impl std::fmt::Debug for MoveTo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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
