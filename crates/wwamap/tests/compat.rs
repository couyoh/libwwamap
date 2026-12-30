//! オリジナルのマップ作成ツールとの互換性のテスト

use std::fs;
use wwamap::codec::{decode, encode, DecodeOptions, CHUNK_WORDS};
use wwamap::{EditError, MapDocument, ObjectKind, ObjectPart, Point, SystemMessage, WwaText};

fn fixture(name: &str) -> MapDocument {
    MapDocument::parse(&fs::read(format!("tests/wwamk310/mapdata/{name}")).unwrap()).unwrap()
}

fn reload(doc: &MapDocument) -> MapDocument {
    MapDocument::parse(&doc.to_bytes()).unwrap()
}

/// メッセージが`count`個だけのファイルからマップを作る
fn with_message_count(count: u16) -> MapDocument {
    let mut raw = decode(&MapDocument::new().to_bytes(), &DecodeOptions::default()).unwrap();
    // ワード24: メッセージの個数
    let removed = usize::from(raw.header[24] - count);
    raw.header[24] = count;
    raw.strings.drain(..removed); // どれも空なので、NULを1つずつ取り除く
    MapDocument::parse(&encode(&raw)).unwrap()
}

/// パーツのメッセージ番号が正しいメッセージを指し、番号の変更が他のワードに影響しないことを
/// 確認する
#[test]
fn message_index_refers_to_the_part_text() {
    let doc = fixture("caves01.dat");
    let part = doc.object_parts().get(1).unwrap();
    assert_eq!(part.words()[5], 12); // ワード5: メッセージ番号
    assert_eq!(part.message_index(), 12);
    let text = doc.strings().message(12).unwrap().to_string();
    assert!(text.starts_with("ここは、ダンジョン探索ＲＰＧ"), "{text}");

    let mut part = part.clone();
    let before = *part.words();
    part.set_message_index(77);
    let changed: Vec<usize> = (0..CHUNK_WORDS)
        .filter(|&i| part.words()[i] != before[i])
        .collect();
    assert_eq!(changed, [5]);
}

/// 暗証番号を保存用の値に変換することと、使えない番号がエラーになることを確認する
#[test]
fn password_uses_the_original_obfuscation() {
    let mut doc = MapDocument::new();
    assert_eq!(doc.strings().password(), None);
    // ((1234 + 2357) * 17 + 1197) * 10 + 1234 % 9
    doc.strings_mut().set_password(Some(1234)).unwrap();
    assert_eq!(*doc.strings().password_raw(), "622441");
    for n in [1, 9, 1234, 9998, 10000, 999_999] {
        doc.strings_mut().set_password(Some(n)).unwrap();
        assert_eq!(reload(&doc).strings().password(), Some(n));
    }
    for n in [0, 9999, 1_000_000, u32::MAX] {
        assert_eq!(
            doc.strings_mut().set_password(Some(n)),
            Err(EditError::InvalidPassword { password: n })
        );
    }
    assert_eq!(doc.strings().password(), Some(999_999));
    doc.strings_mut().set_password(None).unwrap();
    assert!(doc.strings().password_raw().is_empty());
}

/// メッセージの文字数と、ワールド名や画像ファイル名のバイト数について、上限の前後を確認する
#[test]
fn text_limits() {
    let half_and_full = "a".to_owned() + &"あ".repeat(754);
    for ok in ["a".repeat(1500), half_and_full, "\n".repeat(754)] {
        assert!(WwaText::new(&ok).is_ok());
    }
    assert_eq!(
        WwaText::new(&"a".repeat(1501)),
        Err(EditError::TextTooLong {
            length: 1501,
            max: 1500,
        })
    );
    for bad in ["あ".repeat(755), "\n".repeat(755)] {
        assert_eq!(
            WwaText::new(&bad),
            Err(EditError::TextTooManyBytes {
                length: 1510,
                max: 1509,
            })
        );
    }
    assert_eq!(WwaText::new("a\r\nb").unwrap(), "a\nb");

    let mut doc = MapDocument::new();
    let strings = doc.strings_mut();
    for ok in ["a".repeat(99), "ｱ".repeat(99), "あ".repeat(49) + "a"] {
        strings.set_title(&ok).unwrap();
        strings.set_image_file(&ok).unwrap();
    }
    for bad in ["a".repeat(100), "ｱ".repeat(100), "あ".repeat(50)] {
        let err = Err(EditError::TextTooManyBytes {
            length: 100,
            max: 99,
        });
        assert_eq!(strings.set_title(&bad), err);
        assert_eq!(strings.set_image_file(&bad), err);
    }
}

/// 追加や複製をしたパーツに、自身の番号が書き込まれることを確認する
#[test]
fn inserted_parts_record_their_id() {
    let mut doc = MapDocument::new();
    let parts = doc.object_parts_mut();
    let mut part = ObjectPart::new(ObjectKind::Message);
    part.set_image(Point::new(40, 0));
    assert_eq!(parts.push(part.clone()), Ok(1));
    parts.put(5, part).unwrap();
    // パーツを複製しても、番号は複製してはならない
    let copy = parts.get(5).unwrap().clone();
    parts.put(7, copy).unwrap();
    // ワード0: パーツ自身の番号
    let ids: Vec<u16> = parts.iter().map(|(_, p)| p.words()[0]).collect();
    assert_eq!(ids, [0, 1, 0, 0, 0, 5, 0, 7]);

    parts
        .put(7, ObjectPart::from_words([0; CHUNK_WORDS]))
        .unwrap();
    assert_eq!(parts.get(7).unwrap().words(), &[0; CHUNK_WORDS]);
}

/// 予約された番号までメッセージテーブルがないファイルでも、メッセージを正しく追加、
/// 設定できることを確認する
#[test]
fn reserved_messages_with_a_short_table() {
    let doc = with_message_count(1);
    assert_eq!(doc.strings().message_count(), 1);
    assert_eq!(reload(&doc), doc);

    let mut added = doc.clone();
    assert_eq!(added.strings_mut().add_message("hi"), Ok(10));
    assert_eq!(*reload(&added).strings().message(10).unwrap(), "hi");

    let mut system = doc.clone();
    system
        .strings_mut()
        .set_system_message(SystemMessage::UseItem, "use?")
        .unwrap();
    let system = reload(&system);
    assert_eq!(*system.strings().message(8).unwrap(), "use?");
    assert_eq!(
        *system
            .strings()
            .system_message(SystemMessage::ConfirmLink)
            .unwrap(),
        ""
    );

    let mut extend = doc;
    extend
        .strings_mut()
        .set_system_message(SystemMessage::GetItem, "got")
        .unwrap();
    assert_eq!(extend.strings().message_count(), 1);
}
