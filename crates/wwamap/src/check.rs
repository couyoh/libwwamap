//! Linterのようにマップデータの問題を報告する

use crate::coord::SHEET_COLUMNS;
use crate::strings::RESERVED_MESSAGES;
use crate::{
    AppearLayer, Appearance, Coord, Language, Layer, MapDocument, MapKind, ObjectKind, Point,
    APPEAR_SLOTS, CELL_PX, ITEM_SLOTS,
};
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// ゲームは動く程度の問題
    Warning,
    /// ゲームが動かない可能性がある問題
    Error,
}

impl Severity {
    pub fn name(self, language: Language) -> &'static str {
        match self {
            Self::Warning => language.pick("warning", "警告"),
            Self::Error => language.pick("error", "エラー"),
        }
    }
}

/// 問題があるアイテムやパーツ
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    InitialItems,
    MapPart(u16),
    ObjectPart(u16),
}

impl Place {
    fn name(self, language: Language) -> String {
        match self {
            Self::InitialItems => language.pick("the initial item box", "初期アイテム").into(),
            Self::MapPart(id) => {
                language.pick(format!("background part {id}"), format!("背景パーツ{id}番"))
            }
            Self::ObjectPart(id) => {
                language.pick(format!("object part {id}"), format!("物体パーツ{id}番"))
            }
        }
    }
}

/// プレーヤー位置の種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerPosition {
    Start,
    GameOver,
}

impl PlayerPosition {
    fn name(self, language: Language) -> &'static str {
        match self {
            Self::Start => language.pick("start", "初期位置"),
            Self::GameOver => language.pick("game-over", "ゲームオーバー位置"),
        }
    }
}

/// [`MapDocument::check`]で見つかる問題。位置の単位はマスである
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// 画像ファイルが未設定
    NoImageFile,
    /// 初期位置またはゲームオーバー位置がマップ範囲外
    PositionOutside {
        position: PlayerPosition,
        x: u16,
        y: u16,
    },
    /// 未定義のパーツが`count`マスに置かれている。
    /// `x`と`y`は最初のマスの位置
    UndefinedPartPlaced {
        part: Place,
        count: usize,
        x: u16,
        y: u16,
    },
    /// 存在しないメッセージ`index`番を使用
    MissingMessage { place: Place, index: u16 },
    /// URLゲートに、リンク先のURLが未設定
    NoUrl { place: Place },
    /// 未定義の物体パーツ`id`番を使用
    UndefinedItem { place: Place, id: u16 },
    /// アイテムを指定する箇所で使っている物体パーツ`id`番が、アイテムではない
    NotAnItem { place: Place, id: u16 },
    /// 画像の位置が正しくない。位置はピクセル単位で、40の倍数、かつxは400未満でなければならない
    BadImage { place: Place, image: Point },
    /// ジャンプ先がマップ範囲外
    JumpOutside { place: Place },
    /// パーツの出現先がマップ範囲外
    AppearanceOutside { place: Place },
    /// パーツ`part`番の出現先が(0, 0)であるため出現しない
    AppearanceIgnored { place: Place, part: u16 },
    /// 出現パーツの種別`layer`が、物体（0）でも背景（1）でもない
    AppearanceUnknownLayer { place: Place, layer: u16 },
    /// 未定義のパーツ`part`番を出現させようとしている
    AppearanceUndefined { place: Place, part: u16 },
    /// 不明な種類`code`
    UnknownKind { place: Place, code: u16 },
    /// アイテムボックスへの格納位置`slot`が13以上のため、プレーヤーが持てない
    BadItemSlot { place: Place, slot: u16 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub severity: Severity,
    pub problem: Problem,
}

impl Issue {
    pub fn message(&self, language: Language) -> String {
        self.problem.message(language)
    }
}

impl fmt::Display for Issue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let language = Language::English;
        write!(
            f,
            "{}: {}",
            self.severity.name(language),
            self.message(language)
        )
    }
}

