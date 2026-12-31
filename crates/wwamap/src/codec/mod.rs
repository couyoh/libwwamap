//! マップファイルのデコードとエンコード
//!
//! デコードでは展開とチェックサムの検証を行い、データをヘッダーや配置、パーツなどに分割する。
//! 各値の解釈はモデル層（[`crate::MapDocument`]）で行う
//!
//! ファイルの構造:
//!
//! ```text
//! [RLEデータ + 終端 00 00 00]
//! [文字列部: NULで区切ったUTF-16LEの文字列]
//! ```
//!
//! 展開後のデータの構造（1辺 = マップの1辺のマス数。数値はリトルエンディアン）:
//!
//! ```text
//! [ヘッダー: 90バイト。先頭2バイトはチェックサム]
//! [背景の配置: 1辺×1辺×2バイト][物体の配置: 1辺×1辺×2バイト]
//! [背景パーツ: 各120バイト][物体パーツ: 各120バイト]
//! ```
//!
//! バージョン29以前のファイルは構造が異なるため、読み込み時に上の構造へ変換する

mod legacy;
mod rle;

use crate::error::ParseError;
use crate::header::{W_MAP_PART_COUNT, W_MAP_SIZE, W_OBJECT_PART_COUNT};
use alloc::vec::Vec;

/// 先頭のチェックサムを含むヘッダーの長さ（u16単位）
pub const HEADER_WORDS: usize = 45;
/// パーツ1つ分の属性データの長さ（u16単位）
pub const CHUNK_WORDS: usize = 60;

/// 現在のバージョン
pub(crate) const CURRENT_VERSION: u8 = 31;
/// 一つ前のバージョン
const LEGACY_VERSION: u8 = 29;

/// パーツ1つ分の属性データ。構成は[`crate::ObjectPart`]を参照
pub type ChunkWords = [u16; CHUNK_WORDS];

/// マップファイルの構造
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawMap {
    /// ヘッダー全体。`header[0]`はチェックサムで、書き出すときに再計算する
    pub header: [u16; HEADER_WORDS],
    pub map_tiles: Vec<u16>,
    pub object_tiles: Vec<u16>,
    pub map_chunks: Vec<ChunkWords>,
    pub object_chunks: Vec<ChunkWords>,
    /// UTF-16
    pub strings: Vec<u16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeOptions {
    /// チェックサムを検証するかどうか（既定値: `true`）
    pub validate_checksum: bool,
    /// 展開後の大きさの上限（既定値: 64MiB）
    pub max_decompressed_size: usize,
    /// バージョン29〜31以外でも読み込むかどうか（既定値: `false`）。読み込まない場合は、
    /// [`ParseError::UnsupportedVersion`]になる
    ///
    /// バージョン28以下は、構造が29と異なり、正しく読み込めない可能性がある。
    /// バージョン32以上は、構造が31と同じであると仮定する
    pub allow_unsupported_version: bool,
}

impl Default for DecodeOptions {
    fn default() -> Self {
        Self {
            validate_checksum: true,
            max_decompressed_size: 64 << 20,
            allow_unsupported_version: false,
        }
    }
}

fn split_checked(data: &[u8], mid: usize) -> Result<(&[u8], &[u8]), ParseError> {
    data.split_at_checked(mid).ok_or(ParseError::TooShort {
        length: data.len(),
        least: mid,
    })
}

fn words_of(bytes: &[u8]) -> Vec<u16> {
    let (pairs, _) = bytes.as_chunks();
    pairs.iter().map(|&b| u16::from_le_bytes(b)).collect()
}

fn push_word_bytes(out: &mut Vec<u8>, words: &[u16]) {
    for w in words {
        out.extend_from_slice(&w.to_le_bytes());
    }
}

/// マップファイルを[`RawMap`]へ変換する
pub fn decode(data: &[u8], options: &DecodeOptions) -> Result<RawMap, ParseError> {
    let (decompressed, used) = rle::decompress(data, options.max_decompressed_size)?;
    let string_bytes = &data[used..];

    let &[c0, c1, version] = decompressed.first_chunk().ok_or(ParseError::TooShort {
        length: decompressed.len(),
        least: 3,
    })?;
    if !(LEGACY_VERSION..=CURRENT_VERSION).contains(&version) && !options.allow_unsupported_version
    {
        return Err(ParseError::UnsupportedVersion { version });
    }
    // バージョン29より前では、チェックサムの代わりに定数が保存
    if options.validate_checksum && version >= LEGACY_VERSION {
        let stored = u16::from_le_bytes([c0, c1]);
        let actual = rle::checksum(&decompressed);
        if stored != actual {
            return Err(ParseError::ChecksumMismatch { stored, actual });
        }
    }
    if version <= LEGACY_VERSION {
        return legacy::convert(version, &decompressed, string_bytes);
    }

    let (header_bytes, rest) = split_checked(&decompressed, HEADER_WORDS * 2)?;
    let mut header = [0u16; HEADER_WORDS];
    header.copy_from_slice(&words_of(header_bytes));

    // マップサイズの2乗はu16の範囲を超えるため、usizeで計算する
    let size = usize::from(header[W_MAP_SIZE]);
    let tile_bytes = size * size * 2;
    let (map_tile_bytes, rest) = split_checked(rest, tile_bytes)?;
    let (object_tile_bytes, rest) = split_checked(rest, tile_bytes)?;

    let (map_chunk_bytes, rest) = split_checked(
        rest,
        usize::from(header[W_MAP_PART_COUNT]) * CHUNK_WORDS * 2,
    )?;
    let (object_chunk_bytes, _slack) = split_checked(
        rest,
        usize::from(header[W_OBJECT_PART_COUNT]) * CHUNK_WORDS * 2,
    )?;

    let chunks_of = |bytes: &[u8]| words_of(bytes).as_chunks().0.to_vec();

    Ok(RawMap {
        header,
        map_tiles: words_of(map_tile_bytes),
        object_tiles: words_of(object_tile_bytes),
        map_chunks: chunks_of(map_chunk_bytes),
        object_chunks: chunks_of(object_chunk_bytes),
        strings: words_of(string_bytes),
    })
}

/// [`RawMap`]をマップファイルのバイト列へ変換する。
/// チェックサムは再計算するため、保存されていたチェックサムは無視する
pub fn encode(raw: &RawMap) -> Vec<u8> {
    let mut block = Vec::with_capacity(
        HEADER_WORDS * 2
            + raw.map_tiles.len() * 2
            + raw.object_tiles.len() * 2
            + (raw.map_chunks.len() + raw.object_chunks.len()) * CHUNK_WORDS * 2,
    );
    push_word_bytes(&mut block, &raw.header);
    push_word_bytes(&mut block, &raw.map_tiles);
    push_word_bytes(&mut block, &raw.object_tiles);
    for chunk in raw.map_chunks.iter().chain(&raw.object_chunks) {
        push_word_bytes(&mut block, chunk);
    }
    let checksum = rle::checksum(&block);
    block[..2].copy_from_slice(&checksum.to_le_bytes());

    let mut out = rle::compress(&block);
    push_word_bytes(&mut out, &raw.strings);
    out
}
