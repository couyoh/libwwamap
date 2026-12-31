use wwamap::codec::CHUNK_WORDS;
use wwamap::{Coord, Language, MapDocument, ObjectKind, ObjectPart, Point, CELL_PX};
use wwamap_types::{define_part, PartData, PartLayer, PartLike};

fn part(json: &str) -> PartData {
    serde_json::from_str(json).unwrap()
}

/// どの種類のパーツも、JSONに変換して戻すと同じ内容になることを確認する
#[test]
fn parts_survive_json() {
    let mut x: u32 = 0x2545F491;
    let mut next = |limit: u32| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        (x % limit) as u16
    };
    for round in 0..3000 {
        let mut words = [0u16; CHUNK_WORDS];
        for w in &mut words[3..] {
            *w = next(100);
        }
        words[3] = next(20); // 種類
        for (i, w) in words[6..10].iter_mut().enumerate() {
            *w = next(if i % 2 == 0 { 10 } else { 100 }) * CELL_PX; // 画像の位置
        }
        // 出現パーツの座標には、絶対座標、プレーヤーの位置、相対座標がある
        for slot in words[20..].chunks_mut(4) {
            for w in &mut slot[1..3] {
                *w = [*w, 9000, 9950 + *w][usize::from(next(3))];
            }
        }
        let mut part = ObjectPart::from_words(words);
        // ワード17はジャンプ先とランダム選択の候補、18は候補だけに使われる
        if part.kind() != ObjectKind::Random {
            part.words_mut()[18] = 0;
        }
        if part.kind() == ObjectKind::LocalGate {
            part.set_jump(Coord::Relative(-5), Coord::Absolute(7))
                .unwrap();
        } else if part.kind() != ObjectKind::Random {
            part.words_mut()[17] = 0;
        }
        let text = serde_json::to_string(&part.to_data()).unwrap();
        let mut back = ObjectPart::from_words([0; CHUNK_WORDS]);
        back.apply(&serde_json::from_str(&text).unwrap())
            .unwrap_or_else(|e| panic!("round {round}: {e}\n{text}"));
        assert_eq!(back, part, "round {round}: {text}");
    }
}

