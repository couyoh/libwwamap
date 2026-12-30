use std::fs;
use wwamap::{
    AppearLayer, Appearance, Coord, EditError, MapDocument, MapKind, MapPart, Movement, ObjectKind,
    ObjectPart, Point, Stat, APPEAR_SLOTS, MAX_MESSAGES, MAX_PARTS,
};

fn reload(doc: &MapDocument) -> MapDocument {
    MapDocument::parse(&doc.to_bytes()).unwrap()
}

fn fixture(name: &str) -> MapDocument {
    MapDocument::parse(&fs::read(format!("tests/wwamk310/mapdata/{name}")).unwrap()).unwrap()
}

/// 負のステータスが保存されることと、負の値を使えない種類の扱いを確認する
#[test]
fn signed_stats_use_the_original_encoding() {
    let mut p = ObjectPart::new(ObjectKind::Status);
    for (value, word) in [(0, 0), (30000, 30000), (-1, 30001), (-30000, 60000)] {
        p.set_signed_stat(Stat::Gold, value).unwrap();
        assert_eq!(p.words()[13], word); // ワード13: 所持金
        assert_eq!(p.signed_stat(Stat::Gold), Some(value));
    }
    assert!(p.set_signed_stat(Stat::Gold, -30001).is_err());
    assert!(p.set_signed_stat(Stat::Gold, 30001).is_err());

    let mut sell = ObjectPart::new(ObjectKind::Sell);
    sell.set_signed_stat(Stat::Energy, -5).unwrap();
    assert_eq!(sell.words()[10], 30005); // ワード10: 生命力
    assert_eq!(
        sell.set_signed_stat(Stat::Strength, 1),
        Err(EditError::NotApplicable)
    );

    // モンスターの値は60000まであるため、負の値として読み取らない
    let mut monster = ObjectPart::new(ObjectKind::Monster);
    monster.set_stat(Stat::Energy, 60000);
    assert_eq!(monster.stat(Stat::Energy), 60000);
    assert_eq!(monster.signed_stat(Stat::Energy), None);
}

/// 絶対座標、相対座標、プレーヤーの位置と、保存される値との対応を確認する
#[test]
fn coords_use_the_original_encoding() {
    for (coord, word) in [
        (Coord::Absolute(0), 0),
        (Coord::Absolute(1000), 1000),
        (Coord::Player, 9000),
        (Coord::Relative(-100), 9900),
        (Coord::Relative(0), 10000),
        (Coord::Relative(100), 10100),
    ] {
        assert_eq!(coord.to_word(), Ok(word));
        assert_eq!(Coord::from_word(word), coord);
    }
    for bad in [
        Coord::Absolute(1001),
        Coord::Relative(101),
        Coord::Relative(-101),
    ] {
        assert!(bad.to_word().is_err());
    }
    assert_eq!(Coord::from_word(u16::MAX), Coord::Relative(55535));
}

/// ジャンプ先と出現パーツが正しいワードに保存され、不正な値がエラーになることを確認する
#[test]
fn jump_and_appearance_slots() {
    let mut gate = MapPart::new(MapKind::LocalGate);
    let dest = (Coord::Absolute(12), Coord::Relative(-3));
    gate.set_jump(dest.0, dest.1).unwrap();
    assert_eq!(&gate.words()[16..18], &[12, 9997]); // ジャンプ先のx, y
    assert_eq!(gate.jump(), dest);
    // エラーになった編集では、どちらの軸も変わらない
    assert!(gate.set_jump(Coord::Absolute(1), Coord::Player).is_err());
    assert!(gate
        .set_jump(Coord::Absolute(1), Coord::Relative(500))
        .is_err());
    assert_eq!(gate.jump(), dest);

    let mut p = ObjectPart::new(ObjectKind::Message);
    for i in 0..APPEAR_SLOTS {
        assert!(p.appearance(i).unwrap().is_unused());
        let a = Appearance {
            part: i as u16 + 1,
            x: Coord::Player,
            y: Coord::Relative(i as i32),
            layer: AppearLayer::Map,
        };
        p.set_appearance(i, a).unwrap();
        assert_eq!(p.appearance(i), Some(a));
    }
    // 最後の枠。パーツ番号、x、y、レイヤー
    assert_eq!(&p.words()[56..60], &[10, 9000, 10009, 1]);
    p.set_appearance(9, Appearance::EMPTY).unwrap();
    assert_eq!(&p.words()[56..60], &[0; 4]);
    assert_eq!(p.appearance(10), None);
    assert!(p.set_appearance(10, Appearance::EMPTY).is_err());
}

/// ランダムパーツの候補と、モンスターの動作属性の読み書きを確認する
#[test]
fn random_and_movement() {
    let ids = [1, 2, 3, 4, 5, 6, 7, 8, 9, 3999];
    let mut p = ObjectPart::new(ObjectKind::Random);
    p.set_random_parts(ids).unwrap();
    assert_eq!(p.random_parts(), ids);
    assert_eq!(&p.words()[10..20], &ids); // 選択するパーツの物体番号
    assert!(p.set_random_parts([4000; 10]).is_err());
    assert_eq!(p.random_parts(), ids);

    let mut m = ObjectPart::new(ObjectKind::Monster);
    assert_eq!(m.set_random_parts(ids), Err(EditError::NotApplicable));
    m.set_movement(Movement::Wander);
    assert_eq!(m.words()[16], 3); // ワード16: 動作属性
    m.set_movement(Movement::Unknown(9));
    assert_eq!(m.movement(), Movement::Unknown(9));
}

