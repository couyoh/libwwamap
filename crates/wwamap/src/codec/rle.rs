//! WWAのマップファイルで使われる、圧縮、展開、チェックサムの計算
//!
//! 圧縮データ（先頭2バイトのチェックサムを含む）の終端は、3バイト`00 00 00`で表す
//!
//! `X X n`の3バイトは、同じバイト`X`が`n + 1`個続くことを表す。`n`は必ず1以上なので、0の
//! 連続を終端と混同することはない

use crate::error::ParseError;
use alloc::vec::Vec;

/// `data`の先頭にあるRLEデータを展開し、展開後のバイト列と、終端を含むデータの長さを
/// 返す
///
/// 3バイトの組は最大256バイトに展開する。出力は`max_size`までに制限する
pub(crate) fn decompress(data: &[u8], max_size: usize) -> Result<(Vec<u8>, usize), ParseError> {
    let mut out = Vec::with_capacity(data.len().min(max_size));
    let mut i = 0;
    loop {
        // 終端にまだ達していないため、正しいデータなら3バイト以上残っている
        let &[a, b, count] = data
            .get(i..)
            .and_then(|rest| rest.first_chunk::<3>())
            .ok_or(ParseError::NoTerminator)?;
        if [a, b, count] == [0; 3] {
            return Ok((out, i + 3));
        }
        let (run, used) = if a == b {
            (usize::from(count) + 1, 3)
        } else {
            (1, 1)
        };
        let size = out.len() + run;
        if size > max_size {
            return Err(ParseError::TooLarge {
                size,
                max: max_size,
            });
        }
        out.resize(size, a);
        i += used;
    }
}

/// `data`を圧縮し、終端の3バイトを付加する
pub(crate) fn compress(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut i = 0;
    while i < data.len() {
        let b = data[i];
        let run = data[i..].iter().take(256).take_while(|&&x| x == b).count();
        if run > 1 {
            out.extend([b, b, (run - 1) as u8]);
        } else if b == 0 && i + 1 == data.len() {
            out.extend([0, 0, 1]);
        } else {
            out.push(b);
        }
        i += run;
    }
    // 圧縮データの終端
    out.extend([0; 3]);
    out
}

/// マップファイルの先頭2バイトに保存されるチェックサムを計算する
pub(crate) fn checksum(decompressed: &[u8]) -> u16 {
    let mut sum: i32 = 0;
    for (n, byte) in decompressed.iter().enumerate().skip(2) {
        sum = sum.wrapping_add(i32::from(*byte as i8) * ((n % 8) as i32 + 1));
    }
    sum as u16
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use std::format;

    const MAX: usize = 1 << 20;

    /// `data`を圧縮して展開すると元に戻ることを確認する
    fn check(data: &[u8]) {
        let compressed = compress(data);
        let mut file = compressed.clone();
        // 圧縮データの終端（00 00 00）で展開が終わることを確認するため、後ろにデータを追加する
        file.extend([1, 0, 0, 0, 0]);
        let (out, used) = decompress(&file, MAX).unwrap();
        assert_eq!(used, compressed.len());
        assert_eq!(&out[..data.len()], data);
        // 0で終わるデータでは、末尾の0が1つ増える場合がある
        assert!(matches!(out[data.len()..], [] | [0]), "extra data");
    }

    /// さまざまなデータが、圧縮して展開すると元に戻ることを確認する
    #[test]
    fn survives_roundtrip() {
        for data in [
            &[][..],
            &[0],
            &[0, 0],
            &[7],
            &[7, 0],
            &[7, 7, 7],
            &[1, 2, 3, 0, 4, 0, 0, 5],
            &[0; 255],
            &[0; 256],
            &[0; 257],
            &[9; 300],
            &[255; 513],
            &[1, 1, 0, 0, 0, 0, 2, 2, 2, 0],
        ] {
            check(data);
        }
        let mut x: u32 = 0x2545F491;
        let noise: Vec<u8> = (0..10_000)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                (x % 5) as u8 // 同じ値を連続しやすくするため、0〜4にする
            })
            .collect();
        check(&noise);
    }

    /// 付属マップを展開して圧縮し直すと、元のファイルとバイト単位で一致することを確認する
    #[test]
    fn recompresses_shipped_maps_identically() {
        for folder in ["tests/wwamk310/mapdata", "tests/wwamk294b"] {
            for name in ["caves01", "caves02", "island02", "making", "wwamap"] {
                let path = format!("{folder}/{name}.dat");
                let file = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
                let (data, used) = decompress(&file, MAX).unwrap();
                assert!(compress(&data) == file[..used], "{path} changed");
            }
        }
    }

    /// 展開後の大きさが上限を超えるデータが、エラーになることを確認する
    #[test]
    fn decompress_rejects_bombs() {
        // 最大まで展開される場合
        let bomb = [1, 1, 255].repeat(1000);
        assert!(matches!(
            decompress(&bomb, 1024),
            Err(ParseError::TooLarge { .. })
        ));
    }

    /// 終端（00 00 00）のないデータが、エラーになることを確認する
    #[test]
    fn decompress_requires_the_terminator() {
        for data in [&[][..], &[0, 0], &[1, 2, 3], &[5, 5, 0, 0], &[0, 0, 1, 0]] {
            assert_eq!(decompress(data, MAX), Err(ParseError::NoTerminator));
        }
    }
}
