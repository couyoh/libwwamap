use super::Status;
use crate::{binary::Binary, coord};

pub struct Player {
    pub position: coord::AbsCoord,
    pub gameover_position: coord::AbsCoord,
    pub energy_max: u16,
    pub status: Status,
}

impl Player {
    pub fn parse(bin: &Binary) -> Self {
        let bin = &bin.header;
        Self {
            position: coord::AbsCoord::try_from(&bin[19..]).unwrap(),
            gameover_position: coord::AbsCoord::try_from(&bin[21..]).unwrap(),
            energy_max: bin[16],
            status: Status::try_from(&bin[5..]).unwrap(),
        }
    }
}
