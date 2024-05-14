use super::{message, normal};
use crate::{consts::CHUNK_WORD, error::Error};

pub enum ObjectType {
    Normal,
    Message,
    UrlGate,
    Status,
    Item,
    Door,
    Monster,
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
            Self::UrlGate => todo!(),
            Self::Status => write!(f, "Status"),
            Self::Item => todo!(),
            Self::Door => todo!(),
            Self::Monster => todo!(),
            Self::BrokenObject => write!(f, "<Broken>"),
        }
    }
}

impl TryFrom<&[u16; CHUNK_WORD]> for ObjectType {
    type Error = Error;
    fn try_from(chunk: &[u16; CHUNK_WORD]) -> Result<Self, Self::Error> {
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
