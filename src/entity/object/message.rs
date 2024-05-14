use super::{MoveTo, ObjectType};
use crate::{entity::Entity, error::Error, tiled::Image};

pub struct Message {
    pub image: Image,
    pub move_to: MoveTo,
    // pub sound_id,
    // pub wait_time,
    // pub message_id,
    // pub dynamic_parts
}

pub const CHUNK_ID: u16 = 1;

impl TryFrom<&Entity<ObjectType>> for Message {
    type Error = Error;
    fn try_from(e: &Entity<ObjectType>) -> Result<Self, Self::Error> {
        let chunk = &e.raw;
        let image = chunk.try_into()?;
        let move_to = chunk.try_into()?;
        Ok(Self { image, move_to })
    }
}

impl Default for Message {
    fn default() -> Self {
        Self {
            image: Image::default(),
            move_to: MoveTo::None,
        }
    }
}
