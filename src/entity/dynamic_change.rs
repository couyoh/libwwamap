use log::{debug, warn};

use crate::{consts::CHUNK_WORD, error::Error};
#[derive(Debug)]
pub struct DynamicChange {
    id: u16,
    x: u16,
    y: u16,
    mode: u16,
}

impl Default for DynamicChange {
    fn default() -> Self {
        Self {
            id: 0,
            x: 0,
            y: 0,
            mode: 0,
        }
    }
}
#[derive(Debug, Default)]
pub struct DynamicChangeArray([DynamicChange; 10]);

impl From<&[u16; CHUNK_WORD]> for DynamicChangeArray {
    fn from(c: &[u16; CHUNK_WORD]) -> Self {
        let mut dynamic_change_array: [DynamicChange; 10] = <[DynamicChange; 10]>::default();
        for i in 0..10 {
            dynamic_change_array[i] = DynamicChange {
                id: c[20 + i * 4],
                x: c[20 + i * 4 + 1],
                y: c[20 + i * 4 + 2],
                mode: c[20 + i * 4 + 3],
            };
        }
        Self(dynamic_change_array)
    }
}
