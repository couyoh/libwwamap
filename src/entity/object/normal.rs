use super::{MoveTo, ObjectType};
use crate::{entity::Entity, error::Error, image::Image};

pub struct Normal {
    pub image: Image,
    pub can_pass: bool,
    pub move_to: MoveTo,
}

pub const CHUNK_ID: u16 = 0;

impl<'a> TryFrom<&Entity<ObjectType>> for Normal {
    type Error = Error;
    fn try_from(e: &Entity<ObjectType>) -> Result<Self, Self::Error> {
        let chunk = &e.chunk;
        let image = chunk.try_into()?;
        let move_to = chunk.try_into()?;
        Ok(Self {
            image,
            can_pass: chunk[4].to_le_bytes()[0] == 1,
            move_to,
        })
    }
}

impl Default for Normal {
    fn default() -> Self {
        Self {
            image: Image::default(),
            can_pass: false,
            move_to: MoveTo::None,
        }
    }
}
