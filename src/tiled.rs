use crate::{consts, error::Error};
use core::fmt;

pub struct Coord {
    pub x: u16,
    pub y: u16,
}

impl Coord {
    pub fn abs_x(&self) -> u16 {
        self.x * consts::OBJECT_SIZE
    }
    pub fn abs_y(&self) -> u16 {
        self.y * consts::OBJECT_SIZE
    }
}

impl Default for Coord {
    fn default() -> Self {
        Self { x: 0, y: 0 }
    }
}

impl fmt::Debug for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl PartialEq for Coord {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

pub struct Image {
    pub frame_1: Coord,
    pub frame_2: Coord,
}

impl Default for Image {
    fn default() -> Self {
        Self {
            frame_1: Default::default(),
            frame_2: Default::default(),
        }
    }
}

impl TryFrom<&[u16]> for Image {
    type Error = Error;

    fn try_from(e: &[u16]) -> Result<Self, Self::Error> {
        Ok(Self {
            frame_1: e[6..].try_into()?,
            frame_2: e[8..].try_into()?,
        })
    }
}

impl TryFrom<&[u16]> for Coord {
    type Error = Error;

    fn try_from(arr: &[u16]) -> Result<Self, Self::Error> {
        let [x, y, ..] = arr else {
            return Err(Error::IndexOutOfBounds);
        };
        Ok(Self { x: *x, y: *y })
    }
}

impl TryFrom<&[u8]> for Coord {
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
