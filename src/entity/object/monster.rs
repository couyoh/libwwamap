use super::{MoveTo, ObjectType};
use crate::{
    entity::{dynamic_change::DynamicChangeArray, status::Status, Entity},
    error::Error,
    image::Image,
    string::WWAString,
};

pub struct Monster {
    pub image: Image,
    pub move_to: MoveTo,
    pub status: Status,
    pub item: u16,
    pub sound: u16,
    pub message: WWAString,
    pub dynamic: DynamicChangeArray,
}

pub const CHUNK_ID: u16 = 6;

impl<'a> TryFrom<&Entity<ObjectType>> for Monster {
    type Error = Error;
    fn try_from(e: &Entity<ObjectType>) -> Result<Self, Self::Error> {
        todo!()
    }
}

impl Default for Monster {
    fn default() -> Self {
        todo!()
    }
}