/// パーツとメッセージの個数の上限と、上限まで使ったマップを保存できることを確認する
#[test]
fn limits() {
    let mut doc = MapDocument::new();
    let part = || ObjectPart::new(ObjectKind::Normal);
    let max = MAX_PARTS as u16;
    assert_eq!(
        doc.object_parts_mut().put(max, part()),
        Err(EditError::TooManyParts)
    );
    doc.object_parts_mut().put(max - 1, part()).unwrap();
    assert_eq!(
        doc.object_parts_mut().push(part()),
        Err(EditError::TooManyParts)
    );
    while usize::from(doc.strings().message_count()) < MAX_MESSAGES {
        doc.strings_mut().add_message("a").unwrap();
    }
    assert_eq!(
        doc.strings_mut().add_message("a"),
        Err(EditError::TooManyMessages)
    );
    assert_eq!(reload(&doc), doc);
}

/// パーツの定義で、番号の割り当てと、メッセージの追加、置き換え、削除が正しいことを確認する
#[test]
fn defining_parts_manages_ids_and_messages() {
    let mut doc = MapDocument::new();
    let part = |index| {
        let mut p = ObjectPart::new(ObjectKind::Message);
        p.set_message_index(index);
        p
    };
    let text = |doc: &MapDocument, index| doc.strings().message(index).unwrap().to_string();

    // 番号は1番から順に割り当て、メッセージは予約された0〜9番を避けて追加
    assert_eq!(doc.define_object_part(None, part(0), Some("a")), Ok(1));
    assert_eq!(doc.define_object_part(None, part(0), Some("b")), Ok(2));
    assert_eq!(doc.object_parts().get(1).unwrap().message_index(), 10);

    // 1番だけが使うメッセージは置き換える。`None`の場合はメッセージを変更しない
    doc.define_object_part(Some(1), part(10), Some("a2"))
        .unwrap();
    doc.define_object_part(Some(1), part(10), None).unwrap();
    assert_eq!(
        (text(&doc, 10), doc.strings().message_count()),
        ("a2".into(), 12)
    );

    // 他のパーツだけが使うメッセージの番号を渡しても、相手のメッセージは変わらない
    let id = doc.define_object_part(None, part(11), Some("c")).unwrap();
    assert_eq!(doc.object_parts().get(id).unwrap().message_index(), 12);
    assert_eq!((text(&doc, 11), text(&doc, 12)), ("b".into(), "c".into()));

    // 背景パーツと共有しているメッセージは、置き換えずに追加する
    let mut street = MapPart::new(MapKind::Street);
    street.set_image(Point::new(40, 160));
    street.set_message_index(10);
    assert_eq!(doc.define_map_part(Some(3), street.clone(), None), Ok(3));
    doc.define_map_part(Some(3), street, Some("d")).unwrap();
    assert_eq!(doc.map_parts().get(3).unwrap().message_index(), 13);
    assert_eq!((text(&doc, 10), text(&doc, 13)), ("a2".into(), "d".into()));

    // 予約された番号のメッセージは置き換えない
    doc.define_object_part(Some(2), part(5), None).unwrap();
    doc.define_object_part(Some(2), part(5), Some("e")).unwrap();
    assert_eq!(doc.object_parts().get(2).unwrap().message_index(), 14);
    assert!(doc.strings().message(5).unwrap().is_empty());

    doc.define_object_part(Some(1), part(10), Some("")).unwrap();
    assert_eq!(doc.object_parts().get(1).unwrap().message_index(), 0);
    assert_eq!(reload(&doc), doc);
}

/// パーツの定義がエラーになった場合に、マップが変わらないことを確認する
#[test]
fn rejected_parts_change_nothing() {
    let mut doc = MapDocument::new();
    let part = || ObjectPart::new(ObjectKind::Message);
    let empty = || ObjectPart::new(ObjectKind::Normal);
    doc.define_object_part(None, part(), Some("a")).unwrap();
    let before = doc.clone();
    let max = Some(MAX_PARTS as u16);
    for (id, part, message, error) in [
        (Some(0), part(), Some("b"), EditError::ReservedPartId),
        (None, empty(), None, EditError::EmptyPart),
        (Some(1), empty(), Some(""), EditError::EmptyPart),
        (max, part(), Some("b"), EditError::TooManyParts),
        (Some(1), part(), Some("\0"), EditError::TextContainsNul),
    ] {
        assert_eq!(doc.define_object_part(id, part, message), Err(error));
        assert_eq!(doc, before);
    }
    let street = MapPart::new(MapKind::Street);
    assert_eq!(
        doc.define_map_part(Some(0), street.clone(), None),
        Err(EditError::ReservedPartId)
    );
    assert_eq!(
        doc.define_map_part(None, street, None),
        Err(EditError::EmptyPart)
    );
    assert_eq!(doc, before);
}