impl Problem {
    fn message(&self, language: Language) -> String {
        let name = |place: &Place| place.name(language);
        match self {
            Self::NoImageFile => language
                .pick("no image file is set, so the game can't start", "画像ファイル名が設定されていないため、ゲームを始められません")
                .into(),
            Self::PositionOutside { position, x, y } => language.pick(
                format!(
                    "the {} position ({x}, {y}) is outside the map, so the player can't be placed there",
                    position.name(language)
                ),
                format!("{} ({x}, {y}) がマップの外にあるため、プレーヤーを置けません", position.name(language)),
            ),
            Self::UndefinedPartPlaced { part, count, x, y } => language.pick(
                format!(
                    "undefined {} is placed on {count} cell(s), first at ({x}, {y})",
                    name(part)
                ),
                format!(
                    "未定義の{}が{count}マスに置かれています（最初は ({x}, {y})）",
                    name(part)
                ),
            ),
            Self::MissingMessage { place, index } => language.pick(
                format!("{} refers to missing message {index}", name(place)),
                format!(
                    "{}が、存在しないメッセージ{index}番を使っています",
                    name(place)
                ),
            ),
            Self::NoUrl { place } => language.pick(
                format!("{} has no URL in its message", name(place)),
                format!("{}に、リンク先のURLが設定されていません", name(place)),
            ),
            Self::UndefinedItem { place, id } => language.pick(
                format!("{} refers to undefined object part {id}", name(place)),
                format!("{}が、未定義の物体パーツ{id}番を使っています", name(place)),
            ),
            Self::NotAnItem { place, id } => language.pick(
                format!(
                    "{} requires object part {id}, which isn't an Item",
                    name(place)
                ),
                format!(
                    "{}が使っている物体パーツ{id}番は、アイテムではありません",
                    name(place)
                ),
            ),
            Self::BadImage { place, image } => language.pick(
                format!(
                    "{} has its image at pixel ({}, {}) and may not be shown correctly; expected multiples of 40 with x below 400",
                    name(place),
                    image.x,
                    image.y
                ),
                format!(
                    "{}の画像の位置 ({}, {}) が正しくないため、正しく表示されないことがあります（ピクセル単位で40の倍数、xは400未満）",
                    name(place),
                    image.x,
                    image.y
                ),
            ),
            Self::JumpOutside { place } => language.pick(
                format!("{} jumps to a position outside the map", name(place)),
                format!("{}のジャンプ先がマップの外です", name(place)),
            ),
            Self::AppearanceOutside { place } => language.pick(
                format!(
                    "{} places a part outside the map",
                    name(place)
                ),
                format!("{}によるパーツの出現先がマップの外です", name(place)),
            ),
            Self::AppearanceIgnored { place, part } => language.pick(
                format!(
                    "{} places part {part} at absolute (0, 0), which means an unused slot, so the part won't appear",
                    name(place)
                ),
                format!(
                    "{}によるパーツ{part}番の出現先 (0, 0) は未使用とみなされるため出現しません",
                    name(place)
                ),
            ),
            Self::AppearanceUnknownLayer { place, layer } => language.pick(
                format!("{} places a part on unknown layer {layer}", name(place)),
                format!("{}の出現パーツの種別{layer}は不明です", name(place)),
            ),
            Self::AppearanceUndefined { place, part } => language.pick(
                format!("{} places undefined part {part}", name(place)),
                format!("{}が、未定義のパーツ{part}番を出現させようとしています", name(place)),
            ),
            Self::UnknownKind { place, code } => language.pick(
                format!(
                    "{} has unknown kind {code}",
                    name(place)
                ),
                format!(
                    "{}の種類は不明（{code}）です",
                    name(place)
                ),
            ),
            Self::BadItemSlot { place, slot } => language.pick(
                format!(
                    "{} uses item box slot {slot}, but there are only {ITEM_SLOTS}, so it can't be picked up",
                    name(place)
                ),
                format!(
                    "{}のアイテムボックスへの格納位置{slot}番はないため、入手できません（枠は{ITEM_SLOTS}個）",
                    name(place)
                ),
            ),
        }
    }
}

const SHEET_WIDTH: u16 = SHEET_COLUMNS * CELL_PX;

struct Checker<'a> {
    doc: &'a MapDocument,
    issues: Vec<Issue>,
}

