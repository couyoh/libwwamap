use crate::error::Error;

use self::object::ObjectType;

pub mod map;
pub mod object;
pub mod player;

pub const CHUNK_SIZE: usize = 60;
pub struct Status {
    pub energy: u16,
    pub strength: u16,
    pub defence: u16,
    pub gold: u16,
}

impl TryFrom<&[u16]> for Status {
    type Error = Error;
    fn try_from(arr: &[u16]) -> Result<Self, Self::Error> {
        let [a, b, c, d, ..] = arr else {
            return Err(Error::IndexOutOfBounds);
        };
        Ok(Self {
            energy: *a,
            strength: *b,
            defence: *c,
            gold: *d,
        })
    }
}

pub struct Entity<T> {
    entity: T,
    raw: [u16; CHUNK_SIZE],
}

impl PartialEq<ObjectType> for &Entity<ObjectType> {
    fn eq(&self, other: &ObjectType) -> bool {
        self.entity == *other
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for Entity<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {:?}", &self.entity, &self.raw)
    }
}
