use crate::codec::{self, DecodeOptions, RawMap, CHUNK_WORDS, CURRENT_VERSION, HEADER_WORDS};
use crate::coord::Point;
use crate::error::{EditError, ParseError};
use crate::header::*;
use crate::layer::Layer;
use crate::part::{MapPart, ObjectPart, PartTable};
use crate::player::Player;
use crate::strings::{StringTable, RESERVED_MESSAGES};
use alloc::vec;
use alloc::vec::Vec;

/// アイテムボックスに入るアイテムの数
pub const ITEM_SLOTS: usize = 12;
/// マップサイズ（1辺のマス数）の最大値
pub const MAX_MAP_SIZE: u16 = 1001;

const MIN_MAP_SIZE: u16 = 101;
const MAP_SIZE_STEP: u16 = 50;

/// WWAマップ
///
/// [`parse`](MapDocument::parse)で読み込み、[`to_bytes`](MapDocument::to_bytes)で保存用のバイト列に変換する。
/// ヘッダーとパーツの属性データのフィールドや、パーツの種類のうち、解釈できないものは
/// 読み込んだ値のまま保存する。ヘッダーにある大きさと個数は、保存時に実際のデータから求める
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapDocument {
    header: [u16; HEADER_WORDS],
    map_layer: Layer,
    object_layer: Layer,
    map_parts: PartTable<MapPart>,
    object_parts: PartTable<ObjectPart>,
    strings: StringTable,
}

impl Default for MapDocument {
    fn default() -> Self {
        Self::new()
    }
}

impl MapDocument {
    /// 101×101マスの空のマップ
    pub fn new() -> Self {
        let mut header = [0; HEADER_WORDS];
        header[W_VERSION] = CURRENT_VERSION.into();
        let tiles = usize::from(MIN_MAP_SIZE) * usize::from(MIN_MAP_SIZE);
        let layer = Layer::from_tiles(MIN_MAP_SIZE, vec![0; tiles]);
        let empty_part = [[0; codec::CHUNK_WORDS]];
        Self {
            header,
            map_layer: layer.clone(),
            object_layer: layer,
            map_parts: PartTable::from_chunks(&empty_part),
            object_parts: PartTable::from_chunks(&empty_part),
            strings: StringTable::new(),
        }
    }

    /// バージョン29〜31のマップファイルを、チェックサムを検証して読み込む
    ///
    /// バージョン29のファイルは変換されるため、[`version`](Self::version)は31になり、
    /// 保存もバージョン31で行う
    ///
    /// この変換により、背景がパーツ番号0のマスをプレーヤーが歩けなくなる。歩けるようにするには、
    /// マップの中でマクロ文`$oldmap=1`を実行する
    pub fn parse(bytes: &[u8]) -> Result<Self, ParseError> {
        Self::parse_with(bytes, &DecodeOptions::default())
    }

    /// オプションを指定して読み込む。
    /// [他のバージョンの読み込み](DecodeOptions::allow_unsupported_version)などに使う
    pub fn parse_with(bytes: &[u8], options: &DecodeOptions) -> Result<Self, ParseError> {
        let raw = codec::decode(bytes, options)?;

        let size = raw.header[W_MAP_SIZE];
        let strings = StringTable::parse(&raw.strings, raw.header[W_MESSAGE_COUNT])?;

        let mut header = raw.header;
        // チェックサムは保存時に再計算するため消去
        header[W_CHECKSUM] = 0;
        // 大きさと個数は保存時に実際のデータから求めるため消去
        for w in [
            W_MAP_PART_COUNT,
            W_OBJECT_PART_COUNT,
            W_MAP_SIZE,
            W_MESSAGE_COUNT,
        ] {
            header[w] = 0;
        }

        Ok(Self {
            header,
            map_layer: Layer::from_tiles(size, raw.map_tiles),
            object_layer: Layer::from_tiles(size, raw.object_tiles),
            map_parts: PartTable::from_chunks(&raw.map_chunks),
            object_parts: PartTable::from_chunks(&raw.object_chunks),
            strings,
        })
    }

    /// マップファイルのバイト列に変換する。圧縮とチェックサムの計算も行う
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut header = self.header;
        header[W_MAP_PART_COUNT] = self.map_parts.len() as u16;
        header[W_OBJECT_PART_COUNT] = self.object_parts.len() as u16;
        header[W_MAP_SIZE] = self.map_layer.size();
        header[W_MESSAGE_COUNT] = self.strings.message_count();

