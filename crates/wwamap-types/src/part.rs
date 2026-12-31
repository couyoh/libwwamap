use crate::{Error, PointData};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use wwamap::codec::CHUNK_WORDS;
use wwamap::{
    AppearLayer, Appearance, Coord, EditError, MapDocument, MapKind, MapPart, Movement, ObjectKind,
    ObjectPart, Point, Stat, APPEAR_SLOTS, CELL_PX, RANDOM_SLOTS,
};

// 属性データのオフセット（2バイト単位）。意味はwwamapの`ObjectPart`の説明にある表と同じ
const W_MODE: usize = 4;
/// 生命力から始まる、種類によって意味が変わる範囲の先頭
const W_STATS: usize = 10;
/// 出現パーツの先頭
const W_APPEAR: usize = 20;

/// 画像ファイルに横に並ぶ画像の数
const SHEET_COLUMNS: u16 = 10;

/// 既知のすべての種類の番号より大きい値
const KIND_CODE_LIMIT: u16 = 32;

/// パーツの種類によって意味が変わる値のオフセット
fn kind_words() -> impl Iterator<Item = usize> {
    core::iter::once(W_MODE).chain(W_STATS..W_APPEAR)
}

/// パーツのテーブルとレイヤーの種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartLayer {
    /// 物体。人物、アイテム、扉など。背景の上に描画される
    Object,
    /// 背景。道、壁、ジャンプゲートなど
    Map,
}

/// 対象の位置の1軸分。`{"type": "absolute", "value": 12}`はマップ上の座標、
/// `{"type": "relative", "value": -1}`は相対座標（最大100マス）、`{"type": "player"}`は
/// プレーヤーの位置を表す
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum CoordData {
    Absolute(u16),
    Relative(i32),
    Player,
}

impl From<Coord> for CoordData {
    fn from(c: Coord) -> Self {
        match c {
            Coord::Absolute(n) => Self::Absolute(n),
            Coord::Relative(n) => Self::Relative(n),
            Coord::Player => Self::Player,
        }
    }
}

impl From<CoordData> for Coord {
    fn from(c: CoordData) -> Self {
        match c {
            CoordData::Absolute(n) => Self::Absolute(n),
            CoordData::Relative(n) => Self::Relative(n),
            CoordData::Player => Self::Player,
        }
    }
}

/// LocalGateのジャンプ先。相対座標の基準はプレーヤーの位置である。`player`は指定できない
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct JumpData {
    pub x: CoordData,
    pub y: CoordData,
}

deserialize_object!(JumpData {
    x: CoordData,
    y: CoordData
});

/// 出現パーツ。相対座標の基準は、出現させる側のパーツがあるマスである
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct AppearanceData {
    /// 出現させるパーツの番号。0を指定するとマスが空になる
    pub part: u16,
    pub x: CoordData,
    pub y: CoordData,
    /// 0は物体レイヤー、1は背景レイヤーを表す
    pub layer: u16,
}

deserialize_object!(AppearanceData {
    part: u16,
    x: CoordData,
    y: CoordData,
    layer: u16
});

impl From<Appearance> for AppearanceData {
    fn from(a: Appearance) -> Self {
        Self {
            part: a.part,
            x: a.x.into(),
            y: a.y.into(),
            layer: a.layer.code(),
        }
    }
}

impl From<AppearanceData> for Appearance {
    fn from(a: AppearanceData) -> Self {
        Self {
            part: a.part,
            x: a.x.into(),
            y: a.y.into(),
            layer: AppearLayer::from_code(a.layer),
        }
    }
}

/// パーツの属性データのうち、専用のフィールドがない値。`word`は2バイト単位のオフセットを表す
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct ExtraWord {
    pub word: u8,
    pub value: u16,
}

deserialize_object!(ExtraWord {
    word: u8,
    value: u16
});

