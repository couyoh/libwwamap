use crate::ITEM_SLOTS;

pub(crate) const W_CHECKSUM: usize = 0;
pub(crate) const W_VERSION: usize = 1; // 下位バイト
pub(crate) const W_ENERGY: usize = 5;
pub(crate) const W_STRENGTH: usize = 6;
pub(crate) const W_DEFENCE: usize = 7;
pub(crate) const W_GOLD: usize = 8;
pub(crate) const W_ENERGY_MAX: usize = 16;
pub(crate) const W_MAP_PART_COUNT: usize = 17;
pub(crate) const W_OBJECT_PART_COUNT: usize = 18;
pub(crate) const W_PLAYER_X: usize = 19;
pub(crate) const W_PLAYER_Y: usize = 20;
pub(crate) const W_GAMEOVER_X: usize = 21;
pub(crate) const W_GAMEOVER_Y: usize = 22;
pub(crate) const W_MAP_SIZE: usize = 23;
pub(crate) const W_MESSAGE_COUNT: usize = 24;
pub(crate) const W_ITEMS: usize = 30;
pub(crate) const W_ITEMS_END: usize = W_ITEMS + ITEM_SLOTS / 2;
