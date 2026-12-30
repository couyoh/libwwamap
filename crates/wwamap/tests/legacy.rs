//! バージョン29のファイルと、対応していないバージョンを読み込むオプションのテスト

use std::fs;
use wwamap::codec::DecodeOptions;
use wwamap::{
    AppearLayer, Coord, MapDocument, MapKind, ObjectKind, ParseError, Point, APPEAR_SLOTS,
};

fn fixture(name: &str) -> MapDocument {
    let path = format!("tests/wwamk294b/{name}.dat");
    MapDocument::parse(&fs::read(&path).unwrap()).unwrap_or_else(|e| panic!("{path}: {e}"))
}

const ALLOW: DecodeOptions = DecodeOptions {
    validate_checksum: true,
    max_decompressed_size: 64 << 20,
    allow_unsupported_version: true,
};

// 旧形式に固有の値。実装と同じ定数では誤りを検出できないため、別に定義する
const PART_WORDS: usize = 40;
const MESSAGES: usize = 400;
/// 相対座標の基準値
const RELATIVE: u8 = 160;
/// 出現パーツの座標で、プレーヤーの位置を表す値
const PLAYER: u8 = 250;

/// 旧形式のファイルを作成する。ゲートと物体を1つずつ含み、`password`を暗証番号の
/// 文字列として保存する
fn old_file(version: u8, password: &str) -> Vec<u8> {
    let header_len = if version >= 29 { 90 } else { 100 };
    let size = if version < 28 { 71 } else { 101 };
    let mut d = vec![0u8; header_len];
    d[2] = version;
    d[3] = 2; // 背景パーツの個数
    d[4] = 2; // 物体パーツの個数
    (d[5], d[6]) = (3, 4); // 初期位置
    d[10..18].copy_from_slice(&[1000u16, 11, 12, 13].map(u16::to_le_bytes).concat());
    (d[18], d[19]) = (5, 6); // ゲームオーバー位置
    d[20..32].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 255]); // アイテム
    d[32] = 200; // 生命力上限
    let mut tiles = vec![0u8; size * size];
    tiles[size + 2] = 1; // (2, 1)
    *tiles.last_mut().unwrap() = 1;
    d.extend(&tiles);
    d.extend(&tiles);
    let mut gate = [0u16; PART_WORDS];
    gate[0] = 1; // 番号
    gate[3] = MapKind::LocalGate.code();
    (gate[16], gate[17]) = (100, u16::from(RELATIVE - 3)); // ジャンプ先
    let mut object = [0u16; PART_WORDS];
    object[0] = 1; // 番号
    object[3] = ObjectKind::Message.code();
    object[5] = 10; // メッセージ番号
    object[16] = 3; // 座標ではなく動作属性

    // 出現パーツの最初の枠と最後。それぞれ(パーツ番号, レイヤー)と(x, y)を表す
    object[20] = u16::from_le_bytes([200, AppearLayer::Map.code() as u8]);
    object[21] = u16::from_le_bytes([PLAYER, RELATIVE + 1]);
    object[38] = u16::from_le_bytes([7, AppearLayer::Object.code() as u8]);
    object[39] = u16::from_le_bytes([100, RELATIVE - 59]);
    for chunk in [[0; PART_WORDS], gate, [0; PART_WORDS], object] {
        d.extend(chunk.iter().flat_map(|w| w.to_le_bytes()));
    }
    if version >= 29 {
        let sum = d.iter().enumerate().skip(2).fold(0i32, |sum, (n, &b)| {
            sum + i32::from(b as i8) * (n as i32 % 8 + 1)
        });
        d[..2].copy_from_slice(&(sum as u16).to_le_bytes());
    }

    // 避けられない連続を除いて圧縮しない
    let mut out = vec![];
    for run in d.chunk_by(|a, b| a == b).flat_map(|r| r.chunks(256)) {
        match run {
            [b] => out.push(*b),
            _ => out.extend([run[0], run[0], (run.len() - 1) as u8]),
        }
    }
    out.extend([0; 3]);
    let mut messages = vec![""; MESSAGES];
    messages[10] = "hello";
    messages.extend(["title", password, "old.bmp", "new.gif"]);
    for s in messages {
        out.extend(s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
    }
    out
}

