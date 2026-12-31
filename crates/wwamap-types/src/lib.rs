//! WWAのマップのパーツなどを、Rust以外の言語と受け渡すための型と、その変換処理

#![no_std]

extern crate alloc;

/// すべてのフィールドが必須の構造体に`Deserialize`を実装する。deriveによる実装と違い、
/// 配列は受け付けない。`[120, 200]`を誤って位置として読み込まないためである
macro_rules! deserialize_object {
    ($name:ident { $($field:ident: $type:ty),* }) => {
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                #[derive(serde::Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Fields {
                    $($field: $type),*
                }
                struct Visitor;
                impl<'de> serde::de::Visitor<'de> for Visitor {
                    type Value = Fields;

                    fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                        f.write_str(concat!("an object with the fields" $(, " ", stringify!($field))*))
                    }

                    fn visit_map<A: serde::de::MapAccess<'de>>(
                        self,
                        map: A,
                    ) -> Result<Fields, A::Error> {
                        serde::Deserialize::deserialize(
                            serde::de::value::MapAccessDeserializer::new(map),
                        )
                    }
                }
                let Fields { $($field),* } =
                    d.deserialize_struct(stringify!($name), &[$(stringify!($field)),*], Visitor)?;
                Ok(Self { $($field),* })
            }
        }
    };
}

mod part;

pub use part::{
    define_part, AppearanceData, CoordData, ExtraWord, JumpData, PartData, PartLayer, PartLike,
};

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;
use serde::{Deserialize, Serialize};
use wwamap::{EditError, Language, Player, Point};

/// [`PartData`]をパーツに反映できないときに、[`define_part`]と[`PartLike::apply`]が返す
/// エラー。原因の説明と問題があるフィールドを指す
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// 問題のあるフィールドや要素。外側から順に並ぶ
    places: Vec<String>,
    cause: Cause,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Cause {
    Edit(EditError),
    Other { english: String, japanese: String },
}

impl Error {
    fn new(english: impl Into<String>, japanese: impl Into<String>) -> Self {
        Self {
            places: Vec::new(),
            cause: Cause::Other {
                english: english.into(),
                japanese: japanese.into(),
            },
        }
    }

    /// 問題のある場所を追加する
    fn within(mut self, place: impl fmt::Display) -> Self {
        self.places.insert(0, place.to_string());
        self
    }

    /// `Display`で表示される説明を、指定した言語で返す。先頭に、問題のあるフィールドの
    /// 名前を付ける
    pub fn message(&self, language: Language) -> String {
        let mut message = String::new();
        for place in &self.places {
            message += place;
            message += ": ";
        }
        message + &self.detail(language)
    }

    /// [`message`](Self::message)からフィールドの名前を除いた説明
    pub fn detail(&self, language: Language) -> String {
        match &self.cause {
            Cause::Edit(e) => e.message(language),
            Cause::Other { english, japanese } => match language {
                Language::Japanese => japanese.clone(),
                _ => english.clone(),
            },
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message(Language::English))
    }
}

impl core::error::Error for Error {}

impl From<EditError> for Error {
    fn from(e: EditError) -> Self {
        Self {
            places: Vec::new(),
            cause: Cause::Edit(e),
        }
    }
}

/// マップ上の座標か、画像ファイル内でのパーツの画像の位置。`x`は列、`y`は行を表し、
/// どちらも0から数える。単位はピクセルではなくマス
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct PointData {
    pub x: u16,
    pub y: u16,
}

deserialize_object!(PointData { x: u16, y: u16 });

impl From<Point> for PointData {
    fn from(p: Point) -> Self {
        Self { x: p.x, y: p.y }
    }
}

impl From<PointData> for Point {
    fn from(p: PointData) -> Self {
        Point::new(p.x, p.y)
    }
}

/// プレーヤーの初期状態。位置の単位はマスである
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlayerData {
    pub position: PointData,
    /// ゲームオーバー位置。生命力が0になったプレーヤーの移動先である
    pub gameover_position: PointData,
    pub energy: u16,
    pub strength: u16,
    pub defence: u16,
    pub gold: u16,
    /// 生命力上限。0は上限がないことを表す
    pub energy_max: u16,
}

impl From<Player> for PlayerData {
    fn from(p: Player) -> Self {
        Self {
            position: p.position.into(),
            gameover_position: p.gameover_position.into(),
            energy: p.energy,
            strength: p.strength,
            defence: p.defence,
            gold: p.gold,
            energy_max: p.energy_max,
        }
    }
}

impl From<PlayerData> for Player {
    fn from(p: PlayerData) -> Self {
        Self {
            position: p.position.into(),
            gameover_position: p.gameover_position.into(),
            energy: p.energy,
            strength: p.strength,
            defence: p.defence,
            gold: p.gold,
            energy_max: p.energy_max,
        }
    }
}
