use super::MoveTo;
use crate::{error::Error, tiled};

pub struct Message {
    pub position: tiled::Coord,
    // pub image: tiled::Image,
    pub move_to: MoveTo,
    // pub sound_id,
    // pub wait_time,
    // pub message_id,
    // pub dynamic_parts
}

impl std::fmt::Debug for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Message")
            .field("position", &self.position)
            .field("move_to", &self.move_to)
            .finish()
    }
}

pub const CHUNK_ID: u16 = 1;

impl TryFrom<&[u16]> for Message {
    type Error = Error;
    fn try_from(chunk: &[u16]) -> Result<Self, Self::Error> {
        let position = tiled::Coord::try_from(&chunk[38..])?;
        let move_to = MoveTo::try_from(chunk)?;

        Ok(Self {
            position,
            // image: tiled::Image::Object(0, 0),
            move_to,
        })
    }
}

impl Default for Message {
    fn default() -> Self {
        Self {
            position: tiled::Coord::default(),
            // image: tiled::Image::Object(u16::default(), u16::default()),
            move_to: MoveTo::None,
        }
    }
}
