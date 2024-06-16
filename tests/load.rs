use libwwamap::{
    binary::Binary,
    coord::{AbsCoord, TileCoord},
    entity::object::{Message, MoveTo, Normal, ObjectType},
    image::Image,
    string::array::Meta,
    wwamap::WWAMap,
};
use std::{fs, path::Path};

#[test]
fn meta_check() {
    libwwamap::apply_log();
    let path = Path::new("tests/wwamk310/mapdata/caves01.dat");
    let buf: Vec<u8> = fs::read(path).unwrap();

    let bin: Binary = Binary::decode(&buf, None).unwrap();
    let wwamap: WWAMap = bin.try_into().unwrap();
    assert_eq!(wwamap.version, 31);
    assert_eq!(wwamap.player.position, AbsCoord { x: 5, y: 69 });
    assert_eq!(wwamap.player.gameover_position, AbsCoord { x: 25, y: 17 });
    assert_eq!(wwamap.player.energy_max, 0);
    assert_eq!(wwamap.player.status.energy, 1000);
    assert_eq!(wwamap.player.status.strength, 40);
    assert_eq!(wwamap.player.status.defence, 20);
    assert_eq!(wwamap.player.status.gold, 0);
    assert_eq!(wwamap.string[Meta::Password], "");
    assert_eq!(wwamap.string[Meta::Title], "Cave Dungeon Level 1");
    assert_eq!(wwamap.string[Meta::ImgFile], "caves01.gif");
    assert_eq!(wwamap.string[Meta::ConfirmLink], "");
    assert_eq!(wwamap.string[Meta::InsufficientFunds], "");
    assert_eq!(wwamap.string[Meta::NoItem], "");
    assert_eq!(wwamap.string[Meta::UseItem], "");
    assert_eq!(wwamap.string[Meta::GetItem], "");
    assert_eq!(wwamap.string[Meta::FullItem], "");
    assert_eq!(wwamap.string[Meta::SoundConfirm], "");
    assert_eq!(wwamap.object[0], ObjectType::Normal);
    assert_eq!(wwamap.object[28], ObjectType::Status);
    let part_42 = wwamap.object.get(42).unwrap();
    let part_42_property: Message = part_42.try_into().unwrap();
    assert_eq!(part_42, ObjectType::Door);
    assert_eq!(
        part_42_property.image,
        Image(AbsCoord { x: 0, y: 160 }, AbsCoord { x: 0, y: 0 })
    );
    assert_eq!(part_42_property.move_to, MoveTo::None);
    let part_1 = wwamap.object.get(1).unwrap();
    assert_eq!(part_1, ObjectType::Message);
    let part_1_property: Message = part_1.try_into().unwrap();
    assert_eq!(
        part_1_property.image,
        Image(AbsCoord { x: 0, y: 360 }, AbsCoord { x: 40, y: 360 })
    );
    assert_eq!(
        TileCoord::from(part_1_property.image.0),
        TileCoord { x: 0, y: 9 }
    );
    assert_eq!(
        TileCoord::from(part_1_property.image.1),
        TileCoord { x: 1, y: 9 }
    );
    assert_eq!(part_1_property.move_to, MoveTo::None);
    for i in 1..28 {
        assert_eq!(wwamap.object[i], ObjectType::Message);
    }
}
