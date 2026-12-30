//! 壊れたファイルのテスト

use std::fs;
use wwamap::codec::DecodeOptions;
use wwamap::MapDocument;

struct Rng(u32);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as usize % n
    }
}

#[test]
fn damaged_files() {
    let lenient = DecodeOptions {
        validate_checksum: false,
        max_decompressed_size: 1 << 20,
        allow_unsupported_version: true,
    };
    let mut rng = Rng(0x2545F491);
    let (mut parsed, mut failed) = (0, 0);
    for path in [
        "tests/wwamk310/mapdata/caves01.dat",
        "tests/wwamk294b/caves01.dat",
    ] {
        let original = fs::read(path).unwrap();
        for round in 0..1500 {
            let mut data = original.clone();
            for _ in 0..=rng.below(4) {
                let range = if round % 2 == 0 { 60 } else { data.len() };
                let at = rng.below(range);
                match rng.below(4) {
                    0 => drop(data.remove(at)),
                    1 => data.insert(at, rng.below(256) as u8),
                    _ => data[at] = rng.below(256) as u8,
                }
            }
            if rng.below(4) == 0 {
                data.truncate(rng.below(data.len()));
            }
            let _ = MapDocument::parse(&data);
            match MapDocument::parse_with(&data, &lenient) {
                Ok(doc) => {
                    parsed += 1;
                    let again = MapDocument::parse_with(&doc.to_bytes(), &lenient);
                    assert!(again.as_ref() == Ok(&doc), "{path} round {round}");
                }
                Err(_) => failed += 1,
            }
        }
    }
    assert!(
        parsed > 100 && failed > 100,
        "{parsed} parsed, {failed} failed"
    );
}
