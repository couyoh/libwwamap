//! WWA（World Wide Adventure）のマップデータファイル（`.dat`）を読み込み、編集する
//! ライブラリ
//!
//! ```no_run
//! use wwamap::MapDocument;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let bytes = std::fs::read("caves01.dat")?;
//! let mut doc = MapDocument::parse(&bytes)?;
//!
//! doc.strings_mut().set_title("My dungeon")?;
//! doc.object_layer_mut().set(10, 5, 42)?; // 物体パーツ42番を(10, 5)に置く
//!
//! std::fs::write("caves01.dat", doc.to_bytes())?;
//! # Ok(())
//! # }
//! ```

#![no_std]

extern crate alloc;

mod check;
pub mod codec;
mod coord;
mod document;
mod error;
mod header;
mod language;
mod layer;
mod part;
mod player;
mod strings;

pub use check::{Issue, Place, PlayerPosition, Problem, Severity};
pub use coord::{Coord, Point, CELL_PX};
pub use document::{MapDocument, ITEM_SLOTS, MAX_MAP_SIZE};
pub use error::{EditError, ParseError};
pub use language::Language;
pub use layer::Layer;
pub use part::{
    AppearLayer, Appearance, MapKind, MapPart, Movement, ObjectKind, ObjectPart, PartTable, Stat,
    APPEAR_SLOTS, MAX_PARTS, RANDOM_SLOTS,
};
pub use player::Player;
pub use strings::{
    StringTable, SystemMessage, WwaText, EXTENDED_MESSAGES, MAX_MESSAGES, MAX_TEXT_BYTES,
    MAX_TEXT_UNITS,
};
