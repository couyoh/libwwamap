use std::fs;
use wwamap::codec::{decode, encode, DecodeOptions};
use wwamap::{
    AppearLayer, Appearance, Coord, MapDocument, MapKind, MapPart, ObjectKind, ObjectPart, Point,
    Severity,
};

/// 問題のない最小限のマップ。マップの端でプレーヤーを止めるため、外周の壁は置かない
fn clean() -> MapDocument {
    let mut doc = MapDocument::new();
    doc.strings_mut().set_image_file("a.gif").unwrap();
    let mut street = MapPart::new(MapKind::Street);
    street.set_image(Point::new(40, 160));
    doc.map_parts_mut().push(street).unwrap();
    doc.map_parts_mut()
        .push(MapPart::new(MapKind::Wall))
        .unwrap();
    doc.map_layer_mut().fill(1);
    let mut player = doc.player();
    player.position = Point::new(5, 5);
    player.gameover_position = Point::new(5, 5);
    doc.set_player(&player).unwrap();
    doc
}

fn issues(doc: &MapDocument) -> Vec<String> {
    doc.check().iter().map(ToString::to_string).collect()
}

fn object(kind: ObjectKind, edit: impl FnOnce(&mut ObjectPart)) -> MapDocument {
    let mut doc = clean();
    let mut part = ObjectPart::new(kind);
    part.set_image(Point::new(40, 0));
    edit(&mut part);
    doc.object_parts_mut().push(part).unwrap();
    doc
}

/// 問題を1種類ずつ含むマップで、その問題だけが報告されることを確認する
#[test]
fn finds_each_problem() {
    assert_eq!(issues(&clean()), [""; 0]);

    let mut doc = clean();
    doc.object_layer_mut().set(3, 2, 7).unwrap();
    doc.object_layer_mut().set(4, 2, 7).unwrap();
    assert_eq!(
        issues(&doc),
        ["error: undefined object part 7 is placed on 2 cell(s), first at (3, 2)"]
    );

    let cases = [
        (
            object(ObjectKind::Message, |p| p.set_message_index(99)),
            "error: object part 1 refers to missing message 99",
        ),
        (
            object(ObjectKind::UrlGate, |_| ()),
            "error: object part 1 has no URL in its message",
        ),
        (
            object(ObjectKind::Monster, |p| p.set_item(50).unwrap()),
            "error: object part 1 refers to undefined object part 50",
        ),
        (
            object(ObjectKind::Door, |p| p.set_item(1).unwrap()),
            "warning: object part 1 requires object part 1, which isn't an Item",
        ),
        (
            object(ObjectKind::Item, |p| p.set_number(13)),
            "error: object part 1 uses item box slot 13, but there are only 12, so it can't be picked up",
        ),
        (
            object(ObjectKind::Normal, |p| p.set_image(Point::new(400, 0))),
            "warning: object part 1 has its image at pixel (400, 0) and may not be shown correctly; expected multiples of 40 with x below 400",
        ),
        (
            object(ObjectKind::LocalGate, |p| {
                p.set_jump(Coord::Absolute(101), Coord::Absolute(0))
                    .unwrap()
            }),
            "warning: object part 1 jumps to a position outside the map",
        ),
        (
            object(ObjectKind::Message, |p| {
                let a = Appearance {
                    part: 9,
                    x: Coord::Player,
                    y: Coord::Player,
                    layer: AppearLayer::Map,
                };
                p.set_appearance(3, a).unwrap()
            }),
            "error: object part 1 places undefined part 9",
        ),
        (
            object(ObjectKind::Unknown(12), |_| ()),
            "warning: object part 1 has unknown kind 12",
        ),
    ];
    for (doc, expected) in cases {
        assert_eq!(issues(&doc), [expected]);
    }

    for (kind, expected) in [
        (MapKind::WorldGate, None),
        (
            MapKind::from_code(5),
            Some("warning: background part 3 has unknown kind 5"),
        ),
        (
            MapKind::Unknown(6),
            Some("warning: background part 3 has unknown kind 6"),
        ),
    ] {
        let mut doc = clean();
        doc.map_parts_mut().push(MapPart::new(kind)).unwrap();
        assert_eq!(issues(&doc), Vec::from_iter(expected));
    }

    // 不明な種別は物体として扱われるため、残りの検査も物体として続ける
    let doc = object(ObjectKind::Message, |p| {
        let a = Appearance {
            part: 9,
            x: Coord::Absolute(200),
            y: Coord::Absolute(0),
            layer: AppearLayer::Unknown(2),
        };
        p.set_appearance(0, a).unwrap()
    });
    assert_eq!(
        issues(&doc),
        [
            "error: object part 1 places undefined part 9",
            "warning: object part 1 places a part on unknown layer 2",
            "warning: object part 1 places a part outside the map",
        ]
    );

    // 初期位置とゲームオーバー位置は、意図して壁の中（2）や背景のないマス（0）に置くことも多い
    for tile in [2, 0] {
        let mut doc = clean();
        doc.map_layer_mut().set(5, 5, tile).unwrap();
        assert_eq!(issues(&doc), [""; 0]);
    }

    // 空の新しいマップでは、画像がないことだけが報告される
    let new = MapDocument::new().check();
    assert_eq!(new.len(), 1);
    assert_eq!(new[0].severity, Severity::Error);
}

/// 10番未満のメッセージがなくても報告しないことを確認する
#[test]
fn accepts_missing_reserved_messages() {
    for (index, expected) in [
        (9, None),
        (
            10,
            Some("error: object part 1 refers to missing message 10"),
        ),
    ] {
        let doc = object(ObjectKind::Message, |p| p.set_message_index(index));
        let mut raw = decode(&doc.to_bytes(), &DecodeOptions::default()).unwrap();
        // メッセージを10件から4件に減らす。どれも空なので、NULを1つずつ取り除く
        raw.header[24] = 4;
        raw.strings.drain(..6);
        let doc = MapDocument::parse(&encode(&raw)).unwrap();
        assert_eq!(doc.strings().message_count(), 4);
        assert_eq!(issues(&doc), Vec::from_iter(expected));
    }
}

/// 正常に動く、オリジナルのマップ作成ツールの付属マップについて、エラーを報告しないことを
/// 確認する
#[test]
fn shipped_maps_have_no_errors() {
    for dir in ["wwamk310/mapdata", "wwamk294b"] {
        for name in ["caves01", "caves02", "island02", "wwamap"] {
            let doc = MapDocument::parse(&fs::read(format!("tests/{dir}/{name}.dat")).unwrap());
            for issue in doc.unwrap().check() {
                println!("{dir}/{name}: {issue}");
                assert_eq!(issue.severity, Severity::Warning, "{dir}/{name}: {issue}");
            }
        }
    }
}
