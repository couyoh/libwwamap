//! [`Layer`](crate::Layer)の各マスから番号で参照されるパーツ
//!
//! ファイルでは、種類、画像、生命力などのパーツの属性を、パーツごとに120バイトの
//! 属性データで表す。属性データの構成は[`ObjectPart`]を参照
//!
//! このクレートが対応しているフィールドは、専用のメソッドで編集できる。それ以外のフィールドは、
//! [`words`](ObjectPart::words)と[`words_mut`](ObjectPart::words_mut)で直接操作できる

use crate::codec::{ChunkWords, CHUNK_WORDS};
use crate::coord::{Coord, Point};
use crate::error::EditError;
use alloc::vec::Vec;

const W_ID: usize = 0;
const W_MESSAGE: usize = 5;
pub(crate) const W_TYPE: usize = 3;
const W_IMAGE_X: usize = 6;
const W_IMAGE_Y: usize = 7;
const W_IMAGE2_X: usize = 8;
const W_IMAGE2_Y: usize = 9;
pub(crate) const W_MODE: usize = 4;
pub(crate) const W_STATS: usize = 10;
const W_ITEM: usize = 14;
const W_NUMBER: usize = 15;
const W_MOVEMENT: usize = 16;
pub(crate) const W_JUMP_X: usize = 16;
pub(crate) const W_JUMP_Y: usize = 17;
const W_SOUND: usize = 19;
const W_RANDOM: usize = 10;
pub(crate) const W_APPEAR: usize = 20;
pub(crate) const APPEAR_WORDS: usize = 4;

/// 1つのテーブルのパーツ数の上限（番号は0〜3999）
pub const MAX_PARTS: usize = 4000;
/// 1つのパーツに設定できる[`Appearance`]の数
pub const APPEAR_SLOTS: usize = 10;
/// ランダム選択（[`Random`](ObjectKind::Random)）の候補の数
pub const RANDOM_SLOTS: usize = 10;

/// 符号付きの値の絶対値の上限。負の値は`30000 + |n|`として保存される
const SIGNED_MAX: i32 = 30000;

fn check_part_id(id: u16) -> Result<u16, EditError> {
    EditError::check_range(i32::from(id), 0, MAX_PARTS as i32 - 1)
}

fn check_slot(index: usize, count: usize) -> Result<(), EditError> {
    if index < count {
        Ok(())
    } else {
        Err(EditError::NoSuchSlot { index, count })
    }
}

/// 動作属性。物体が自分で動くときの動き方を表す
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Movement {
    /// 静止
    Still,
    /// プレーヤーを追尾する
    Chase,
    /// プレーヤーから逃げる
    Flee,
    /// うろうろする
    Wander,
    /// 不明
    Unknown(u16),
}

impl Movement {
    pub fn from_code(code: u16) -> Self {
        match code {
            0 => Self::Still,
            1 => Self::Chase,
            2 => Self::Flee,
            3 => Self::Wander,
            other => Self::Unknown(other),
        }
    }

    pub fn code(&self) -> u16 {
        match self {
            Self::Still => 0,
            Self::Chase => 1,
            Self::Flee => 2,
            Self::Wander => 3,
            Self::Unknown(code) => *code,
        }
    }
}

/// 物体パーツの生命力、攻撃力、防御力、所持金のうちの1つ
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stat {
    Energy,
    Strength,
    Defence,
    Gold,
}

impl Stat {
    fn word(self) -> usize {
        W_STATS + self as usize
    }
}

/// 出現パーツ（[`Appearance`]）を置くレイヤー
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AppearLayer {
    Object,
    Map,
    /// 不明
    Unknown(u16),
}

impl AppearLayer {
    pub fn from_code(code: u16) -> Self {
        match code {
            0 => Self::Object,
            1 => Self::Map,
            other => Self::Unknown(other),
        }
    }

    pub fn code(&self) -> u16 {
        match self {
            Self::Object => 0,
            Self::Map => 1,
            Self::Unknown(code) => *code,
        }
    }
}

/// 出現パーツ。相対座標の基準は、出現させる側のパーツがあるマスである
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Appearance {
    /// 出現させるパーツの番号。`0`を指定するとマスが空になる
    pub part: u16,
    pub x: Coord,
    pub y: Coord,
    pub layer: AppearLayer,
}