/// 新しいマップに加えた内容が、保存して再度読み込んでも残ることを確認する
#[test]
fn new_document_can_be_built_up() {
    let mut doc = MapDocument::new();
    assert_eq!((doc.version(), doc.size()), (31, 101));
    assert_eq!(reload(&doc), doc);

    doc.strings_mut().set_title("新規").unwrap();
    let msg = doc.strings_mut().add_message("こんにちは").unwrap();
    assert_eq!(msg, 10);
    let mut p = ObjectPart::new(ObjectKind::Message);
    p.set_message_index(msg);
    let id = doc.object_parts_mut().push(p).unwrap();
    assert_eq!(id, 1);
    doc.object_layer_mut().set(100, 100, id).unwrap();
    let items = [1, 0, 3, 4, 5, 6, 7, 8, 9, 10, 11, 255];
    doc.set_initial_items(items);

    let doc2 = reload(&doc);
    assert_eq!(doc2, doc);
    assert_eq!(doc2.initial_items(), items);
    // アイテムを設定しても、ヘッダーの隣の項目は変わらない
    assert_eq!(doc2.player(), MapDocument::new().player());
}

/// 大きさを変えても配置の座標が変わらないことと、何かが失われる縮小や不正な大きさが
/// エラーになることを確認する
#[test]
fn resize_keeps_coordinates() {
    let mut doc = fixture("caves01.dat");
    let before = doc.clone();
    doc.resize(151).unwrap();
    assert_eq!(doc.size(), 151);
    for y in 0..151 {
        for x in 0..151 {
            for (new, old) in [
                (doc.map_layer(), before.map_layer()),
                (doc.object_layer(), before.object_layer()),
            ] {
                assert_eq!(new.get(x, y), Some(old.get(x, y).unwrap_or(0)));
            }
        }
    }
    assert_eq!(reload(&doc), doc);

    // 新しい端より外に何かがある場合、縮小は失敗し、内容は変わらない
    doc.object_layer_mut().set(150, 3, 1).unwrap();
    let grown = doc.clone();
    assert_eq!(
        doc.resize(101),
        Err(EditError::ResizeCutsContent { x: 150, y: 3 })
    );
    assert_eq!(doc, grown);
    doc.object_layer_mut().set(150, 3, 0).unwrap();
    let mut player = doc.player();
    player.position = Point::new(0, 101);
    doc.set_player(&player).unwrap();
    assert!(doc.resize(101).is_err());
    doc.set_player(&before.player()).unwrap();
    doc.resize(101).unwrap();
    assert_eq!(doc, before);

    for bad in [0, 51, 100, 102, 1051, u16::MAX] {
        assert_eq!(
            doc.resize(bad),
            Err(EditError::InvalidMapSize { size: bad })
        );
    }
    doc.resize(1001).unwrap();
    assert_eq!(reload(&doc), doc);
}

/// 付属のマップから読んだモンスターの属性を、既知の値と比較する
#[test]
fn reads_known_attributes() {
    let doc = fixture("wwamap.dat");
    let boss = doc.object_parts().get(14).unwrap();
    assert_eq!(boss.kind(), ObjectKind::Monster);
    let stats = [Stat::Energy, Stat::Strength, Stat::Defence, Stat::Gold];
    assert_eq!(stats.map(|s| boss.stat(s)), [5000, 1000, 0, 500]);
    assert_eq!(boss.movement(), Movement::Still);
    let wanderer = doc.object_parts().get(175).unwrap();
    assert_eq!(wanderer.movement(), Movement::Wander);
}

/// 実際のマップから読んだどの属性も、書き戻したときに値が変わらないことを確認する
#[test]
fn fixture_attributes_are_sane() {
    let (mut monsters, mut gates, mut appearances) = (0, 0, 0);
    for name in ["caves01.dat", "caves02.dat", "island02.dat", "wwamap.dat"] {
        let doc = fixture(name);
        for (id, p) in doc.object_parts().iter() {
            if p.kind() == ObjectKind::Monster {
                monsters += 1;
                assert!(!matches!(p.movement(), Movement::Unknown(_)));
            }
            let mut copy = p.clone();
            for i in 0..APPEAR_SLOTS {
                let a = p.appearance(i).unwrap();
                appearances += usize::from(!a.is_unused());
                copy.set_appearance(i, a)
                    .unwrap_or_else(|e| panic!("{name} object {id} slot {i}: {e}"));
            }
            assert_eq!(&copy, p);
        }
        for (id, p) in doc.map_parts().iter() {
            if p.kind() == MapKind::LocalGate {
                gates += 1;
                let (x, y) = p.jump();
                let mut copy = p.clone();
                copy.set_jump(x, y)
                    .unwrap_or_else(|e| panic!("{name} map {id}: {e}"));
                assert_eq!(&copy, p);
            }
        }
    }
    assert!(monsters > 0 && gates > 0 && appearances > 0);
}