/// パーツの属性。パーツの定義と変更に使う。省略したフィールドは変更しない
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct PartData {
    /// パーツの番号。レイヤーにパーツを置くときに使う
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u16>,
    /// 物体パーツ: Normal、Message、UrlGate、Status、Item、Door、Monster、Score、Sell、
    /// Buy、Random、Select、LocalGate。背景パーツ: Street、Wall、LocalGate、WorldGate、
    /// UrlGate。種類を変えた場合、種類によって意味が変わるフィールドは初期化される
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(type = "ObjectPartKind | MapPartKind"))]
    pub kind: Option<String>,
    /// 種類を表す数値。`kind`が"Unknown"のときだけ必要である
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind_code: Option<u16>,
    /// パーツのメッセージ。長さの上限は、全角だけの場合は754文字、半角だけの場合は1500文字で
    /// ある。""を指定すると削除する。メッセージテーブルに保存され、`messageIndex`もそれに
    /// 合わせて設定される
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// メッセージテーブルの番号。0はメッセージがないことを表す。通常は`message`を使う
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_index: Option<u16>,
    /// 画像ファイル内での、パーツの画像の位置。ピクセルではなく、0から数えた列（x、
    /// 0〜9）と行（y）で表す
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<PointData>,
    /// 物体のアニメーションの2コマ目。形式は`image`と同じで、(0, 0)は2コマ目が
    /// ないことを表す
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_alt: Option<PointData>,
    /// アイテムの物体番号。意味は種類によって異なる。Door: 対応するアイテム（鍵）。
    /// Monster: モンスターの所持アイテム。倒すと落とす。Sell: 売るアイテム。プレーヤーに
    /// 渡す。Buy: 買うアイテム。プレーヤーから受け取る。Street: 反応するアイテム。
    /// プレーヤーが持っているときだけ作動する
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<u16>,
    /// MessageとStreet: 待ち時間（0.1秒単位）。Item: アイテムボックスへの格納位置
    /// （1〜12）。0は最初の空きを表す。Door: 通行区分。1の場合は鍵がなくても通り抜けられる
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<u16>,
    /// サウンド番号。`<number>.au`を再生する。0は効果音なし、99は背景音楽の停止を表す
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<u16>,
    /// LocalGate専用
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jump: Option<JumpData>,
    /// 出現パーツ。最大10個で、残りは消去される。Selectでは、最初の5個を
    /// 「はい」、最後の5個を「いいえ」のときに適用する
    #[serde(skip_serializing_if = "Option::is_none")]
    pub appearances: Option<Vec<AppearanceData>>,
    /// 物体専用。Normal: 通行区分。1の場合は通り抜けられる。Door: 扉の種類。1の場合は鍵が
    /// なくならない。Item: 使用属性。0は使用できないアイテム、1はアイテムボックスでクリック
    /// すると使ってなくなるもの、2はクリックして使ってもなくならないものを表す
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<u16>,
    /// 物体専用（`strength`、`defence`、`gold`も同じ）。Monster: モンスターの生命力。
    /// StatusとSell: プレーヤーの生命力に加える値（-30000までの負の値も指定できる）。
    /// Score: プレーヤーの生命力に掛ける値。`strength`、`defence`、`gold`でも同じように
    /// 掛け、その合計がスコアになる
    #[serde(skip_serializing_if = "Option::is_none")]
    pub energy: Option<i32>,
    /// Monster: モンスターの攻撃力。Status: プレーヤーの攻撃力に加える値（負の値も
    /// 指定できる）。Sell: 加える値。Item: 持っている間だけ加わる値。
    /// Score: プレーヤーの攻撃力に掛ける値
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strength: Option<i32>,
    /// 意味は`strength`と同様で、防御力が対象になる
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defence: Option<i32>,
    /// Monster: 倒すと得られる金額。Status: プレーヤーの所持金に加える値（負の値も
    /// 指定できる）。Sell: 販売金額。プレーヤーが支払う。Buy: 買い取り金額。プレーヤーが
    /// 受け取る。Score: プレーヤーの所持金に掛ける値
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gold: Option<i32>,
    /// 物体専用の動作属性。0の場合は静止し、1の場合はプレーヤーを追尾する。2の場合は逃げ、
    /// 3の場合はうろうろする
    #[serde(skip_serializing_if = "Option::is_none")]
    pub movement: Option<u16>,
    /// Random専用。選択するパーツの物体番号を10個指定する。ゲームの開始時か、
    /// 途中で出現したときに、このうち1つに置き換わる。0は何も置かないことを表す
    #[serde(skip_serializing_if = "Option::is_none")]
    pub random_parts: Option<Vec<u16>>,
    /// 上のフィールドで表せない、属性データの値。通常は使わない
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_words: Option<Vec<ExtraWord>>,
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for wwamap::ObjectPart {}
    impl Sealed for wwamap::MapPart {}
}