impl Appearance {
    /// 未使用を表す値
    pub const EMPTY: Self = Self {
        part: 0,
        x: Coord::Absolute(0),
        y: Coord::Absolute(0),
        layer: AppearLayer::Object,
    };

    /// 未使用を表す(0, 0)かどうか
    pub fn is_unused(&self) -> bool {
        self.x == Coord::Absolute(0) && self.y == Coord::Absolute(0)
    }
}

/// 物体パーツの種類。プレーヤーが触れたときに作動する
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ObjectKind {
    /// 通常物体。動作はない。`mode`が1の場合は通り抜けられる
    Normal,
    /// メッセージ
    Message,
    /// URLゲート。メッセージに書いたURLに移動する
    UrlGate,
    /// ステータス変化。プレーヤーのステータスと所持金を増減する
    Status,
    /// アイテム。アイテムボックスに入る
    Item,
    /// 扉。鍵になるアイテムを持っていると開く
    Door,
    /// モンスター。プレーヤーと戦う
    Monster,
    /// スコア表示。ステータスと所持金から計算した成績を表示する
    Score,
    /// 物を売る。プレーヤーにアイテムやステータスを売る
    Sell,
    /// 物を買う。プレーヤーからアイテムを買い取る
    Buy,
    /// ランダム選択。候補のうちの1つに置き換わる
    Random,
    /// 二者択一。「はい」と「いいえ」のどちらを選ぶかで、出現するパーツが変わる
    Select,
    /// ジャンプゲート。マップ内の別の位置に移動する
    LocalGate,
    /// このクレートで定義されていない種類。保存しても値は変わらない
    Unknown(u16),
}

impl ObjectKind {
    pub fn from_code(code: u16) -> Self {
        match code {
            0 => Self::Normal,
            1 => Self::Message,
            2 => Self::UrlGate,
            3 => Self::Status,
            4 => Self::Item,
            5 => Self::Door,
            6 => Self::Monster,
            11 => Self::Score,
            14 => Self::Sell,
            15 => Self::Buy,
            16 => Self::Random,
            17 => Self::Select,
            18 => Self::LocalGate,
            other => Self::Unknown(other),
        }
    }

    pub fn code(&self) -> u16 {
        match self {
            Self::Normal => 0,
            Self::Message => 1,
            Self::UrlGate => 2,
            Self::Status => 3,
            Self::Item => 4,
            Self::Door => 5,
            Self::Monster => 6,
            Self::Score => 11,
            Self::Sell => 14,
            Self::Buy => 15,
            Self::Random => 16,
            Self::Select => 17,
            Self::LocalGate => 18,
            Self::Unknown(code) => *code,
        }
    }

    /// プログラムで使うための種類の名前。ライブラリのバージョンが変わっても
    /// 変わらない。JavaScriptでもこの名前を使う
    pub fn name(&self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Message => "Message",
            Self::UrlGate => "UrlGate",
            Self::Status => "Status",
            Self::Item => "Item",
            Self::Door => "Door",
            Self::Monster => "Monster",
            Self::Score => "Score",
            Self::Sell => "Sell",
            Self::Buy => "Buy",
            Self::Random => "Random",
            Self::Select => "Select",
            Self::LocalGate => "LocalGate",
            Self::Unknown(_) => "Unknown",
        }
    }
}

/// 背景パーツの種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MapKind {
    /// 道
    Street,
    /// 壁
    Wall,
    /// ジャンプゲート。マップ内の別の位置に移動する
    LocalGate,
    /// 不明
    WorldGate,
    /// URLゲート。メッセージに書いたURLに移動する
    UrlGate,
    /// このクレートで定義されていない種類。保存しても値は変わらない
    Unknown(u16),
}

impl MapKind {
    pub fn from_code(code: u16) -> Self {
        match code {
            0 => Self::Street,
            1 => Self::Wall,
            2 => Self::LocalGate,
            3 => Self::WorldGate,
            4 => Self::UrlGate,
            other => Self::Unknown(other),
        }
    }

    pub fn code(&self) -> u16 {
        match self {
            Self::Street => 0,
            Self::Wall => 1,
            Self::LocalGate => 2,
            Self::WorldGate => 3,
            Self::UrlGate => 4,
            Self::Unknown(code) => *code,
        }
    }