        codec::encode(&RawMap {
            header,
            map_tiles: self.map_layer.as_slice().to_vec(),
            object_tiles: self.object_layer.as_slice().to_vec(),
            map_chunks: self.map_parts.to_chunks(),
            object_chunks: self.object_parts.to_chunks(),
            strings: self.strings.encode(),
        })
    }

    /// 保存するときのマップ形式のバージョン
    pub fn version(&self) -> u8 {
        self.header[W_VERSION].to_le_bytes()[0]
    }

    /// マップサイズ。マップは正方形で、1辺のマス数で表す
    pub fn size(&self) -> u16 {
        self.map_layer.size()
    }

    /// マップサイズを変更する。既存のマスの座標は変わらず、増えたマスは空になる
    ///
    /// `size`は、101から[`MAX_MAP_SIZE`]まで50刻みとする。
    /// 縮小によって、置いてあるパーツ、初期位置、ゲームオーバー位置のいずれかがマップの外に
    /// 出る場合は、何も変更せずに失敗する
    pub fn resize(&mut self, size: u16) -> Result<(), EditError> {
        if !(MIN_MAP_SIZE..=MAX_MAP_SIZE).contains(&size)
            || !(size - MIN_MAP_SIZE).is_multiple_of(MAP_SIZE_STEP)
        {
            return Err(EditError::InvalidMapSize { size });
        }
        let player = self.player();
        let outside = [player.position, player.gameover_position]
            .iter()
            .map(|p| (p.x, p.y))
            .find(|&(x, y)| x >= size || y >= size)
            .or_else(|| self.map_layer.content_outside(size))
            .or_else(|| self.object_layer.content_outside(size));
        if let Some((x, y)) = outside {
            return Err(EditError::ResizeCutsContent { x, y });
        }
        self.map_layer.resize(size);
        self.object_layer.resize(size);
        Ok(())
    }

    /// プレーヤーが最初から持っているアイテムの物体番号
    ///
    /// ヘッダーのバイト60〜71に保存される。オリジナルのマップ作成ツールには編集機能がなく、
    /// すべて0で上書きされる
    pub fn initial_items(&self) -> [u8; ITEM_SLOTS] {
        core::array::from_fn(|i| self.header[W_ITEMS + i / 2].to_le_bytes()[i % 2])
    }

    /// [`initial_items`](Self::initial_items)を参照
    pub fn set_initial_items(&mut self, items: [u8; ITEM_SLOTS]) {
        for (i, pair) in items.as_chunks().0.iter().enumerate() {
            self.header[W_ITEMS + i] = u16::from_le_bytes(*pair);
        }
    }

    /// プレーヤーの初期状態
    pub fn player(&self) -> Player {
        Player {
            position: Point::new(self.header[W_PLAYER_X], self.header[W_PLAYER_Y]),
            gameover_position: Point::new(self.header[W_GAMEOVER_X], self.header[W_GAMEOVER_Y]),
            energy: self.header[W_ENERGY],
            strength: self.header[W_STRENGTH],
            defence: self.header[W_DEFENCE],
            gold: self.header[W_GOLD],
            energy_max: self.header[W_ENERGY_MAX],
        }
    }

    /// 初期位置かゲームオーバー位置がマップの外の場合は、何も変更せずに
    /// [`EditError::OutOfBounds`]を返す
    pub fn set_player(&mut self, player: &Player) -> Result<(), EditError> {
        let size = self.size();
        for p in [player.position, player.gameover_position] {
            if p.x >= size || p.y >= size {
                return Err(EditError::OutOfBounds {
                    x: p.x,
                    y: p.y,
                    size,
                });
            }
        }
        self.header[W_PLAYER_X] = player.position.x;
        self.header[W_PLAYER_Y] = player.position.y;
        self.header[W_GAMEOVER_X] = player.gameover_position.x;
        self.header[W_GAMEOVER_Y] = player.gameover_position.y;
        self.header[W_ENERGY] = player.energy;
        self.header[W_STRENGTH] = player.strength;
        self.header[W_DEFENCE] = player.defence;
        self.header[W_GOLD] = player.gold;
        self.header[W_ENERGY_MAX] = player.energy_max;
        Ok(())
    }

    /// 背景パーツの配置。`0`のマスには進入できない
    pub fn map_layer(&self) -> &Layer {
        &self.map_layer
    }

    pub fn map_layer_mut(&mut self) -> &mut Layer {
        &mut self.map_layer
    }

    /// 物体パーツの配置。`0`のマスには物体がない
    pub fn object_layer(&self) -> &Layer {
        &self.object_layer
    }

    pub fn object_layer_mut(&mut self) -> &mut Layer {
        &mut self.object_layer
    }

    /// 背景パーツの属性
    pub fn map_parts(&self) -> &PartTable<MapPart> {
        &self.map_parts
    }

    pub fn map_parts_mut(&mut self) -> &mut PartTable<MapPart> {
        &mut self.map_parts
    }

    /// 物体パーツの属性
    pub fn object_parts(&self) -> &PartTable<ObjectPart> {
        &self.object_parts
    }

    pub fn object_parts_mut(&mut self) -> &mut PartTable<ObjectPart> {
        &mut self.object_parts
    }

    /// すべての文字列。ワールド名、暗証番号、画像ファイル名、メッセージテーブルを含む
    pub fn strings(&self) -> &StringTable {
        &self.strings
    }

    pub fn strings_mut(&mut self) -> &mut StringTable {
        &mut self.strings
    }

    /// `id`番に物体パーツを定義し、その番号を返す。元の内容は置き換える。`id`が`None`の
    /// 場合は、テーブルの末尾の次の番号を使う
    ///
    /// `message`はパーツのメッセージで、メッセージテーブルに保存される。`None`の場合は`part`の
    /// メッセージ番号のままになり、空文字列の場合はメッセージがなくなる。`id`番のパーツに
    /// すでにメッセージがある場合は置き換える。ただし、他のパーツと共有している場合や、
    /// 予約された番号の場合は、置き換えずに追加する
    ///
    /// パーツ番号0は[`EditError::ReservedPartId`]、属性データがすべて0のパーツは
    /// [`EditError::EmptyPart`]になる。失敗した場合は、何も変更しない
    pub fn define_object_part(
        &mut self,
        id: Option<u16>,
        mut part: ObjectPart,
        message: Option<&str>,
    ) -> Result<u16, EditError> {
        let id = free_or_given_id(id, self.object_parts.len())?;
        let mut strings = None;
        if let Some(text) = message {
            let current = self.object_parts.get(id).map(|p| p.message_index());
            let (index, table) = self.with_message(current, text)?;
            part.set_message_index(index);
            strings = Some(table);
        }
        if part == ObjectPart::from_words([0; CHUNK_WORDS]) {
            return Err(EditError::EmptyPart);
        }
        self.object_parts.put(id, part)?;
        if let Some(strings) = strings {
            self.strings = strings;
        }
        Ok(id)
    }

    /// 背景パーツを定義する。[`define_object_part`](Self::define_object_part)を参照
    pub fn define_map_part(
        &mut self,
        id: Option<u16>,
        mut part: MapPart,
        message: Option<&str>,
    ) -> Result<u16, EditError> {
        let id = free_or_given_id(id, self.map_parts.len())?;
        let mut strings = None;
        if let Some(text) = message {
            let current = self.map_parts.get(id).map(|p| p.message_index());
            let (index, table) = self.with_message(current, text)?;
            part.set_message_index(index);
            strings = Some(table);
        }
        if part == MapPart::from_words([0; CHUNK_WORDS]) {
            return Err(EditError::EmptyPart);
        }
        self.map_parts.put(id, part)?;
        if let Some(strings) = strings {
            self.strings = strings;
        }
        Ok(id)
    }

    /// メッセージ番号が`current`のパーツに`text`を設定したときの、新しいメッセージ番号と
    /// 文字列のテーブルを返す
    fn with_message(
        &self,
        current: Option<u16>,
        text: &str,
    ) -> Result<(u16, StringTable), EditError> {
        let mut strings = self.strings.clone();
        if text.is_empty() {
            return Ok((0, strings));
        }
        let own = current.filter(|&index| {
            usize::from(index) >= RESERVED_MESSAGES
                && index < strings.message_count()
                && self.message_users(index) == 1
        });
        let index = match own {
            Some(index) => {
                strings.set_message(index, text)?;
                index
            }
            None => strings.add_message(text)?,
        };
        Ok((index, strings))
    }

    fn message_users(&self, index: u16) -> usize {
        let objects = self.object_parts.iter().map(|(_, p)| p.message_index());
        let maps = self.map_parts.iter().map(|(_, p)| p.message_index());
        objects.chain(maps).filter(|&i| i == index).count()
    }
}

fn free_or_given_id(id: Option<u16>, len: usize) -> Result<u16, EditError> {
    match id {
        Some(0) => Err(EditError::ReservedPartId),
        Some(id) => Ok(id),
        None => u16::try_from(len.max(1)).map_err(|_| EditError::TooManyParts),
    }
}
