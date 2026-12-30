use crate::Language;
use alloc::format;
use alloc::string::String;
use core::fmt;

/// マップファイルの読み込み（[`crate::MapDocument::parse`]）で起きるエラー
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    /// 圧縮データの終端（`00 00 00`）が見つからない
    NoTerminator,
    /// ヘッダーに書かれた大きさより短い
    TooShort { length: usize, least: usize },
    /// [`crate::codec::DecodeOptions::max_decompressed_size`]を超える、展開後の大きさ
    TooLarge { size: usize, max: usize },
    /// チェックサムの不一致
    ChecksumMismatch { stored: u16, actual: u16 },
    /// このクレートが対応していないマップ形式のバージョン。
    /// [`crate::codec::DecodeOptions::allow_unsupported_version`]を参照
    UnsupportedVersion { version: u8 },
    /// ヘッダーに書かれた数より少ない文字列リスト
    StringSectionTruncated,
}

impl ParseError {
    pub fn message(&self, language: Language) -> String {
        match self {
            Self::NoTerminator => language
                .pick(
                    "no end-of-compressed-data terminator found",
                    "圧縮データの終端が見つかりません",
                )
                .into(),
            Self::TooShort { length, least } => language.pick(
                format!("section too short: {length} bytes (needs {least})"),
                format!("データが途中で切れています（{length}バイト、必要なのは{least}バイト）"),
            ),
            Self::TooLarge { size, max } => language.pick(
                format!("decompressed data too large: {size} bytes (max {max})"),
                format!("展開後のデータが大きすぎます（{size}バイト、上限は{max}バイト）"),
            ),
            Self::ChecksumMismatch { stored, actual } => language.pick(
                format!("checksum mismatch: file says {stored}, data is {actual}"),
                format!("データが壊れています（チェックサムの記録は{stored}、実際は{actual}）"),
            ),
            Self::UnsupportedVersion { version } => language.pick(
                format!("unsupported map format version: {version}"),
                format!("対応していない形式のバージョンです（{version}）"),
            ),
            Self::StringSectionTruncated => language
                .pick(
                    "string section ended before all declared entries",
                    "文字列のデータが途中で切れています",
                )
                .into(),
        }
    }
}

impl core::error::Error for ParseError {}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.message(Language::English))
    }
}

/// [`crate::MapDocument`]の編集で起きるエラー
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EditError {
    /// マップ範囲外の座標
    OutOfBounds { x: u16, y: u16, size: u16 },
    /// ファイル形式で決められた長さの上限を超える文字列
    TextTooLong { length: usize, max: usize },
    /// Shift_JISでのバイト数が上限を超える文字列
    TextTooManyBytes { length: usize, max: usize },
    /// 暗証番号として使えない値（[`crate::StringTable::set_password`]を参照）
    InvalidPassword { password: u32 },
    /// 文字列に含まれるU+0000。ファイル内での文字列の区切りがNULなので、使用できない
    TextContainsNul,
    /// メッセージテーブルの空きの不足（[`crate::MAX_MESSAGES`]を参照）
    TooManyMessages,
    /// パーツテーブルの空きの不足か、番号の上限の超過（[`crate::MAX_PARTS`]を参照）
    TooManyParts,
    /// パーツ番号0の定義。「何もない」ことを表す番号なので、定義できない
    ReservedPartId,
    /// データがすべて0で、空の枠と区別できないパーツ
    EmptyPart,
    /// メッセージテーブルの要素数以上のメッセージ番号
    NoSuchMessage { index: u16, count: u16 },
    /// その項目に保存できる範囲の外の数値
    ValueOutOfRange { value: i32, min: i32, max: i32 },
    /// 範囲外の枠の番号。この枠の数は、パーツごとに決まっている
    NoSuchSlot { index: usize, count: usize },
    /// パーツの種類にない項目か、専用のメソッドがある項目
    NotApplicable,
    /// ジャンプ先に指定できない、プレーヤーの位置
    PlayerCoordNotAllowed,
    /// オリジナルのマップ作成ツールで作れないマップサイズ（[`crate::MapDocument::resize`]を参照）
    InvalidMapSize { size: u16 },
    /// マップの縮小によって外に出る、パーツ、初期位置、ゲームオーバー位置のいずれか。
    /// 値はその座標を表す
    ResizeCutsContent { x: u16, y: u16 },
}

impl EditError {
    /// `min..=max`の範囲にある`value`を、ワードに変換する
    pub(crate) fn check_range(value: i32, min: i32, max: i32) -> Result<u16, Self> {
        if (min..=max).contains(&value) {
            Ok(value as u16)
        } else {
            Err(Self::ValueOutOfRange { value, min, max })
        }
    }
}

