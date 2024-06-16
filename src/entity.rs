use crate::string::WWAString;

use self::dynamic_change::DynamicChangeArray;
use self::object::ObjectType;
use self::sound::Sound;
use self::status::Status;
use self::wait_time::WaitTime;

pub mod dynamic_change;
pub mod map;
pub mod object;
pub mod player;
pub mod sound;
pub mod status;
pub mod wait_time;

pub const CHUNK_SIZE: usize = 60;

pub struct Entity<T> {
    entity: T,
    pub(super) chunk: [u16; CHUNK_SIZE],
    pub(super) str: Vec<WWAString>,
}

impl<'a> PartialEq<ObjectType> for &Entity<ObjectType> {
    fn eq(&self, other: &ObjectType) -> bool {
        self.entity == *other
    }
}

impl<'a, T: std::fmt::Debug> std::fmt::Debug for Entity<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {:?}", &self.entity, &self.chunk)
    }
}