/// パーツと[`PartData`]を相互に変換する
pub trait PartLike: sealed::Sealed + Sized {
    /// `id`、`message`、`extraWords`を除く、パーツの種類に該当するすべてのフィールド
    fn to_data(&self) -> PartData;

    /// 値のあるフィールドを反映する。`id`と`message`は、反映にマップ全体が必要なため
    /// 対象外である（[`define_part`]を参照）。失敗した場合は、一部のフィールドだけが
    /// 変更された状態になることがある
    fn apply(&mut self, data: &PartData) -> Result<(), Error>;
}

/// ピクセル位置に対応する列と行。`image`に設定できない位置の場合は`None`を返す
fn image_cell(p: Point) -> Option<PointData> {
    let cell = PointData {
        x: p.x / CELL_PX,
        y: p.y / CELL_PX,
    };
    image_pixels(cell).ok().filter(|&q| q == p).map(|_| cell)
}

/// [`image_cell`]の逆
fn image_pixels(cell: PointData) -> Result<Point, Error> {
    if cell.x >= SHEET_COLUMNS {
        let max = SHEET_COLUMNS - 1;
        return Err(Error::new(
            format!("x must be a column from 0 to {max}, not pixels"),
            format!("xは、ピクセルではなく列の番号（0〜{max}）で指定してください"),
        ));
    }
    let y = cell.y.checked_mul(CELL_PX).ok_or_else(|| {
        let max = u16::MAX / CELL_PX;
        Error::new(
            format!("y must be a row from 0 to {max}"),
            format!("yは、行の番号（0〜{max}）で指定してください"),
        )
    })?;
    Ok(Point::new(cell.x * CELL_PX, y))
}

macro_rules! part_like {
    ($part:ty, $kind:ident, $read:ident, $apply:ident) => {
        impl PartLike for $part {
            fn to_data(&self) -> PartData {
                let kind = self.kind();
                let mut data = PartData {
                    kind: Some(kind.name().into()),
                    kind_code: matches!(kind, $kind::Unknown(_)).then(|| kind.code()),
                    message_index: Some(self.message_index()),
                    image: image_cell(self.image()),
                    image_alt: image_cell(self.image_alt()),
                    item: Some(self.item()),
                    number: Some(self.number()),
                    sound: Some(self.sound()),
                    jump: (kind == $kind::LocalGate).then(|| {
                        let (x, y) = self.jump();
                        JumpData {
                            x: x.into(),
                            y: y.into(),
                        }
                    }),
                    appearances: Some(
                        (0..APPEAR_SLOTS)
                            .filter_map(|i| self.appearance(i))
                            .map(Into::into)
                            .collect(),
                    ),
                    ..PartData::default()
                };
                $read(self, &mut data);
                data
            }

            fn apply(&mut self, data: &PartData) -> Result<(), Error> {
                if let Some(name) = &data.kind {
                    let kind = parse_kind(
                        name,
                        data.kind_code,
                        $kind::from_code,
                        |k| k.name(),
                        |k| k.code(),
                        |k| matches!(k, $kind::Unknown(_)),
                    )?;
                    if kind != self.kind() {
                        for w in kind_words() {
                            self.words_mut()[w] = 0;
                        }
                        self.set_kind(kind);
                    }
                } else if data.kind_code.is_some() {
                    return Err(Error::new(
                        "kindCode needs kind \"Unknown\"",
                        "kindCodeは、kindが\"Unknown\"のときだけ指定できます",
                    ));
                }
                if let Some(v) = data.message_index {
                    self.set_message_index(v);
                }
                if let Some(p) = data.image {
                    self.set_image(image_pixels(p).map_err(|e| e.within("image"))?);
                }
                if let Some(p) = data.image_alt {
                    self.set_image_alt(image_pixels(p).map_err(|e| e.within("imageAlt"))?);
                }
                $apply(self, data)?;
                if let Some(v) = data.item {
                    self.set_item(v)
                        .map_err(|e| Error::from(e).within("item"))?;
                }
                if let Some(v) = data.number {
                    self.set_number(v);
                }
                if let Some(v) = data.sound {
                    self.set_sound(v);
                }
                if let Some(j) = data.jump {
                    if self.kind() != $kind::LocalGate {
                        return Err(not_for_kind("jump"));
                    }
                    self.set_jump(j.x.into(), j.y.into())
                        .map_err(|e| Error::from(e).within("jump"))?;
                }
                if let Some(list) = &data.appearances {
                    if list.len() > APPEAR_SLOTS {
                        let len = list.len();
                        return Err(Error::new(
                            format!("appearances has {len} entries (max {APPEAR_SLOTS})"),
                            format!("出現パーツが{len}個あります（上限は{APPEAR_SLOTS}個）"),
                        ));
                    }
                    for i in 0..APPEAR_SLOTS {
                        let a = list.get(i).map_or(Appearance::EMPTY, |&a| a.into());
                        self.set_appearance(i, a)
                            .map_err(|e| Error::from(e).within(format!("appearances[{i}]")))?;
                    }
                }
                for w in data.extra_words.iter().flatten() {
                    *self
                        .words_mut()
                        .get_mut(usize::from(w.word))
                        .ok_or_else(|| {
                            Error::new(
                                format!("word must be below {CHUNK_WORDS}"),
                                format!("wordは{CHUNK_WORDS}未満にしてください"),
                            )
                            .within("extraWords")
                        })? = w.value;
                }
                Ok(())
            }
        }
    };
}

