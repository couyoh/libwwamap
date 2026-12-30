use crate::error::EditError;

/// 1マスの1辺の長さ（ピクセル）。パーツの画像の座標は、画像ファイル内のピクセル位置で、
/// 通常はこの値の倍数になる
pub const CELL_PX: u16 = 40;

/// 画像ファイルに横に並ぶ画像の数
pub(crate) const SHEET_COLUMNS: u16 = 10;

/// 2次元の位置。単位はプレーヤーの位置では*マス*、パーツの画像の位置では*ピクセル*である。
/// ピクセルを[`CELL_PX`]で割ると、画像ファイル内の列と行になる
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: u16,
    pub y: u16,
}

impl Point {
    pub const fn new(x: u16, y: u16) -> Self {
        Self { x, y }
    }
}

pub(crate) const PLAYER_CODE: u16 = 9000;
pub(crate) const RELATIVE_BASE: u16 = 10000;
const RELATIVE_MAX: i32 = 100;

/// パーツに保存される対象位置の座標。ジャンプ先と出現パーツ（[`Appearance`](crate::Appearance)）で
/// 使う
///
/// 保存される値は、`9000`がプレーヤーの位置、それより大きい値が`10000 + 相対値`、
/// それより小さい値がマスの座標を表す
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coord {
    /// マスの絶対座標
    Absolute(u16),
    /// 相対位置。単位はマス
    Relative(i32),
    /// プレーヤーの位置
    Player,
}

impl Coord {
    /// 保存されている値を解釈する
    pub fn from_word(word: u16) -> Self {
        match word {
            PLAYER_CODE => Self::Player,
            w if w > PLAYER_CODE => Self::Relative(i32::from(w) - i32::from(RELATIVE_BASE)),
            w => Self::Absolute(w),
        }
    }

    /// 保存する値に変換する。絶対座標は最大のマップに収まる値、相対値は±100以内
    pub fn to_word(self) -> Result<u16, EditError> {
        match self {
            Self::Player => Ok(PLAYER_CODE),
            Self::Absolute(n) => {
                EditError::check_range(i32::from(n), 0, i32::from(crate::MAX_MAP_SIZE) - 1)
            }
            Self::Relative(n) => EditError::check_range(n, -RELATIVE_MAX, RELATIVE_MAX)
                .map(|_| (i32::from(RELATIVE_BASE) + n) as u16),
        }
    }
}
