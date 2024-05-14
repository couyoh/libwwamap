use libwwamap::{
    binary::Binary,
    entity::object::{Message, MoveTo, Normal, ObjectType},
    string::array::Meta,
    tiled::{AbsCoord, Image, TileCoord},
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
    let part_62 = wwamap.object.get(62).unwrap();
    assert_eq!(part_62, ObjectType::Normal);
    let part_62_property: Normal = part_62.try_into().unwrap();
    assert_eq!(part_62_property.image.frame_1, AbsCoord { x: 40, y: 0 });
    assert_eq!(part_62_property.image.frame_2, AbsCoord { x: 0, y: 0 });
    assert_eq!(part_62_property.can_pass, true);
    assert_eq!(part_62_property.move_to, MoveTo::None);
    let part_1 = wwamap.object.get(1).unwrap();
    assert_eq!(part_1, ObjectType::Message);
    let part_1_property: Message = part_1.try_into().unwrap();
    assert_eq!(part_1_property.image.frame_1, AbsCoord { x: 0, y: 360 });
    assert_eq!(
        TileCoord::from(part_1_property.image.frame_1),
        TileCoord { x: 0, y: 9 }
    );
    assert_eq!(part_1_property.image.frame_2, AbsCoord { x: 40, y: 360 });
    assert_eq!(
        TileCoord::from(part_1_property.image.frame_2),
        TileCoord { x: 1, y: 9 }
    );
    assert_eq!(part_1_property.move_to, MoveTo::None);
    for i in 1..28 {
        assert_eq!(wwamap.object[i], ObjectType::Message);
    }
}