part_like!(ObjectPart, ObjectKind, read_object, apply_object);
part_like!(MapPart, MapKind, read_map, apply_map);

fn not_for_kind(field: &str) -> Error {
    Error::from(EditError::NotApplicable).within(field)
}

fn parse_kind<K: Copy>(
    name: &str,
    code: Option<u16>,
    from_code: impl Fn(u16) -> K,
    name_of: impl Fn(&K) -> &'static str,
    code_of: impl Fn(&K) -> u16,
    is_unknown: impl Fn(&K) -> bool,
) -> Result<K, Error> {
    if name == "Unknown" {
        return code.map(from_code).filter(is_unknown).ok_or_else(|| {
            Error::new(
                "kind \"Unknown\" needs an unknown kindCode",
                "kindが\"Unknown\"のときは、未知のkindCodeが必要です",
            )
        });
    }
    let known = || {
        (0..KIND_CODE_LIMIT)
            .map(&from_code)
            .filter(|k| !is_unknown(k))
    };
    let kind = known().find(|k| name_of(k) == name).ok_or_else(|| {
        let names: Vec<&str> = known().map(|k| name_of(&k)).collect();
        let names = names.join(", ");
        Error::new(
            format!("unknown kind {name:?} (expected one of {names})"),
            format!("種類{name:?}はありません（使えるのは {names}）"),
        )
    })?;
    if code.is_some_and(|c| c != code_of(&kind)) {
        return Err(Error::new(
            format!("kindCode doesn't match kind {name:?}"),
            format!("kindCodeが種類{name:?}と合いません"),
        ));
    }
    Ok(kind)
}

fn read_map(_: &MapPart, _: &mut PartData) {}

fn apply_map(_: &mut MapPart, d: &PartData) -> Result<(), Error> {
    let stats = [d.energy, d.strength, d.defence, d.gold];
    if d.mode.is_some()
        || d.movement.is_some()
        || d.random_parts.is_some()
        || stats.iter().any(Option::is_some)
    {
        return Err(Error::new(
            "mode, movement, randomParts, energy, strength, defence and gold are for object parts only",
            "mode, movement, randomParts, energy, strength, defence, goldは物体パーツ専用です",
        ));
    }
    Ok(())
}

