use crate::error::EditError;
use alloc::vec;
use alloc::vec::Vec;

/// パーツの配置を表す正方形の格子。背景と物体に1つずつある。各マスの値はパーツ番号で、`0`
/// は空のマスを表す
///
/// データは行ごとに並び、マス(x, y)の値は`tiles[y * size + x]`にある
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    size: u16,
    tiles: Vec<u16>,
}

impl Layer {
    /// `tiles.len()`は`size * size`と等しくなければならない。読み込んだ
    /// データについては、codecモジュールで確認済みである
    pub(crate) fn from_tiles(size: u16, tiles: Vec<u16>) -> Self {
        debug_assert_eq!(tiles.len(), usize::from(size) * usize::from(size));
        Self { size, tiles }
    }

    /// 1辺のマス数
    pub fn size(&self) -> u16 {
        self.size
    }

    /// `(x, y)`のパーツ番号。マップの外の場合は`None`を返す
    pub fn get(&self, x: u16, y: u16) -> Option<u16> {
        if x >= self.size || y >= self.size {
            return None;
        }
        Some(self.tiles[usize::from(y) * usize::from(self.size) + usize::from(x)])
    }

    /// `(x, y)`にパーツ`id`を配置する。`0`を指定するとマスが空になる
    ///
    /// `id`のパーツが定義済みかどうかは、意図的に検査しない。エディタで、先に配置してから
    /// パーツを定義することがあるためである
    pub fn set(&mut self, x: u16, y: u16, id: u16) -> Result<(), EditError> {
        if x >= self.size || y >= self.size {
            return Err(EditError::OutOfBounds {
                x,
                y,
                size: self.size,
            });
        }
        self.tiles[usize::from(y) * usize::from(self.size) + usize::from(x)] = id;
        Ok(())
    }

    /// 格子全体を行ごとに並べたもの
    pub fn as_slice(&self) -> &[u16] {
        &self.tiles
    }

    /// すべてのマスに、パーツ`id`を配置する
    pub fn fill(&mut self, id: u16) {
        self.tiles.fill(id);
    }

    /// `size`×`size`のマップに収まらないマスのうち、空でない最初のマス
    pub(crate) fn content_outside(&self, size: u16) -> Option<(u16, u16)> {
        if self.size <= size {
            return None;
        }
        (0..self.size)
            .flat_map(|y| (0..self.size).map(move |x| (x, y)))
            .find(|&(x, y)| (x >= size || y >= size) && self.get(x, y) != Some(0))
    }

    /// マップサイズを変更する。残るマスの座標は変わらず、増えたマスは空になる。背景と物体の
    /// 大きさは常に同じでなければならないため、MapDocumentだけから呼び出す
    pub(crate) fn resize(&mut self, size: u16) {
        let (old, new) = (usize::from(self.size), usize::from(size));
        let keep = old.min(new);
        let mut tiles = vec![0; new * new];
        for y in 0..keep {
            tiles[y * new..y * new + keep].copy_from_slice(&self.tiles[y * old..y * old + keep]);
        }
        self.size = size;
        self.tiles = tiles;
    }
}