    /// [`ObjectKind::name`]を参照
    pub fn name(&self) -> &'static str {
        match self {
            Self::Street => "Street",
            Self::Wall => "Wall",
            Self::LocalGate => "LocalGate",
            Self::WorldGate => "WorldGate",
            Self::UrlGate => "UrlGate",
            Self::Unknown(_) => "Unknown",
        }
    }
}

macro_rules! part_type {
    ($(#[$doc:meta])* $name:ident, $kind:ty) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name {
            words: ChunkWords,
        }

        impl $name {
            /// 種類だけを設定し、他をすべて0にしたパーツを作成する
            pub fn new(kind: $kind) -> Self {
                let mut words = [0u16; CHUNK_WORDS];
                words[W_TYPE] = kind.code();
                Self { words }
            }

            /// 属性データからパーツを作成する。属性データの構成は[`ObjectPart`]を参照
            pub fn from_words(words: ChunkWords) -> Self {
                Self { words }
            }

            pub fn kind(&self) -> $kind {
                <$kind>::from_code(self.words[W_TYPE])
            }

            pub fn set_kind(&mut self, kind: $kind) {
                self.words[W_TYPE] = kind.code();
            }

            /// メッセージテーブルの番号
            pub fn message_index(&self) -> u16 {
                self.words[W_MESSAGE]
            }

            pub fn set_message_index(&mut self, index: u16) {
                self.words[W_MESSAGE] = index;
            }

            /// 画像ファイル内のピクセル位置（[`crate::coord::CELL_PX`]を参照）
            pub fn image(&self) -> Point {
                Point::new(self.words[W_IMAGE_X], self.words[W_IMAGE_Y])
            }

            pub fn set_image(&mut self, p: Point) {
                self.words[W_IMAGE_X] = p.x;
                self.words[W_IMAGE_Y] = p.y;
            }

            /// 2つ目の画像の、画像ファイル内での位置。アニメーションに使う
            pub fn image_alt(&self) -> Point {
                Point::new(self.words[W_IMAGE2_X], self.words[W_IMAGE2_Y])
            }

            pub fn set_image_alt(&mut self, p: Point) {
                self.words[W_IMAGE2_X] = p.x;
                self.words[W_IMAGE2_Y] = p.y;
            }

            /// アイテムの物体番号。道では反応するアイテム、モンスターではモンスターの所持
            /// アイテム、扉では対応するアイテム（鍵）、物を売る物体では売るアイテム、物を買う
            /// 物体では買うアイテムを表す
            pub fn item(&self) -> u16 {
                self.words[W_ITEM]
            }

            pub fn set_item(&mut self, id: u16) -> Result<(), EditError> {
                self.words[W_ITEM] = check_part_id(id)?;
                Ok(())
            }

            /// 種類によって意味が異なる数値。メッセージと道では待ち時間（0.1秒単位）、
            /// アイテムではアイテムボックスへの格納位置（1〜12、0は自動）、扉では通行区分
            /// （0は通り抜け不可、1は通り抜け可）を表す
            pub fn number(&self) -> u16 {
                self.words[W_NUMBER]
            }

            pub fn set_number(&mut self, number: u16) {
                self.words[W_NUMBER] = number;
            }

            /// サウンド番号。`0`は無音を表す
            pub fn sound(&self) -> u16 {
                self.words[W_SOUND]
            }

            pub fn set_sound(&mut self, sound: u16) {
                self.words[W_SOUND] = sound;
            }

            /// ジャンプゲートのジャンプ先`(x, y)`。相対座標の基準はプレーヤーの位置である。
            /// `LocalGate`以外では意味を持たない
            pub fn jump(&self) -> (Coord, Coord) {
                (
                    Coord::from_word(self.words[W_JUMP_X]),
                    Coord::from_word(self.words[W_JUMP_Y]),
                )
            }

            /// ジャンプゲートのジャンプ先を設定する
            pub fn set_jump(&mut self, x: Coord, y: Coord) -> Result<(), EditError> {
                if x == Coord::Player || y == Coord::Player {
                    return Err(EditError::PlayerCoordNotAllowed);
                }
                let (x, y) = (x.to_word()?, y.to_word()?);
                self.words[W_JUMP_X] = x;
                self.words[W_JUMP_Y] = y;
                Ok(())
            }

            /// `index`番目の出現パーツ。範囲外の場合は`None`を返す。
            /// 二者択一（`Select`）の物体では、0〜4が「はい」、5〜9が「いいえ」を
            /// 選んだときに使われる
            pub fn appearance(&self, index: usize) -> Option<Appearance> {
                if index >= APPEAR_SLOTS {
                    return None;
                }
                let w = &self.words[W_APPEAR + index * APPEAR_WORDS..][..APPEAR_WORDS];
                Some(Appearance {
                    part: w[0],
                    x: Coord::from_word(w[1]),
                    y: Coord::from_word(w[2]),
                    layer: AppearLayer::from_code(w[3]),
                })
            }

            /// `index`番目の出現パーツを設定する。[`Appearance::EMPTY`]を指定すると
            /// 未使用に戻る
            pub fn set_appearance(
                &mut self,
                index: usize,
                a: Appearance,
            ) -> Result<(), EditError> {
                check_slot(index, APPEAR_SLOTS)?;
                let words = [
                    check_part_id(a.part)?,
                    a.x.to_word()?,
                    a.y.to_word()?,
                    a.layer.code(),
                ];
                self.words[W_APPEAR + index * APPEAR_WORDS..][..APPEAR_WORDS]
                    .copy_from_slice(&words);
                Ok(())
            }

            pub fn words(&self) -> &ChunkWords {
                &self.words
            }

            pub fn words_mut(&mut self) -> &mut ChunkWords {
                &mut self.words
            }
        }
    };
}

