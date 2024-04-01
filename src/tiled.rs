use crate::error::Error;
use core::fmt;

pub struct Map {
    pub x: u16,
    pub y: u16,
}

impl Default for Map {
    fn default() -> Self {
        Self { x: 0, y: 0 }
    }
}

impl fmt::Debug for Map {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl PartialEq for Map {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

pub enum Image {
    Object(u16, u16),
    Background(u16),
}

impl TryFrom<&[u16]> for Map {
    type Error = Error;

    fn try_from(arr: &[u16]) -> Result<Self, Self::Error> {
        let [x, y, ..] = arr else {
            return Err(Error::InvalidArgument);
        };
        Ok(Self { x: *x, y: *y })
    }
}

impl TryFrom<&[u8]> for Map {
    type Error = Error;

    fn try_from(arr: &[u8]) -> Result<Self, Self::Error> {
        let [x_hb, x_lb, y_hb, y_lb, ..] = arr else {
            return Err(Error::InvalidArgument);
        };
        Ok(Self {
            x: u16::from_le_bytes([*x_hb, *x_lb]),
            y: u16::from_le_bytes([*y_hb, *y_lb]),
        })
    }
}
