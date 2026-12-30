use crate::coord::Point;

/// プレーヤーの初期状態。位置の単位はマスである
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Player {
    pub position: Point,
    /// ゲームオーバー位置。生命力が0になったプレーヤーの移動先である
    pub gameover_position: Point,
    pub energy: u16,
    pub strength: u16,
    pub defence: u16,
    pub gold: u16,
    /// 生命力上限。`0`は上限がないことを表す
    pub energy_max: u16,
}