impl MapDocument {
    /// マップデータを検査する
    pub fn check(&self) -> Vec<Issue> {
        let mut c = Checker {
            doc: self,
            issues: Vec::new(),
        };
        c.general();
        c.placements(self.map_layer(), Place::MapPart, |id| {
            self.map_parts().is_defined(id)
        });
        c.placements(self.object_layer(), Place::ObjectPart, |id| {
            self.object_parts().is_defined(id)
        });
        c.map_parts();
        c.object_parts();
        c.issues.sort_by_key(|i| core::cmp::Reverse(i.severity));
        c.issues
    }
}

impl Checker<'_> {
    fn error(&mut self, problem: Problem) {
        self.issues.push(Issue {
            severity: Severity::Error,
            problem,
        });
    }

    fn warn(&mut self, problem: Problem) {
        self.issues.push(Issue {
            severity: Severity::Warning,
            problem,
        });
    }

    fn general(&mut self) {
        let strings = self.doc.strings();
        if strings.image_file().is_empty() {
            self.error(Problem::NoImageFile);
        }
        let player = self.doc.player();
        for (position, Point { x, y }) in [
            (PlayerPosition::Start, player.position),
            (PlayerPosition::GameOver, player.gameover_position),
        ] {
            if self.doc.map_layer().get(x, y).is_none() {
                self.error(Problem::PositionOutside { position, x, y });
            }
        }
        for id in self.doc.initial_items() {
            if id != 0 {
                self.item(Place::InitialItems, id.into(), true);
            }
        }
    }

    fn placements(
        &mut self,
        layer: &Layer,
        place: fn(u16) -> Place,
        defined: impl Fn(u16) -> bool,
    ) {
        let mut undefined: BTreeMap<u16, (usize, usize)> = BTreeMap::new();
        for (i, &id) in layer.as_slice().iter().enumerate() {
            if id != 0 {
                undefined.entry(id).or_insert((i, 0)).1 += 1;
            }
        }
        undefined.retain(|&id, _| !defined(id));
        for (id, (first, count)) in undefined {
            let size = usize::from(layer.size());
            self.error(Problem::UndefinedPartPlaced {
                part: place(id),
                count,
                x: (first % size) as u16,
                y: (first / size) as u16,
            });
        }
    }

    fn message(&mut self, place: Place, index: u16, required: bool) {
        let text = self.doc.strings().message(index);
        if text.is_none() && usize::from(index) >= RESERVED_MESSAGES {
            self.error(Problem::MissingMessage { place, index });
        } else if required && (index == 0 || text.is_none_or(|t| t.is_empty())) {
            self.error(Problem::NoUrl { place });
        }
    }

    fn item(&mut self, place: Place, id: u16, held: bool) {
        if id == 0 {
            return;
        }
        let parts = self.doc.object_parts();
        if !parts.is_defined(id) {
            self.error(Problem::UndefinedItem { place, id });
        } else if held && parts.get(id).map(|p| p.kind()) != Some(ObjectKind::Item) {
            self.warn(Problem::NotAnItem { place, id });
        }
    }

    fn image(&mut self, place: Place, image: Point) {
        if image.x >= SHEET_WIDTH
            || !image.x.is_multiple_of(CELL_PX)
            || !image.y.is_multiple_of(CELL_PX)
        {
            self.warn(Problem::BadImage { place, image });
        }
    }

    fn is_outside(&self, x: Coord, y: Coord) -> bool {
        let outside = |c| matches!(c, Coord::Absolute(n) if n >= self.doc.size());
        outside(x) || outside(y)
    }

    fn jump(&mut self, place: Place, (x, y): (Coord, Coord)) {
        if self.is_outside(x, y) {
            self.warn(Problem::JumpOutside { place });
        }
    }

    fn appearances(&mut self, place: Place, get: impl Fn(usize) -> Option<Appearance>) {
        for a in (0..APPEAR_SLOTS).filter_map(get) {
            let part = a.part;
            if a.is_unused() {
                if part != 0 {
                    self.warn(Problem::AppearanceIgnored { place, part });
                }
                continue;
            }
            if let AppearLayer::Unknown(layer) = a.layer {
                self.warn(Problem::AppearanceUnknownLayer { place, layer });
            }
            let defined = match a.layer {
                AppearLayer::Map => self.doc.map_parts().is_defined(part),
                // 背景以外はすべて物体として扱う
                AppearLayer::Object | AppearLayer::Unknown(_) => {
                    self.doc.object_parts().is_defined(part)
                }
            };
            if part != 0 && !defined {
                self.error(Problem::AppearanceUndefined { place, part });
            }
            if self.is_outside(a.x, a.y) {
                self.warn(Problem::AppearanceOutside { place });
            }
        }
    }

    fn map_parts(&mut self) {
        let parts = self.doc.map_parts();
        for (id, p) in parts.iter().filter(|&(id, _)| parts.is_defined(id)) {
            let place = Place::MapPart(id);
            self.message(place, p.message_index(), p.kind() == MapKind::UrlGate);
            self.image(place, p.image());
            self.appearances(place, |i| p.appearance(i));
            match p.kind() {
                MapKind::Street => self.item(place, p.item(), true),
                MapKind::LocalGate => self.jump(place, p.jump()),
                MapKind::Wall | MapKind::WorldGate | MapKind::UrlGate => {}
                MapKind::Unknown(code) => self.warn(Problem::UnknownKind { place, code }),
            }
        }
    }

    fn object_parts(&mut self) {
        let parts = self.doc.object_parts();
        for (id, p) in parts.iter().filter(|&(id, _)| parts.is_defined(id)) {
            let place = Place::ObjectPart(id);
            self.message(place, p.message_index(), p.kind() == ObjectKind::UrlGate);
            self.image(place, p.image());
            self.image(place, p.image_alt());
            self.appearances(place, |i| p.appearance(i));
            match p.kind() {
                ObjectKind::Door | ObjectKind::Buy => self.item(place, p.item(), true),
                ObjectKind::Monster | ObjectKind::Sell => self.item(place, p.item(), false),
                ObjectKind::Item if usize::from(p.number()) > ITEM_SLOTS => {
                    self.error(Problem::BadItemSlot {
                        place,
                        slot: p.number(),
                    });
                }
                ObjectKind::Random => {
                    for candidate in p.random_parts() {
                        self.item(place, candidate, false);
                    }
                }
                ObjectKind::LocalGate => self.jump(place, p.jump()),
                ObjectKind::Unknown(code) => self.warn(Problem::UnknownKind { place, code }),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::borrow::ToOwned;

    /// 説明文に含まれる数値が、別の言語でも同じであることを確認する
    #[test]
    fn japanese_messages_have_the_same_numbers() {
        let place = Place::ObjectPart(77);
        let (x, y, position) = (5, 6, PlayerPosition::GameOver);
        let problems = [
            Problem::NoImageFile,
            Problem::PositionOutside { position, x, y },
            Problem::UndefinedPartPlaced {
                part: Place::MapPart(8),
                count: 9,
                x,
                y,
            },
            Problem::MissingMessage { place, index: 5 },
            Problem::NoUrl { place },
            Problem::UndefinedItem { place, id: 5 },
            Problem::NotAnItem { place, id: 5 },
            Problem::BadImage {
                place,
                image: Point::new(5, 6),
            },
            Problem::JumpOutside { place },
            Problem::AppearanceOutside { place },
            Problem::AppearanceIgnored { place, part: 5 },
            Problem::AppearanceUnknownLayer { place, layer: 5 },
            Problem::AppearanceUndefined { place, part: 5 },
            Problem::UnknownKind { place, code: 55 },
            Problem::BadItemSlot { place, slot: 13 },
        ];
        let numbers = |text: &str| {
            let mut found: Vec<String> = text
                .split(|c: char| !c.is_ascii_digit())
                .filter(|n| !n.is_empty())
                .map(str::to_owned)
                .collect();
            found.sort();
            found
        };
        for problem in problems {
            let (en, ja) = (
                problem.message(Language::English),
                problem.message(Language::Japanese),
            );
            assert!(!ja.is_ascii(), "{ja}");
            assert_eq!(numbers(&en), numbers(&ja), "{en} / {ja}");
        }
    }
}
