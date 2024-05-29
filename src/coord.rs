use crate::{consts::OBJECT_SIZE, error::Error};
use core::fmt;

pub struct AbsCoord {
    pub x: u16,
    pub y: u16,
}

pub struct TileCoord {
    pub x: u16,
    pub y: u16,
}

impl From<AbsCoord> for TileCoord {
    fn from(c: AbsCoord) -> Self {
        Self {
            x: c.x / OBJECT_SIZE,
            y: c.y / OBJECT_SIZE,
        }
    }
}

impl Default for AbsCoord {
    fn default() -> Self {
        Self { x: 0, y: 0 }
    }
}

impl fmt::Debug for AbsCoord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl fmt::Debug for TileCoord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl PartialEq for AbsCoord {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

impl PartialEq for TileCoord {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

impl TryFrom<&[u16]> for AbsCoord {
    type Error = Error;

    fn try_from(arr: &[u16]) -> Result<Self, Self::Error> {
        let [x, y, ..] = arr else {
            return Err(Error::IndexOutOfBounds);
        };
        Ok(Self { x: *x, y: *y })
    }
}

impl TryFrom<&[u8]> for AbsCoord {
    type Error = Error;

    fn try_from(arr: &[u8]) -> Result<Self, Self::Error> {
        let [x_hb, x_lb, y_hb, y_lb, ..] = arr else {
            return Err(Error::IndexOutOfBounds);
        };
        Ok(Self {
            x: u16::from_le_bytes([*x_hb, *x_lb]),
            y: u16::from_le_bytes([*y_hb, *y_lb]),
        })
    }
}