fn check_old_file(doc: &MapDocument, last: u16) {
    assert_eq!((doc.version(), doc.size()), (31, 101));
    let p = doc.player();
    assert_eq!(p.position, Point::new(3, 4));
    assert_eq!(p.gameover_position, Point::new(5, 6));
    assert_eq!(
        [p.energy, p.strength, p.defence, p.gold],
        [1000, 11, 12, 13]
    );
    assert_eq!(p.energy_max, 200);
    assert_eq!(
        doc.initial_items(),
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 255]
    );
    for layer in [doc.map_layer(), doc.object_layer()] {
        assert_eq!(layer.get(2, 1), Some(1));
        assert_eq!(layer.get(last, last), Some(1));
        assert_eq!(layer.as_slice().iter().filter(|&&t| t != 0).count(), 2);
    }
    let gate = doc.map_parts().get(1).unwrap();
    assert_eq!(gate.jump(), (Coord::Absolute(100), Coord::Relative(-3)));
    let object = doc.object_parts().get(1).unwrap();
    assert_eq!(object.message_index(), 10);
    assert_eq!(object.words()[16], 3); // 動作属性
    let a = object.appearance(0).unwrap();
    assert_eq!((a.part, a.layer), (200, AppearLayer::Map));
    assert_eq!((a.x, a.y), (Coord::Player, Coord::Relative(1)));
    let a = object.appearance(9).unwrap();
    assert_eq!((a.part, a.layer), (7, AppearLayer::Object));
    assert_eq!((a.x, a.y), (Coord::Absolute(100), Coord::Relative(-59)));
    let s = doc.strings();
    assert_eq!(usize::from(s.message_count()), MESSAGES);
    assert_eq!(*s.message(10).unwrap(), "hello");
    assert_eq!(*s.title(), "title");
    assert_eq!(*s.image_file(), "new.gif");
    assert_eq!(MapDocument::parse(&doc.to_bytes()).as_ref(), Ok(doc));
}

/// バージョン29の付属マップから読んだ値を、既知の値と比較する
#[test]
fn reads_known_v29_file() {
    let doc = fixture("caves01");
    assert_eq!((doc.version(), doc.size()), (31, 101));
    assert_eq!((doc.map_parts().len(), doc.object_parts().len()), (29, 74));
    let p = doc.player();
    assert_eq!(p.position, Point::new(5, 69));
    assert_eq!(p.gameover_position, Point::new(25, 17));
    assert_eq!([p.energy, p.strength, p.defence, p.gold], [1000, 40, 20, 0]);
    assert_eq!(*doc.strings().title(), "Cave Dungeon Level 1");
    assert_eq!(*doc.strings().image_file(), "caves01.gif");
    assert_eq!(doc.strings().password(), None);
}

/// バージョン29の付属マップが、範囲外の番号や座標を生じずに変換され、保存もできることを
/// 確認する
#[test]
fn v29_fixtures_convert_cleanly() {
    let (mut relative_gate, mut player_coord) = (false, false);
    for name in ["caves01", "caves02", "island02", "making", "wwamap"] {
        let doc = fixture(name);
        assert_eq!(MapDocument::parse(&doc.to_bytes()).as_ref(), Ok(&doc));
        let (maps, objects) = (doc.map_parts().len(), doc.object_parts().len());
        let in_range = |tiles: &[u16], n| tiles.iter().all(|&t| usize::from(t) < n);
        assert!(in_range(doc.map_layer().as_slice(), maps));
        assert!(in_range(doc.object_layer().as_slice(), objects));
        for (id, p) in doc.object_parts().iter() {
            let mut copy = p.clone();
            for i in 0..APPEAR_SLOTS {
                let a = p.appearance(i).unwrap();
                player_coord |= a.x == Coord::Player;
                copy.set_appearance(i, a)
                    .unwrap_or_else(|e| panic!("{name} object {id} slot {i}: {e}"));
            }
            assert_eq!(&copy, p);
        }
        for (_, p) in doc.map_parts().iter() {
            if p.kind() == MapKind::LocalGate {
                // (160, 152)として保存されている値
                relative_gate |= p.jump() == (Coord::Relative(0), Coord::Relative(-8));
            }
        }
    }
    assert!(relative_gate && player_coord);
}

/// 自作のバージョン29のファイルで、すべての項目が正しく変換されることを確認する
#[test]
fn synthetic_v29() {
    let doc = MapDocument::parse(&old_file(29, "622441")).unwrap();
    check_old_file(&doc, 100);
    assert_eq!(doc.strings().password(), Some(1234));
}

/// 対応していないバージョンが、オプションを指定した場合だけ読み込めることを確認する
#[test]
fn unsupported_versions_are_opt_in() {
    for (version, last, file) in [
        (16, 70, old_file(16, "1234")),
        (27, 70, old_file(27, "1234")),
        (28, 100, old_file(28, "1234")),
    ] {
        assert_eq!(
            MapDocument::parse(&file),
            Err(ParseError::UnsupportedVersion { version })
        );
        let doc = MapDocument::parse_with(&file, &ALLOW).unwrap();
        check_old_file(&doc, last);
        // バージョン29より前では平文
        assert_eq!(doc.strings().password(), Some(1234));
    }

    let v32 = fs::read("tests/handmade/bad_version.dat").unwrap();
    assert_eq!(
        MapDocument::parse(&v32),
        Err(ParseError::UnsupportedVersion { version: 32 })
    );
    let doc = MapDocument::parse_with(&v32, &ALLOW).unwrap();
    assert_eq!(doc.version(), 32);
    assert_eq!(MapDocument::parse_with(&doc.to_bytes(), &ALLOW), Ok(doc));
}

/// 旧形式のファイルが、どの位置で切れていてもエラーになることを確認する
#[test]
fn truncated_old_files_are_errors() {
    for version in [27, 28, 29] {
        let file = old_file(version, "");
        assert!(MapDocument::parse_with(&file, &ALLOW).is_ok());
        for len in 0..file.len() {
            assert!(
                MapDocument::parse_with(&file[..len], &ALLOW).is_err(),
                "v{version} cut to {len}"
            );
        }
    }
}
