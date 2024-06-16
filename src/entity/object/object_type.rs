use super::{door, message, normal, status};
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
            Self::UrlGate => write!(f, "UrlGate"),
            Self::Status => write!(f, "Status"),
            Self::Item => write!(f, "Item"),
            Self::Door => write!(f, "Door"),
            Self::Monster => write!(f, "Monster"),
            Self::BrokenObject => write!(f, "<Broken>"),
        }
    }
}

impl<'a> TryFrom<[u16; CHUNK_WORD]> for ObjectType {
    type Error = Error;
    fn try_from(c: [u16; CHUNK_WORD]) -> Result<Self, Self::Error> {
        let b = c[3];
        match b {
            n if n == normal::CHUNK_ID => Ok(Self::Normal),
            n if n == message::CHUNK_ID => Ok(Self::Message),
            n if n == status::CHUNK_ID => Ok(Self::Status),
            n if n == door::CHUNK_ID => Ok(Self::Door),
            _ => Err(Error::InvalidByte { byte: b }),
        }
    }
}

impl PartialEq for ObjectType {
    fn eq(&self, other: &Self) -> bool {
        core::mem::discriminant(self) == core::mem::discriminant(other)
    }
}
