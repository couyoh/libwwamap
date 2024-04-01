use super::MoveTo;
use crate::{error::Error, tiled};

pub struct Normal {
    pub position: tiled::Map,
    // pub image: tiled::Image,
    pub is_layer: bool,
    pub move_to: MoveTo,
}

impl std::fmt::Debug for Normal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Normal")
            .field("position", &self.position)
            .field("is_layer", &self.is_layer)
            .field("move_to", &self.move_to)
            .finish()
    }
}

pub const CHUNK_ID: u16 = 0;

impl TryFrom<&[u16]> for Normal {
    type Error = Error;
    fn try_from(chunk: &[u16]) -> Result<Self, Self::Error> {
        let is_layer = chunk[4].to_le_bytes()[0] == 1;
        let position = tiled::Map::try_from(&chunk[38..])?;
        let move_to = MoveTo::try_from(chunk)?;

        Ok(Self {
            position,
            // image: tiled::Image::Object(0, 0),
            is_layer,
            move_to,
        })
    }
}

impl Default for Normal {
    fn default() -> Self {
        Self {
            position: tiled::Map::default(),
            // image: tiled::Image::Object(u16::default(), u16::default()),
            is_layer: false,
            move_to: MoveTo::None,
        }
    }
}