/// データからのパーツの定義で、番号の割り当てと、メッセージの追加、上書き、削除が正しいことを
/// 確認する
#[test]
fn define_part_manages_ids_and_messages() {
    let mut doc = MapDocument::new();
    let new = part(r#"{"kind":"Message","image":{"x":1,"y":0},"message":"hello"}"#);
    assert_eq!(define_part(&mut doc, PartLayer::Object, &new), Ok(1));
    assert_eq!(define_part(&mut doc, PartLayer::Object, &new), Ok(2));
    let index = |doc: &MapDocument, id| doc.object_parts().get(id).unwrap().message_index();
    assert_eq!((index(&doc, 1), index(&doc, 2)), (10, 11));

    // メッセージを変更すると、パーツ自身のメッセージを上書きする
    let change = part(r#"{"id":1,"message":"changed"}"#);
    define_part(&mut doc, PartLayer::Object, &change).unwrap();
    assert_eq!(index(&doc, 1), 10);
    assert_eq!(*doc.strings().message(10).unwrap(), "changed");
    assert_eq!(doc.object_parts().get(1).unwrap().image().x, 40);

    // ただし、他のパーツと共有中のメッセージは上書きしない
    let share = part(r#"{"kind":"Wall","image":{"x":1,"y":0},"messageIndex":10}"#);
    define_part(&mut doc, PartLayer::Map, &share).unwrap();
    define_part(
        &mut doc,
        PartLayer::Object,
        &part(r#"{"id":1,"message":"mine"}"#),
    )
    .unwrap();
    assert_eq!(index(&doc, 1), 12);
    assert_eq!(*doc.strings().message(10).unwrap(), "changed");

    let remove = part(r#"{"id":1,"message":""}"#);
    define_part(&mut doc, PartLayer::Object, &remove).unwrap();
    assert_eq!(index(&doc, 1), 0);
}

/// 空の枠と区別できないパーツや、種類のない新しいパーツを定義できないことを確認する
#[test]
fn new_parts_must_be_distinguishable_from_empty_slots() {
    let mut doc = MapDocument::new();
    let before = doc.clone();
    for (json, expected, japanese) in [
        (
            r#"{"id":0,"kind":"Item"}"#,
            "id 0 is reserved",
            "パーツ番号0",
        ),
        (
            r#"{"id":5,"energy":1}"#,
            "a new part needs a kind",
            "種類が必要",
        ),
        (
            r#"{"id":5,"kind":"Normal"}"#,
            "empty slot",
            "未定義のパーツ",
        ),
    ] {
        let error = define_part(&mut doc, PartLayer::Object, &part(json)).unwrap_err();
        assert!(error.to_string().contains(expected), "{error}");
        assert!(error.message(Language::Japanese).contains(japanese));
        assert_eq!(doc, before, "{json}");
    }
    let good = part(r#"{"id":5,"kind":"Normal","image":{"x":1,"y":0}}"#);
    assert_eq!(define_part(&mut doc, PartLayer::Object, &good), Ok(5));
    // 5番までの枠ができるが、間の枠は未定義のままになる
    let parts = doc.object_parts();
    assert_eq!(parts.defined_ids().collect::<Vec<_>>(), [5]);
    assert!(parts.len() > 5 && !parts.is_defined(3) && !parts.is_defined(0));
    let slot = part(r#"{"id":3,"energy":1}"#);
    assert!(define_part(&mut doc, PartLayer::Object, &slot).is_err());

    let error = define_part(
        &mut doc,
        PartLayer::Object,
        &part(r#"{"id":5,"kind":"Status","energy":-30001}"#),
    )
    .unwrap_err();
    assert_eq!(
        error.message(Language::Japanese),
        "energy: -30001は範囲外です（-30000〜30000）"
    );
    assert_eq!(
        error.detail(Language::Japanese),
        "-30001は範囲外です（-30000〜30000）"
    );
}

/// 不正なデータでの定義がエラーになり、マップが変わらないことを確認する
#[test]
fn bad_parts_change_nothing() {
    let mut doc = MapDocument::new();
    let base = part(r#"{"kind":"Status","image":{"x":1,"y":0},"energy":-5}"#);
    define_part(&mut doc, PartLayer::Object, &base).unwrap();
    assert_eq!(doc.object_parts().get(1).unwrap().words()[10], 30005); // ワード10: 生命力
    let before = doc.clone();
    for (layer, bad, expected) in [
        (PartLayer::Object, r#"{"id":1,"kind":"Boss"}"#, "Boss"),
        (PartLayer::Object, r#"{"id":1,"energy":-30001}"#, "energy"),
        (
            PartLayer::Object,
            r#"{"id":1,"kind":"Monster","gold":-1}"#,
            "gold",
        ),
        (
            PartLayer::Object,
            r#"{"id":1,"randomParts":[1]}"#,
            "randomParts",
        ),
        // 列と行ではなく、ピクセルで指定した場合
        (
            PartLayer::Object,
            r#"{"id":1,"image":{"x":120,"y":200}}"#,
            "image: x must be a column",
        ),
        (
            PartLayer::Object,
            r#"{"id":1,"imageAlt":{"x":0,"y":1639}}"#,
            "imageAlt: y must be a row",
        ),
        (PartLayer::Object, r#"{"id":4000,"kind":"Item"}"#, "full"),
        (
            PartLayer::Map,
            r#"{"kind":"Street","energy":1}"#,
            "object parts only",
        ),
        (
            PartLayer::Object,
            r#"{"id":1,"message":"new","jump":{"x":{"type":"absolute","value":1},"y":{"type":"player"}}}"#,
            "jump",
        ),
    ] {
        let error = define_part(&mut doc, layer, &part(bad)).unwrap_err();
        assert!(error.to_string().contains(expected), "{bad}: {error}");
        assert_eq!(doc, before, "{bad}");
    }
    // 名前の打ち間違いは、無視せずにエラーにする
    assert!(serde_json::from_str::<PartData>(r#"{"defense":1}"#).is_err());
    assert!(serde_json::from_str::<PartData>(r#"{"image":{"x":1,"y":2,"z":3}}"#).is_err());
    for array in [
        r#"{"image":[3,5]}"#,
        r#"{"extraWords":[[40,1]]}"#,
        r#"{"jump":[{"type":"player"},{"type":"player"}]}"#,
        r#"{"appearances":[[1,{"type":"player"},{"type":"player"},0]]}"#,
    ] {
        let error = serde_json::from_str::<PartData>(array).unwrap_err();
        assert!(
            error.to_string().contains("expected an object with"),
            "{error}"
        );
    }
}

/// 画像の位置は、ファイルではピクセル、データでは列と行で表す
#[test]
fn images_are_columns_and_rows() {
    let mut p = ObjectPart::new(ObjectKind::Normal);
    let data = part(r#"{"image":{"x":3,"y":5},"imageAlt":{"x":9,"y":1638}}"#);
    p.apply(&data).unwrap();
    assert_eq!(p.image(), Point::new(120, 200));
    assert_eq!(p.image_alt(), Point::new(360, 65520));
    let read = p.to_data();
    assert_eq!((read.image, read.image_alt), (data.image, data.image_alt));

    // 列と行で表せない位置は、誤った値にせず省略
    for image in [
        Point::new(130, 200),
        Point::new(120, 205),
        Point::new(400, 0),
    ] {
        p.set_image(image);
        assert_eq!(p.to_data().image, None, "{image:?}");
    }
}

/// 種類を変えると、前の種類に固有の値が残らないことを確認する
#[test]
fn changing_the_kind_resets_kind_dependent_fields() {
    let mut p = ObjectPart::new(ObjectKind::Monster);
    p.apply(&part(r#"{"energy":60000,"sound":5,"movement":3}"#))
        .unwrap();
    p.apply(&part(r#"{"kind":"Status","gold":3}"#)).unwrap();
    // ワード10〜19: ステータスからサウンド番号
    assert_eq!(p.words()[10..20], [0, 0, 0, 3, 0, 0, 0, 0, 0, 0]);
}
