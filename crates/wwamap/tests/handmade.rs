//! 自作のマップファイルのテスト

use std::fs;
use wwamap::codec::DecodeOptions;
use wwamap::{MapDocument, ParseError};

fn read(name: &str) -> Vec<u8> {
    let path = format!("tests/handmade/{name}.dat");
    fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn contains(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|w| w == part)
}

/// オリジナルのマップ作成ツールと同じ方法で圧縮した自作のファイルを読み込んで保存すると、バイト
/// 単位で一致することを確認する
#[test]
fn handmade_maps_are_saved_identically() {
    for name in ["trailing_zero", "run_limits", "checksum_run"] {
        let file = read(name);
        let doc = MapDocument::parse(&file).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(*doc.strings().title(), "handmade");
        assert!(doc.to_bytes() == file, "{name} changed");
    }
}

/// 各ファイルに、対象とする条件が実際に含まれることを確認する
#[test]
fn handmade_maps_contain_the_edge_cases() {
    // 末尾の単独の0は2つとして出力される。直後は終端である
    assert!(contains(&read("trailing_zero"), &[1, 0, 0, 1, 0, 0, 0]));

    let runs = read("run_limits");
    for (length, encoded) in [
        (255, &[1, 0, 0, 254, 1][..]),
        (256, &[1, 0, 0, 255, 1]),
        (257, &[1, 0, 0, 255, 0, 1]),
        (512, &[1, 0, 0, 255, 0, 0, 255, 1]),
        (513, &[1, 0, 0, 255, 0, 0, 255, 0, 1]),
        (256, &[0, 1, 1, 255, 0]),
        (258, &[0, 0, 1, 1, 1, 255, 1, 1, 1, 0]),
    ] {
        assert!(contains(&runs, encoded), "run of {length}: {encoded:?}");
    }

    // チェックサムの2バイトとバージョンのバイトからなる、3つの31
    assert!(read("checksum_run").starts_with(&[31, 31, 2]));
}

/// 0の連続で終わるデータでは、オリジナルのマップ作成ツールが0を1つ余分に書く。このファイルを
/// 保存すると、ファイルは変わるが、内容やハッシュは変わらないことを確認する
#[test]
fn handmade_extra_zero_is_ignored() {
    let file = read("trailing_zeros");
    let doc = MapDocument::parse(&file).unwrap();
    let saved = doc.to_bytes();
    assert_ne!(saved, file);
    assert_eq!(MapDocument::parse(&saved), Ok(doc));
}

/// 壊れたファイルごとに、原因に合った種類のエラーになることを確認する
#[test]
fn handmade_bad_files_are_errors() {
    let error = |name| MapDocument::parse(&read(name)).map(drop).expect_err(name);
    assert_eq!(error("bad_no_terminator"), ParseError::NoTerminator);
    assert!(matches!(
        error("bad_checksum"),
        ParseError::ChecksumMismatch { stored: 0x1234, .. }
    ));
    assert_eq!(
        error("bad_version"),
        ParseError::UnsupportedVersion { version: 32 }
    );
    assert!(matches!(
        error("bad_too_short"),
        ParseError::TooShort { .. }
    ));
    assert_eq!(error("bad_strings"), ParseError::StringSectionTruncated);
}

/// 途中で切れたファイルは、チェックサムの検証の有無によらず、パニックではなく
/// エラーになることを確認する
#[test]
fn handmade_map_cut_anywhere_is_an_error() {
    let lenient = DecodeOptions {
        validate_checksum: false,
        ..DecodeOptions::default()
    };
    // 展開後のデータが空
    assert!(MapDocument::parse(&[0, 0, 0]).is_err());

    let file = read("trailing_zero");
    // 最後のNULだけが欠けている場合は、空の文字列として読み込める
    for len in 0..file.len() - 2 {
        let cut = &file[..len];
        assert!(MapDocument::parse(cut).is_err(), "cut to {len}");
        assert!(
            MapDocument::parse_with(cut, &lenient).is_err(),
            "cut to {len}"
        );
    }
}
