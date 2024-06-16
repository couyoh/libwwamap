use super::{MoveTo, ObjectType};
use crate::{
    entity::{DynamicChangeArray, Entity, Sound, WaitTime},
    error::Error,
    image::Image,
    string::WWAString,
};

pub struct Message {
    pub image: Image,
    pub move_to: MoveTo,
    pub sound: Sound,
    pub wait_time: WaitTime,
    pub message: WWAString,
    pub dynamic: DynamicChangeArray,
}

pub const CHUNK_ID: u16 = 1;

impl<'a> TryFrom<&Entity<ObjectType>> for Message {
    type Error = Error;
    fn try_from(e: &Entity<ObjectType>) -> Result<Self, Self::Error> {
        let chunk = &e.chunk;
        Ok(Self {
            image: chunk.try_into()?,
            move_to: chunk.try_into()?,
            sound: chunk.try_into()?,
            wait_time: chunk.try_into()?,
            message: e.try_into()?,
            dynamic: chunk.into(),
        })
    }
}

impl Default for Message {
    fn default() -> Self {
        Self {
            image: Image::default(),
            move_to: MoveTo::None,
            sound: Sound::default(),
            wait_time: WaitTime::default(),
            message: WWAString::default(),
            dynamic: DynamicChangeArray::default(),
        }
    }
}
