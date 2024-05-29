pub mod array;

use crate::{
    consts::MAX_STRING,
    entity::{object::ObjectType, Entity},
    error::{self, Error},
};
use core::{
    char::{decode_utf16, DecodeUtf16Error},
    fmt::{self, Debug, Display, Formatter},
    str::FromStr,
};
use std::string;

#[derive(Clone)]
pub struct WWAString(Vec<u16>);
impl WWAString {
    pub(crate) fn default() -> WWAString {
        todo!()
    }
}

impl FromStr for WWAString {
    type Err = error::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let a: Vec<u16> = s.encode_utf16().collect();
        Ok(Self::from(a))
    }
}

impl From<Vec<u16>> for WWAString {
    fn from(vec: Vec<u16>) -> Self {
        assert!(vec.len() <= MAX_STRING);
        Self(vec)
    }
}

impl<'a> TryFrom<&Entity<ObjectType>> for WWAString {
    type Error = Error;
    fn try_from(e: &Entity<ObjectType>) -> Result<Self, Self::Error> {
        let id = e.chunk[2].to_le_bytes()[0];
        let s = e.str.get(id as usize);
        if let Some(str) = s {
            Ok(str.clone())
        } else {
            Err(Error::NoStringID(id))
        }
    }
}

impl Display for WWAString {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let s: string::String = decode_utf16(self.0.iter().cloned())
            .map(|c: Result<char, DecodeUtf16Error>| c.unwrap())
            .collect();
        writeln!(f, "{:?}", s)
    }
}

impl Debug for WWAString {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self)
    }
}

impl PartialEq<&str> for WWAString {
    fn eq(&self, other: &&str) -> bool {
        self.0 == other.encode_utf16().collect::<Vec<u16>>()
    }
}
