//! バージョン29以前のマップデータを、現在の構造に変換する。
//! [`DecodeOptions::allow_unsupported_version`](super::DecodeOptions)も参照

use super::{
    split_checked, words_of, ChunkWords, RawMap, CHUNK_WORDS, CURRENT_VERSION, HEADER_WORDS,
    LEGACY_VERSION,
};
use crate::coord::{PLAYER_CODE, RELATIVE_BASE};
use crate::error::ParseError;
use crate::header::*;
use crate::part::{MapKind, ObjectKind, APPEAR_WORDS, W_APPEAR, W_JUMP_X, W_JUMP_Y, W_TYPE};
use crate::strings::{password, EXTENDED_MESSAGES};
use alloc::vec;
use alloc::vec::Vec;

const LEGACY_CHUNK_WORDS: usize = 40;
const LEGACY_MESSAGES: usize = 400;
/// 変換後のマップサイズ
const SIZE: usize = 101;

const HEADER_BYTES: usize = 90;
const HEADER_BYTES_BEFORE_29: usize = 100;
const SIZE_BEFORE_28: usize = 71;

// 現在のバージョンとオフセットが異なるヘッダーのフィールド
const B_MAP_PART_COUNT: usize = 3;
const B_OBJECT_PART_COUNT: usize = 4;
const B_PLAYER_X: usize = 5;
const B_PLAYER_Y: usize = 6;
const B_GAMEOVER_X: usize = 18;
const B_GAMEOVER_Y: usize = 19;
const B_ITEMS: usize = 20;

/// 座標の絶対指定の最大値。これより大きい値は相対指定を表す
const ABSOLUTE_MAX: u16 = 100;
const LEGACY_RELATIVE_BASE: u16 = 160;
const LEGACY_PLAYER_CODE: u8 = 250;

pub(super) fn convert(version: u8, data: &[u8], string_bytes: &[u8]) -> Result<RawMap, ParseError> {
    let tiles_at = if version == LEGACY_VERSION {
        HEADER_BYTES
    } else {
        HEADER_BYTES_BEFORE_29
    };
    let size = if version < 28 { SIZE_BEFORE_28 } else { SIZE };

    let (old, rest) = split_checked(data, tiles_at)?;
    let (map_tiles, rest) = split_checked(rest, size * size)?;
    let (object_tiles, rest) = split_checked(rest, size * size)?;
    let (map_count, object_count) = (
        usize::from(old[B_MAP_PART_COUNT]),
        usize::from(old[B_OBJECT_PART_COUNT]),
    );
    let chunk_bytes = LEGACY_CHUNK_WORDS * 2;
    let (map_chunks, rest) = split_checked(rest, map_count * chunk_bytes)?;
    let (object_chunks, _slack) = split_checked(rest, object_count * chunk_bytes)?;

    let mut header = [0u16; HEADER_WORDS];
    header[W_VERSION] = CURRENT_VERSION.into();
    let old_word = |at: usize| u16::from_le_bytes([old[at], old[at + 1]]);
    for w in [W_ENERGY, W_STRENGTH, W_DEFENCE, W_GOLD, W_ENERGY_MAX] {
        header[w] = old_word(w * 2);
    }
    header[W_MAP_PART_COUNT] = map_count as u16;
    header[W_OBJECT_PART_COUNT] = object_count as u16;
    header[W_PLAYER_X] = old[B_PLAYER_X].into();
    header[W_PLAYER_Y] = old[B_PLAYER_Y].into();
    header[W_GAMEOVER_X] = old[B_GAMEOVER_X].into();
    header[W_GAMEOVER_Y] = old[B_GAMEOVER_Y].into();
    header[W_MAP_SIZE] = SIZE as u16;
    header[W_MESSAGE_COUNT] = LEGACY_MESSAGES as u16;
    for (i, word) in header[W_ITEMS..W_ITEMS_END].iter_mut().enumerate() {
        *word = old_word(B_ITEMS + i * 2);
    }

    Ok(RawMap {
        header,
        map_tiles: convert_tiles(map_tiles, size),
        object_tiles: convert_tiles(object_tiles, size),
        map_chunks: convert_chunks(map_chunks, MapKind::LocalGate.code()),
        object_chunks: convert_chunks(object_chunks, ObjectKind::LocalGate.code()),
        strings: convert_strings(version, string_bytes)?,
    })
}

/// マスデータを1バイトから2バイトに拡張し、右端と下端に空のマスを追加する
fn convert_tiles(tiles: &[u8], size: usize) -> Vec<u16> {
    let mut out = vec![0; SIZE * SIZE];
    let (rows, _) = out.as_chunks_mut::<SIZE>();
    for (new, old) in rows.iter_mut().zip(tiles.chunks_exact(size)) {
        for (n, &o) in new.iter_mut().zip(old) {
            *n = o.into();
        }
    }
    out
}

fn convert_chunks(bytes: &[u8], local_gate: u16) -> Vec<ChunkWords> {
    let relative = |n: u16| {
        if n > ABSOLUTE_MAX {
            n.saturating_add(RELATIVE_BASE - LEGACY_RELATIVE_BASE)
        } else {
            n
        }
    };
    let appear_coord = |n: u8| {
        if n == LEGACY_PLAYER_CODE {
            PLAYER_CODE
        } else {
            relative(n.into())
        }
    };

    let words = words_of(bytes);
    let (chunks, _) = words.as_chunks::<LEGACY_CHUNK_WORDS>();
    chunks
        .iter()
        .map(|old| {
            let mut new = [0; CHUNK_WORDS];
            new[..W_APPEAR].copy_from_slice(&old[..W_APPEAR]);
            // 出現パーツ
            let (slots, _) = new[W_APPEAR..].as_chunks_mut::<APPEAR_WORDS>();
            for (slot, &[a, b]) in slots.iter_mut().zip(old[W_APPEAR..].as_chunks().0) {
                let [part, layer] = a.to_le_bytes();
                let [x, y] = b.to_le_bytes();
                *slot = [part.into(), appear_coord(x), appear_coord(y), layer.into()];
            }
            if new[W_TYPE] == local_gate {
                new[W_JUMP_X] = relative(new[W_JUMP_X]);
                new[W_JUMP_Y] = relative(new[W_JUMP_Y]);
            }
            new
        })
        .collect()
}

fn convert_strings(version: u8, bytes: &[u8]) -> Result<Vec<u16>, ParseError> {
    let units = words_of(bytes);
    // NULで終わる文字列だけを使い、それ以降は無視
    let mut strings: Vec<&[u16]> = units.split(|&u| u == 0).collect();
    strings.pop();
    let [title, old_password, legacy_image, image] = *strings
        .get(LEGACY_MESSAGES..)
        .and_then(|rest| rest.first_chunk::<4>())
        .ok_or(ParseError::StringSectionTruncated)?;

    let encoded;
    let new_password = if version == LEGACY_VERSION {
        old_password
    } else {
        match u32::try_from(password::leading_number(old_password)) {
            Ok(0) | Err(_) => &[],
            Ok(n) => {
                encoded = password::encode(n);
                encoded.as_units()
            }
        }
    };

    let mut out = Vec::with_capacity(units.len());
    let messages = strings[..LEGACY_MESSAGES].iter().copied();
    for s in core::iter::once(new_password)
        .chain(messages)
        .chain([title, &[], legacy_image, image])
        .chain([&[][..]; EXTENDED_MESSAGES])
    {
        out.extend_from_slice(s);
        out.push(0);
    }
    Ok(out)
}