part_type!(
    /// 物体パーツの属性
    ///
    /// パーツの属性は、マップデータ上では120バイトの属性データとして保持される。2バイトの値が
    /// 60個並んだもので、[`words`](Self::words)と[`words_mut`](Self::words_mut)で直接操作できる。
    ///
    /// それぞれのフィールドの意味は次のとおり。オフセットは2バイト単位で、`words`の添字と一致する。
    ///
    /// | オフセット | 意味 |
    /// |------------|------|
    /// | 0      | パーツ番号（[`PartTable`]での順番）の控え。未定義の場合は0（下記を参照） |
    /// | 1,2    | 6〜9から求めた画像番号（未使用） |
    /// | 3      | パーツの種類 |
    /// | 4      | モード（通行区分、扉の種類、使用属性。物体のみ） |
    /// | 5      | メッセージテーブルの番号 |
    /// | 6,7    | 画像のx, y（画像ファイル内のピクセル位置） |
    /// | 8,9    | 2つ目の画像のx, y（アニメーション用） |
    /// | 10-13  | 生命力、攻撃力、防御力、所持金（物体のみ） |
    /// | 13     | 販売金額（物を売る）、買い取り金額（物を買う） |
    /// | 14     | アイテムの物体番号 |
    /// | 15     | 数値（待ち時間、アイテムボックスへの格納位置、扉の通行区分） |
    /// | 16     | 動作属性（物体のみ） |
    /// | 16,17  | ジャンプ先のx, y（ジャンプゲート） |
    /// | 19     | サウンド番号 |
    /// | 10-19  | 選択するパーツの物体番号（ランダム選択） |
    /// | 20-59  | 出現パーツ10個。それぞれパーツ番号、x、y、レイヤー |
    ///
    /// 複数の意味を持つフィールドは、パーツの種類で意味が決まる。各メソッドは、
    /// 説明に書かれている場合を除き、種類を検査しない。
    ///
    /// パーツ番号のフィールドには、パーツがある場合のみ番号が入り、そうでない場合は0が入る。
    /// パーツを削除するとパーツ番号も0になるが、そうでないマップデータもある。
    ObjectPart,
    ObjectKind
);
part_type!(
    /// 背景パーツの属性。属性データの構成は[`ObjectPart`]を参照
    MapPart,
    MapKind
);

impl ObjectPart {
    /// 種類によって意味が異なるモード
    ///
    /// - 通常物体: 通行区分。0は通り抜け不可、1は通り抜け可を表す
    /// - 扉: 扉の種類。0は鍵がなくなること、1は鍵がなくならないことを表す
    /// - アイテム: 使用属性。0は通常、1はクリックで使用できること、2は使用してもなくならない
    ///   ことを表す
    pub fn mode(&self) -> u16 {
        self.words[W_MODE]
    }

    pub fn set_mode(&mut self, mode: u16) {
        self.words[W_MODE] = mode;
    }

    /// 保存されている値そのもの。符号付きの値を持つ種類では、
    /// [`signed_stat`](Self::signed_stat)を使う
    pub fn stat(&self, stat: Stat) -> u16 {
        self.words[stat.word()]
    }

