use super::MoveTo;
use crate::{error::Error, tiled};

pub struct Normal {
    pub image: tiled::Image,
    pub is_layer: bool,
    pub move_to: MoveTo,
}

impl std::fmt::Debug for Normal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Normal")
            .field("is_layer", &self.is_layer)
            .field("move_to", &self.move_to)
            .finish()
    }
}

pub const CHUNK_ID: u16 = 0;

impl TryFrom<&[u16]> for Normal {
    type Error = Error;
    fn try_from(chunk: &[u16]) -> Result<Self, Self::Error> {
        Ok(Self {
            image: chunk.try_into()?,
            is_layer: chunk[4].to_le_bytes()[0] == 1,
            move_to: chunk.try_into()?,
        })
    }
}

impl Default for Normal {
    fn default() -> Self {
        Self {
            image: tiled::Image::default(),
            is_layer: false,
            move_to: MoveTo::None,
        }
    }
}
