use std::fs;
use std::path::{Path, PathBuf};
use wwamap::codec::CHUNK_WORDS;
use wwamap::{MapDocument, ObjectKind, Point, SystemMessage};

const MAPDATA: &str = "tests/wwamk310/mapdata";

fn all_dat_files() -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(MAPDATA)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "dat"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no .dat fixtures found");
    files
}

/// バージョン31の付属マップから読んだ値を、既知の値と比較する
#[test]
fn reads_known_file() {
    let bytes = fs::read(Path::new(MAPDATA).join("caves01.dat")).unwrap();
    let doc = MapDocument::parse(&bytes).unwrap();

    assert_eq!(doc.version(), 31);

    let player = doc.player();
    assert_eq!(player.position, Point::new(5, 69));
    assert_eq!(player.gameover_position, Point::new(25, 17));
    assert_eq!(player.energy, 1000);
    assert_eq!(player.strength, 40);
    assert_eq!(player.defence, 20);
    assert_eq!(player.gold, 0);
    assert_eq!(player.energy_max, 0);

    let strings = doc.strings();
    assert_eq!(strings.password(), None);
    assert_eq!(*strings.title(), "Cave Dungeon Level 1");
    assert_eq!(*strings.image_file(), "caves01.gif");
    for m in [
        SystemMessage::ConfirmLink,
        SystemMessage::InsufficientFunds,
        SystemMessage::NoItem,
        SystemMessage::UseItem,
        SystemMessage::GetItem,
        SystemMessage::FullItem,
        SystemMessage::SoundConfirm,
    ] {
        assert_eq!(*strings.system_message(m).unwrap(), "");
    }

    let parts = doc.object_parts();
    assert_eq!(parts.get(0).unwrap().kind(), ObjectKind::Normal);
    for id in 1..28 {
        assert_eq!(parts.get(id).unwrap().kind(), ObjectKind::Message);
    }
    assert_eq!(parts.get(28).unwrap().kind(), ObjectKind::Status);
    assert_eq!(parts.get(39).unwrap().kind(), ObjectKind::Item);
    assert_eq!(parts.get(45).unwrap().kind(), ObjectKind::Monster);
    assert_eq!(parts.get(51).unwrap().kind(), ObjectKind::Score);
    assert_eq!(parts.get(52).unwrap().kind(), ObjectKind::UrlGate);

    let door = parts.get(42).unwrap();
    assert_eq!(door.kind(), ObjectKind::Door);
    assert_eq!(door.image(), Point::new(0, 160));
    assert_eq!(door.image_alt(), Point::new(0, 0));

    let message = parts.get(1).unwrap();
    assert_eq!(message.image(), Point::new(0, 360));
    assert_eq!(message.image_alt(), Point::new(40, 360));

    let size = doc.size();
    assert_eq!(
        doc.map_layer().as_slice().len(),
        usize::from(size) * usize::from(size)
    );
    assert!(doc.object_layer().get(size - 1, size - 1).is_some());
    assert_eq!(doc.object_layer().get(size, 0), None);
}

/// 読み込み、書き出し、再度の読み込みによって元と等しいマップに戻り、書き出したバイト列の
/// チェックサムも正しいことを確認する。テスト用のすべてのマップを対象とする
#[test]
fn roundtrips_every_fixture() {
    for path in all_dat_files() {
        let bytes = fs::read(&path).unwrap();
        let doc = MapDocument::parse(&bytes)
            .unwrap_or_else(|e| panic!("{}: parse failed: {e}", path.display()));
        let reencoded = doc.to_bytes();
        let doc2 = MapDocument::parse(&reencoded)
            .unwrap_or_else(|e| panic!("{}: re-parse failed: {e}", path.display()));
        assert!(
            doc == doc2,
            "{}: document changed in roundtrip",
            path.display()
        );
    }
}

/// 編集した内容が、保存して再度読み込んでも残ることを確認する
#[test]
fn edits_survive_roundtrip() {
    let bytes = fs::read(Path::new(MAPDATA).join("caves01.dat")).unwrap();
    let mut doc = MapDocument::parse(&bytes).unwrap();

    doc.strings_mut().set_title("編集テスト").unwrap();
    let msg_index = doc.strings_mut().add_message("新しいメッセージ").unwrap();
    doc.object_layer_mut().set(3, 4, 42).unwrap();
    doc.map_layer_mut().set(0, 0, 1).unwrap();
    let mut player = doc.player();
    player.position = Point::new(1, 2);
    player.gold = 123;
    doc.set_player(&player).unwrap();
    let part = doc.object_parts_mut().get_mut(42).unwrap();
    part.set_image(Point::new(80, 200));
    part.set_message_index(msg_index);
    assert!(doc.object_parts_mut().clear(51));

    let doc2 = MapDocument::parse(&doc.to_bytes()).unwrap();
    assert_eq!(*doc2.strings().title(), "編集テスト");
    assert_eq!(
        *doc2.strings().message(msg_index).unwrap(),
        "新しいメッセージ"
    );
    assert_eq!(doc2.object_layer().get(3, 4), Some(42));
    assert_eq!(doc2.map_layer().get(0, 0), Some(1));
    assert_eq!(doc2.player().position, Point::new(1, 2));
    assert_eq!(doc2.player().gold, 123);
    let part2 = doc2.object_parts().get(42).unwrap();
    assert_eq!(part2.image(), Point::new(80, 200));
    assert_eq!(part2.message_index(), msg_index);
    // 番号は位置で決まるため、削除した枠は残り、内容だけが0になる
    assert_eq!(
        doc2.object_parts().get(51).unwrap().words(),
        &[0u16; CHUNK_WORDS]
    );

    // 新しい枠に作ったパーツを、保存と読み込みを含めて正しく扱える
    let mut new_part = wwamap::ObjectPart::new(ObjectKind::Message);
    new_part.set_image(Point::new(40, 0));
    new_part.set_message_index(msg_index);
    let new_id = doc2.object_parts().len() as u16 + 3; // 意図的な番号の空き
    let mut doc3 = doc2.clone();
    doc3.object_parts_mut().put(new_id, new_part).unwrap();
    let doc4 = MapDocument::parse(&doc3.to_bytes()).unwrap();
    let got = doc4.object_parts().get(new_id).unwrap();
    assert_eq!(got.kind(), ObjectKind::Message);
    assert_eq!(got.image(), Point::new(40, 0));
}

/// マップの外の座標や、NULを含むワールド名がエラーになることを確認する
#[test]
fn rejects_invalid_edits() {
    let bytes = fs::read(Path::new(MAPDATA).join("caves01.dat")).unwrap();
    let mut doc = MapDocument::parse(&bytes).unwrap();
    let size = doc.size();

    assert!(doc.object_layer_mut().set(size, 0, 1).is_err());
    assert!(doc.strings_mut().set_title("nul\0nul").is_err());
    let mut player = doc.player();
    player.position = Point::new(size, size);
    assert!(doc.set_player(&player).is_err());
}