    pub fn set_stat(&mut self, stat: Stat, value: u16) {
        self.words[stat.word()] = value;
    }

    /// この種類のパーツで、`stat`に負の値を保存できるかどうか。`Status`では4つすべて、
    /// `Sell`では生命力だけに保存できる
    pub fn is_signed_stat(&self, stat: Stat) -> bool {
        matches!(
            (self.kind(), stat),
            (ObjectKind::Status, _) | (ObjectKind::Sell, Stat::Energy)
        )
    }

    /// プレーヤーのステータスの増減。減る場合は負の値になる。この種類で`stat`が
    /// 符号付きでない場合は`None`を返す
    pub fn signed_stat(&self, stat: Stat) -> Option<i32> {
        self.is_signed_stat(stat).then(|| {
            let v = i32::from(self.stat(stat));
            if v > SIGNED_MAX {
                SIGNED_MAX - v
            } else {
                v
            }
        })
    }

    /// -30000〜30000の範囲で、符号付きの値を設定する。この種類で`stat`が符号付きでない
    /// 場合は[`EditError::NotApplicable`]を返す
    pub fn set_signed_stat(&mut self, stat: Stat, value: i32) -> Result<(), EditError> {
        if !self.is_signed_stat(stat) {
            return Err(EditError::NotApplicable);
        }
        EditError::check_range(value, -SIGNED_MAX, SIGNED_MAX)?;
        let stored = if value < 0 { SIGNED_MAX - value } else { value };
        self.set_stat(stat, stored as u16);
        Ok(())
    }

    /// 動作属性。`Random`と`LocalGate`では、同じオフセットを別の用途に使うため
    /// 意味を持たない
    pub fn movement(&self) -> Movement {
        Movement::from_code(self.words[W_MOVEMENT])
    }

    pub fn set_movement(&mut self, movement: Movement) {
        self.words[W_MOVEMENT] = movement.code();
    }

    /// `Random`の物体が置き換わる候補の物体番号。選ばれる確率はどれも同じである。他の
    /// 種類では意味を持たない
    pub fn random_parts(&self) -> [u16; RANDOM_SLOTS] {
        core::array::from_fn(|i| self.words[W_RANDOM + i])
    }

    /// `Random`の物体の候補を設定する。他の種類では、ほぼすべての項目を
    /// 上書きしてしまうため、[`EditError::NotApplicable`]を返す
    pub fn set_random_parts(&mut self, ids: [u16; RANDOM_SLOTS]) -> Result<(), EditError> {
        if self.kind() != ObjectKind::Random {
            return Err(EditError::NotApplicable);
        }
        for id in ids {
            check_part_id(id)?;
        }
        self.words[W_RANDOM..W_RANDOM + RANDOM_SLOTS].copy_from_slice(&ids);
        Ok(())
    }
}

/// 背景パーツまたは物体パーツのテーブル。1つのエントリが1つのパーツを表し、パーツ番号は、
/// 先頭のエントリを0番として数えた順番である。[`clear`](PartTable::clear)で削除しても、
/// 属性データがすべて0のエントリとして残り、後ろを前に詰めないため、ほかのパーツの番号は
/// 変わらない
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartTable<P> {
    parts: Vec<P>,
}

impl<P: PartChunk> PartTable<P> {
    pub(crate) fn from_chunks(chunks: &[ChunkWords]) -> Self {
        Self {
            parts: chunks.iter().map(|c| P::from_words(*c)).collect(),
        }
    }

    pub(crate) fn to_chunks(&self) -> Vec<ChunkWords> {
        self.parts.iter().map(|p| *p.words_ref()).collect()
    }

    /// テーブルの末尾を超えている場合は`None`を返す。未定義の空のエントリは`Some`になるため、
    /// 区別には[`is_defined`](Self::is_defined)を使う
    pub fn get(&self, id: u16) -> Option<&P> {
        self.parts.get(usize::from(id))
    }

    /// その場でパーツを編集する。空のエントリにパーツを定義するときは、番号もパーツに書き込む
    /// [`put`](Self::put)を使う
    pub fn get_mut(&mut self, id: u16) -> Option<&mut P> {
        self.parts.get_mut(usize::from(id))
    }

