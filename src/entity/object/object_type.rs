use super::{message, normal};
use crate::error::Error;

pub enum ObjectType {
    Normal,
    Message,
    // UrlGate = 2,
    // Status = 3,
    // Item = 4,
    // Door = 5,
    // Monster = 6,
    // Score = 11,
    // Sell = 14,
    // Buy = 15,
    // Random = 16,
    // Select = 17,
    // LocalGate = 18,
    BrokenObject,
}

impl std::fmt::Debug for ObjectType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Normal => write!(f, "Normal"),
            Self::Message => write!(f, "Message"),
            Self::BrokenObject => write!(f, "<Broken>"),
        }
    }
}

impl TryFrom<&[u16]> for ObjectType {
    type Error = Error;
    fn try_from(chunk: &[u16]) -> Result<Self, Self::Error> {
        let b = chunk[3];
        match b {
            n if n == normal::CHUNK_ID => Ok(Self::Normal),
            n if n == message::CHUNK_ID => Ok(Self::Message),
            _ => Err(Error::InvalidByte { byte: b }),
        }
    }
}

impl PartialEq for ObjectType {
    fn eq(&self, other: &Self) -> bool {
        core::mem::discriminant(self) == core::mem::discriminant(other)
    }
}