fn read_object(p: &ObjectPart, d: &mut PartData) {
    use ObjectKind::{LocalGate, Random};
    d.mode = Some(p.mode());
    if p.kind() == Random {
        // ランダム選択の候補が、これらのフィールドのオフセットをすべて使う
        (d.item, d.number, d.sound) = (None, None, None);
        d.random_parts = Some(p.random_parts().to_vec());
        return;
    }
    let stat = |s| Some(p.signed_stat(s).unwrap_or_else(|| i32::from(p.stat(s))));
    d.energy = stat(Stat::Energy);
    d.strength = stat(Stat::Strength);
    d.defence = stat(Stat::Defence);
    d.gold = stat(Stat::Gold);
    // ジャンプゲートではジャンプ先を表す
    d.movement = (p.kind() != LocalGate).then(|| p.movement().code());
}

fn apply_object(p: &mut ObjectPart, d: &PartData) -> Result<(), Error> {
    use ObjectKind::{LocalGate, Random};
    let kind = p.kind();
    if let Some(v) = d.mode {
        p.set_mode(v);
    }
    if kind == Random && (d.item.is_some() || d.number.is_some() || d.sound.is_some()) {
        return Err(not_for_kind("item, number, sound"));
    }
    for (name, stat, value) in [
        ("energy", Stat::Energy, d.energy),
        ("strength", Stat::Strength, d.strength),
        ("defence", Stat::Defence, d.defence),
        ("gold", Stat::Gold, d.gold),
    ] {
        let Some(value) = value else { continue };
        if kind == Random {
            return Err(not_for_kind(name));
        }
        if p.is_signed_stat(stat) {
            p.set_signed_stat(stat, value)
                .map_err(|e| Error::from(e).within(name))?;
        } else {
            let value = u16::try_from(value).map_err(|_| {
                Error::from(EditError::ValueOutOfRange {
                    value,
                    min: 0,
                    max: u16::MAX.into(),
                })
                .within(name)
            })?;
            p.set_stat(stat, value);
        }
    }
    if let Some(v) = d.movement {
        if matches!(kind, Random | LocalGate) {
            return Err(not_for_kind("movement"));
        }
        p.set_movement(Movement::from_code(v));
    }
    if let Some(ids) = &d.random_parts {
        let ids: [u16; RANDOM_SLOTS] = ids.as_slice().try_into().map_err(|_| {
            Error::new(
                format!("randomParts must have exactly {RANDOM_SLOTS} entries"),
                format!("randomPartsには、{RANDOM_SLOTS}個の番号が必要です"),
            )
        })?;
        p.set_random_parts(ids)
            .map_err(|e| Error::from(e).within("randomParts"))?;
    }
    Ok(())
}

/// パーツを作成または変更し、その番号を返す
///
/// 既存のパーツの場合は、値のあるフィールドだけを変更する。新しいパーツには種類が
/// 必要である。番号、メッセージ、空のパーツの扱いは[`MapDocument::define_object_part`]と
/// 同じである
///
/// 失敗した場合は、何も変更しない
pub fn define_part(doc: &mut MapDocument, layer: PartLayer, data: &PartData) -> Result<u16, Error> {
    if data.message.is_some() && data.message_index.is_some() {
        return Err(Error::new(
            "give either message or messageIndex, not both",
            "messageとmessageIndexは、どちらか一方だけを指定してください",
        ));
    }
    macro_rules! define {
        ($table:ident, $define:ident, $part:ty) => {{
            let defined = |id| doc.$table().is_defined(id);
            // パーツ番号0は種類がなくても通し、下の`$define`でエラーにする
            if data.kind.is_none() && data.id != Some(0) && !data.id.is_some_and(defined) {
                return Err(Error::new(
                    "a new part needs a kind",
                    "新しいパーツには種類が必要です",
                ));
            }
            let current = data.id.and_then(|id| doc.$table().get(id)).cloned();
            let mut part = current.unwrap_or_else(|| <$part>::from_words([0; CHUNK_WORDS]));
            part.apply(data)?;
            Ok(doc.$define(data.id, part, data.message.as_deref())?)
        }};
    }
    match layer {
        PartLayer::Object => define!(object_parts, define_object_part, ObjectPart),
        PartLayer::Map => define!(map_parts, define_map_part, MapPart),
    }
}