    /// `id`番に`part`を格納し、元の内容を置き換える。エディタでは空いている番号を自由に
    /// 選べるため、`id`がテーブルの末尾を超えている場合は、間を空のパーツで補う
    ///
    /// パーツ番号0や、属性データがすべて0のパーツも受け付ける。新しいパーツを定義するときは、
    /// これらをエラーにする[`define_object_part`](crate::MapDocument::define_object_part)か
    /// [`define_map_part`](crate::MapDocument::define_map_part)を使う
    pub fn put(&mut self, id: u16, mut part: P) -> Result<(), EditError> {
        let index = usize::from(id);
        if index >= self.parts.len() {
            // 上限超過したファイルも編集できるように 置換は許可
            // （個数が増える場合のみ上限を適用）
            if index >= MAX_PARTS {
                return Err(EditError::TooManyParts);
            }
            self.parts
                .resize_with(index + 1, || P::from_words([0; CHUNK_WORDS]));
        }
        stamp_id(&mut part, id);
        self.parts[index] = part;
        Ok(())
    }

    /// パーツを末尾に追加し、その番号を返す。[`put`](Self::put)と同じく、属性データに
    /// パーツ番号を書き込み、内容は確認しない
    pub fn push(&mut self, mut part: P) -> Result<u16, EditError> {
        if self.parts.len() >= MAX_PARTS {
            return Err(EditError::TooManyParts);
        }
        let id = self.parts.len() as u16;
        stamp_id(&mut part, id);
        self.parts.push(part);
        Ok(id)
    }

    /// エントリの属性データをすべて0にして、未定義に戻す。他のパーツの番号は変わらない。`id`が
    /// テーブルの末尾を超えている場合は`false`を返す
    pub fn clear(&mut self, id: u16) -> bool {
        match self.parts.get_mut(usize::from(id)) {
            Some(p) => {
                *p = P::from_words([0; CHUNK_WORDS]);
                true
            }
            None => false,
        }
    }

    /// `id`番が定義済みかどうか。属性データがすべて0のエントリと、「何もない」ことを表す
    /// パーツ番号0は、未定義として扱う
    ///
    /// 番号だけが残ったパーツ（[`ObjectPart`]を参照）は、定義済みとして扱う
    pub fn is_defined(&self, id: u16) -> bool {
        id != 0
            && self
                .get(id)
                .is_some_and(|p| p.words_ref() != &[0; CHUNK_WORDS])
    }

    /// 小さい順に並べた、[定義済み](Self::is_defined)のパーツの番号
    pub fn defined_ids(&self) -> impl Iterator<Item = u16> + '_ {
        (0..self.parts.len())
            .map(|i| i as u16)
            .filter(|&id| self.is_defined(id))
    }

    /// 空のエントリも含む、すべてのパーツと番号
    pub fn iter(&self) -> impl Iterator<Item = (u16, &P)> {
        self.parts.iter().enumerate().map(|(i, p)| (i as u16, p))
    }

    /// エントリの数。パーツ番号0と空のエントリも含む
    pub fn len(&self) -> usize {
        self.parts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }
}

/// 属性データにパーツ番号を書き込む。属性データがすべて0のエントリは、未定義のまま残す。
/// オリジナルのマップ作成ツールは、パーツ番号が0でない最後のパーツまでを保存するため、番号が
/// ないと末尾のパーツが失われる
fn stamp_id<P: PartChunk>(part: &mut P, id: u16) {
    let words = part.words_mut_ref();
    if words.iter().any(|&w| w != 0) {
        words[W_ID] = id;
    }
}

/// [`PartTable`]が、格納しているパーツの属性データを読み書きするための内部実装
pub trait PartChunk {
    fn from_words(words: ChunkWords) -> Self;
    fn words_ref(&self) -> &ChunkWords;
    fn words_mut_ref(&mut self) -> &mut ChunkWords;
}

impl PartChunk for ObjectPart {
    fn from_words(words: ChunkWords) -> Self {
        ObjectPart::from_words(words)
    }
    fn words_ref(&self) -> &ChunkWords {
        &self.words
    }
    fn words_mut_ref(&mut self) -> &mut ChunkWords {
        &mut self.words
    }
}

impl PartChunk for MapPart {
    fn from_words(words: ChunkWords) -> Self {
        MapPart::from_words(words)
    }
    fn words_ref(&self) -> &ChunkWords {
        &self.words
    }
    fn words_mut_ref(&mut self) -> &mut ChunkWords {
        &mut self.words
    }
}