impl EditError {
    /// `Display`で表示される説明を、指定した言語で返す
    pub fn message(&self, language: Language) -> String {
        match self {
            Self::OutOfBounds { x, y, size } => language.pick(
                format!("({x}, {y}) is outside the {size}x{size} map"),
                format!("({x}, {y}) は{size}×{size}のマップの外です"),
            ),
            Self::TextTooLong { length, max } => language.pick(
                format!("text too long: {length} characters (max {max})"),
                format!("メッセージが長すぎます（{length}文字、上限は{max}文字）"),
            ),
            Self::TextTooManyBytes { length, max } => language.pick(
                format!(
                    "text too long: {length} bytes (max {max}; \
                     full-width characters and newlines take 2 bytes)"
                ),
                format!("長すぎます（{length}バイト、上限は{max}バイト。全角文字と改行は2バイト）"),
            ),
            Self::InvalidPassword { password } => language.pick(
                format!("invalid password {password} (must be 1..=999999 and not 9999)"),
                format!("暗証番号{password}は使えません（1〜999999、ただし9999を除く）"),
            ),
            Self::TextContainsNul => language
                .pick(
                    "text may not contain U+0000",
                    "使えない制御文字（U+0000）が含まれています",
                )
                .into(),
            Self::TooManyMessages => language
                .pick(
                    "message table is full",
                    "メッセージの数が上限に達しています",
                )
                .into(),
            Self::TooManyParts => language
                .pick("part table is full", "パーツの数が上限に達しています")
                .into(),
            Self::ReservedPartId => language
                .pick(
                    "id 0 is reserved for \"nothing\"",
                    "パーツ番号0は「何もない」ことを表すため、定義できません",
                )
                .into(),
            Self::EmptyPart => language
                .pick(
                    "without any attributes this is an empty slot, not a part; \
                     set an image other than (0, 0)",
                    "このままでは空の枠とみなされます。(0, 0)以外の画像を選んでください",
                )
                .into(),
            Self::NoSuchMessage { index, count } => language.pick(
                format!("no message at index {index} (table has {count})"),
                format!("メッセージ{index}番はありません（全部で{count}件）"),
            ),
            Self::ValueOutOfRange { value, min, max } => language.pick(
                format!("value {value} is outside {min}..={max}"),
                format!("{value}は範囲外です（{min}〜{max}）"),
            ),
            Self::NoSuchSlot { index, count } => language.pick(
                format!("no slot {index} (there are {count})"),
                format!("枠{index}番はありません（全部で{count}個）"),
            ),
            Self::NotApplicable => language
                .pick(
                    "this field doesn't exist here (check the part's kind)",
                    "この種類のパーツにはない項目です",
                )
                .into(),
            Self::PlayerCoordNotAllowed => language
                .pick(
                    "a jump destination can't be the player's position",
                    "ジャンプ先にプレーヤーの位置は指定できません",
                )
                .into(),
            Self::InvalidMapSize { size } => language.pick(
                format!("invalid map size: {size} (must be 101, 151, ..., 1001)"),
                format!("マップサイズ{size}は使えません（101、151、…、1001）"),
            ),
            Self::ResizeCutsContent { x, y } => language.pick(
                format!("resizing would cut off content at ({x}, {y})"),
                format!("({x}, {y}) にあるものが切り取られるため、小さくできません"),
            ),
        }
    }
}

impl core::error::Error for EditError {}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.message(Language::English))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::borrow::ToOwned;
    use alloc::vec::Vec;

    /// 説明文に含まれる数値。順序は問わない
    fn numbers(text: &str) -> Vec<String> {
        let mut found: Vec<String> = text
            .split(|c: char| !c.is_ascii_digit())
            .filter(|n| !n.is_empty())
            .map(str::to_owned)
            .collect();
        found.sort();
        found
    }

    /// エラーの説明文に日本語訳があり、含まれる数値が英語と同じであることを確認する
    #[test]
    fn japanese_messages_have_the_same_numbers() {
        let parse = [
            ParseError::NoTerminator,
            ParseError::TooShort {
                length: 5,
                least: 6,
            },
            ParseError::TooLarge { size: 7, max: 8 },
            ParseError::ChecksumMismatch {
                stored: 5,
                actual: 6,
            },
            ParseError::UnsupportedVersion { version: 5 },
            ParseError::StringSectionTruncated,
        ];
        let edit = [
            EditError::OutOfBounds {
                x: 5,
                y: 6,
                size: 7,
            },
            EditError::TextTooLong { length: 5, max: 6 },
            EditError::TextTooManyBytes { length: 5, max: 6 },
            EditError::InvalidPassword { password: 5 },
            EditError::TextContainsNul,
            EditError::TooManyMessages,
            EditError::TooManyParts,
            EditError::ReservedPartId,
            EditError::EmptyPart,
            EditError::NoSuchMessage { index: 5, count: 6 },
            EditError::ValueOutOfRange {
                value: 5,
                min: 6,
                max: 7,
            },
            EditError::NoSuchSlot { index: 5, count: 6 },
            EditError::NotApplicable,
            EditError::PlayerCoordNotAllowed,
            EditError::InvalidMapSize { size: 5 },
            EditError::ResizeCutsContent { x: 5, y: 6 },
        ];
        let both = |f: &dyn Fn(Language) -> String| (f(Language::English), f(Language::Japanese));
        let parse = parse.iter().map(|e| both(&|l| e.message(l)));
        let edit = edit.iter().map(|e| both(&|l| e.message(l)));
        for (en, ja) in parse.chain(edit) {
            assert!(!ja.is_ascii(), "{ja}");
            assert_eq!(numbers(&en), numbers(&ja), "{en} / {ja}");
        }
    }
}
