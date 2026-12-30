//! メッセージ、ワールド名、暗証番号、画像ファイル名の処理

use crate::error::{EditError, ParseError};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

/// 文字列1つの長さの上限。単位はUTF-16である
pub const MAX_TEXT_UNITS: usize = 1500;

/// 文字列1つの長さの上限。単位はShift_JISのバイト数で、改行は2バイト（CR LF）と数える
pub const MAX_TEXT_BYTES: usize = 1509;

/// ワールド名と画像ファイル名の長さの上限。単位はShift_JISのバイト数である
const MAX_NAME_BYTES: usize = 99;

/// メッセージ数の上限
pub const MAX_MESSAGES: usize = 5000;

/// 拡張システムメッセージの数。[`SystemMessage`]を参照
pub const EXTENDED_MESSAGES: usize = 20;

/// 予約されているメッセージ0〜9の数。0は「メッセージなし」、5〜8はシステムメッセージを
/// 表す
pub(crate) const RESERVED_MESSAGES: usize = 10;

/// ファイルに保存されている文字列。UTF-16のコード単位の列で表す
///
/// 既存のファイルにUTF-16として不正な並びがあっても、内容を変えずに保存できるように、
/// `String`ではなくコード単位のまま保持する。JavaScriptの文字列もUTF-16である
#[derive(Clone, Default, PartialEq, Eq)]
pub struct WwaText(Vec<u16>);

impl WwaText {
    /// 入力された文字列を検証する。NUL（ファイル内の区切り）を含む文字列と、長すぎる
    /// 文字列はエラーになる。改行は`\n`で保存するため、`\r`は取り除く
    pub fn new(s: &str) -> Result<Self, EditError> {
        let units: Vec<u16> = s
            .encode_utf16()
            .filter(|&u| u != u16::from(b'\r'))
            .collect();
        if units.contains(&0) {
            return Err(EditError::TextContainsNul);
        }
        if units.len() > MAX_TEXT_UNITS {
            return Err(EditError::TextTooLong {
                length: units.len(),
                max: MAX_TEXT_UNITS,
            });
        }
        check_shift_jis_length(s, MAX_TEXT_BYTES)?;
        Ok(Self(units))
    }

    /// 名前用の短い上限を使う[`new`](Self::new)
    fn new_name(s: &str) -> Result<Self, EditError> {
        let text = Self::new(s)?;
        check_shift_jis_length(s, MAX_NAME_BYTES)?;
        Ok(text)
    }

    /// ファイルから読んだコード単位を、内容を変えないように、検証せずに保持する
    pub(crate) fn from_units(units: Vec<u16>) -> Self {
        Self(units)
    }

    pub fn as_units(&self) -> &[u16] {
        &self.0
    }

    /// UTF-16のコード単位で数えた長さ
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// 対になっていないサロゲートはエラーにせず、U+FFFDに変換する。マップファイルの内容が
    /// 正しいとは限らないためである
    pub fn to_string_lossy(&self) -> String {
        char::decode_utf16(self.0.iter().copied())
            .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect()
    }
}

/// オリジナルのマップ作成ツールのバッファに入れたときのShift_JISのバイト数を見積もり、`max`を
/// 超える場合はエラーを返す。変換表は使わず、ASCIIと半角カタカナは1バイト、改行（CR LF）は
/// 2バイト、それ以外は最大の2バイトとして数える
fn check_shift_jis_length(s: &str, max: usize) -> Result<(), EditError> {
    let length = s
        .chars()
        .map(|c| match c {
            '\r' => 0,
            '\n' => 2,
            '\0'..='\x7F' | '\u{FF61}'..='\u{FF9F}' => 1,
            _ => 2,
        })
        .sum();
    if length > max {
        return Err(EditError::TextTooManyBytes { length, max });
    }
    Ok(())
}

impl fmt::Display for WwaText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string_lossy())
    }
}

impl fmt::Debug for WwaText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.to_string_lossy())
    }
}

impl PartialEq<&str> for WwaText {
    fn eq(&self, other: &&str) -> bool {
        self.0.iter().copied().eq(other.encode_utf16())
    }
}

/// システムメッセージ。空文字列は既定の文を表し、`"BLANK"`を指定すると表示されない。ただし、
/// [`SoundConfirm`](Self::SoundConfirm)では`"BLANK"`は無効である
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SystemMessage {
    /// `message[5]`: リンクするときに表示する確認メッセージ
    ConfirmLink,
    /// `message[6]`: 物を買うときに所持金が足りない場合のメッセージ
    InsufficientFunds,
    /// `message[7]`: 物を売るときにアイテムを持っていない場合のメッセージ
    NoItem,
    /// `message[8]`: アイテムを使用するときの確認メッセージ
    UseItem,
    /// `extend[0]`: クリック型アイテムを取ったときのメッセージ。最初の一度だけ表示される
    GetItem,
    /// `extend[1]`: アイテムがこれ以上持てないときのメッセージ
    FullItem,
    /// `extend[2]`: ゲームスタート時の、効果音を読み込むかどうかの確認メッセージ。`"ON"`か
    /// `"OFF"`の場合は、確認せずにその設定を適用する
    SoundConfirm,
}

/// [`SystemMessage`]が保存されているテーブル
enum MessageTable {
    Main,
    Extended,
}

impl SystemMessage {
    fn location(self) -> (MessageTable, usize) {
        match self {
            Self::ConfirmLink => (MessageTable::Main, 5),
            Self::InsufficientFunds => (MessageTable::Main, 6),
            Self::NoItem => (MessageTable::Main, 7),
            Self::UseItem => (MessageTable::Main, 8),
            Self::GetItem => (MessageTable::Extended, 0),
            Self::FullItem => (MessageTable::Extended, 1),
            Self::SoundConfirm => (MessageTable::Extended, 2),
        }
    }
}

/// マップのすべての文字列。パーツからメッセージテーブルへは、
/// 番号（[`crate::ObjectPart::message_index`]）で参照する
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StringTable {
    password: WwaText,
    title: WwaText,
    image_file: WwaText,
    legacy_password: WwaText,
    legacy_image_file: WwaText,
    messages: Vec<WwaText>,
    extend: Vec<WwaText>, // 要素数は常にEXTENDED_MESSAGES
}

impl StringTable {
    /// すべて空の文字列。予約されたメッセージの枠も用意する
    pub(crate) fn new() -> Self {
        let empty = WwaText::default;
        Self {
            password: empty(),
            title: empty(),
            image_file: empty(),
            legacy_password: empty(),
            legacy_image_file: empty(),
            messages: vec![empty(); RESERVED_MESSAGES],
            extend: vec![empty(); EXTENDED_MESSAGES],
        }
    }

    pub(crate) fn parse(units: &[u16], message_count: u16) -> Result<Self, ParseError> {
        let mut segments = units.split(|&u| u == 0);
        let mut next = || {
            segments
                .next()
                .map(|s| WwaText::from_units(s.to_vec()))
                .ok_or(ParseError::StringSectionTruncated)
        };

        let password = next()?;
        let messages = (0..message_count)
            .map(|_| next())
            .collect::<Result<Vec<_>, _>>()?;
        let title = next()?;
        let legacy_password = next()?;
        let legacy_image_file = next()?;
        let image_file = next()?;
        let extend = (0..EXTENDED_MESSAGES)
            .map(|_| next())
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self {
            password,
            title,
            image_file,
            legacy_password,
            legacy_image_file,
            messages,
            extend,
        })
    }

    pub(crate) fn encode(&self) -> Vec<u16> {
        let mut out = Vec::new();
        let mut push = |t: &WwaText| {
            out.extend_from_slice(t.as_units());
            out.push(0);
        };
        push(&self.password);
        self.messages.iter().for_each(&mut push);
        push(&self.title);
        push(&self.legacy_password);
        push(&self.legacy_image_file);
        push(&self.image_file);
        self.extend.iter().for_each(&mut push);
        out
    }

    pub fn title(&self) -> &WwaText {
        &self.title
    }

    pub fn set_title(&mut self, s: &str) -> Result<(), EditError> {
        self.title = WwaText::new_name(s)?;
        Ok(())
    }

    /// 暗証番号。設定されていない場合は`None`を返す
    ///
    /// マップの読み書きに暗証番号は必須でない
    pub fn password(&self) -> Option<u32> {
        password::decode(&self.password)
    }

    /// 保存されている暗証番号の文字列。元の番号に戻さず、保存用に変換された値のまま返す
    pub fn password_raw(&self) -> &WwaText {
        &self.password
    }

    /// 暗証番号を設定または削除する。1〜999999のうち9999以外でなければならない
    pub fn set_password(&mut self, password: Option<u32>) -> Result<(), EditError> {
        self.password = match password {
            None => WwaText::default(),
            Some(n) if (1..=999_999).contains(&n) && n != 9999 => password::encode(n),
            Some(password) => return Err(EditError::InvalidPassword { password }),
        };
        Ok(())
    }

    /// パーツの画像ファイル名（例: `caves01.gif`）
    pub fn image_file(&self) -> &WwaText {
        &self.image_file
    }

    /// フォルダーを含まないファイル名を指定する。画像はマップと同じフォルダーに置く
    pub fn set_image_file(&mut self, s: &str) -> Result<(), EditError> {
        self.image_file = WwaText::new_name(s)?;
        Ok(())
    }

    /// ごく古いバージョンのエディタで使われていた`.bmp`の画像名
    pub fn legacy_image_file(&self) -> &WwaText {
        &self.legacy_image_file
    }

    pub fn set_legacy_image_file(&mut self, s: &str) -> Result<(), EditError> {
        self.legacy_image_file = WwaText::new_name(s)?;
        Ok(())
    }

    /// `index`番目の拡張システムメッセージ。[`EXTENDED_MESSAGES`]個の範囲を超えている
    /// 場合は`None`を返す。意味の分かっているものは、
    /// [`system_message`](Self::system_message)でも取得できる
    pub fn extended_message(&self, index: usize) -> Option<&WwaText> {
        self.extend.get(index)
    }

    pub fn set_extended_message(&mut self, index: usize, s: &str) -> Result<(), EditError> {
        let count = self.extend.len();
        let slot = self
            .extend
            .get_mut(index)
            .ok_or(EditError::NoSuchSlot { index, count })?;
        *slot = WwaText::new(s)?;
        Ok(())
    }

    pub fn message_count(&self) -> u16 {
        self.messages.len() as u16
    }

    /// テーブルの末尾を超えている場合は`None`を返す
    pub fn message(&self, index: u16) -> Option<&WwaText> {
        self.messages.get(usize::from(index))
    }

    /// `index`番のメッセージを置き換える。テーブルの末尾を超えている場合は
    /// [`EditError::NoSuchMessage`]を返す。追加には[`add_message`](Self::add_message)を
    /// 使う
    pub fn set_message(&mut self, index: u16, s: &str) -> Result<(), EditError> {
        let count = self.message_count();
        let slot = self
            .messages
            .get_mut(usize::from(index))
            .ok_or(EditError::NoSuchMessage { index, count })?;
        *slot = WwaText::new(s)?;
        Ok(())
    }

    /// メッセージを追加し、パーツの[`message_index`](crate::ObjectPart::message_index)に
    /// 使う番号を返す。予約された0〜9は返さない
    pub fn add_message(&mut self, s: &str) -> Result<u16, EditError> {
        if self.messages.len() >= MAX_MESSAGES {
            return Err(EditError::TooManyMessages);
        }
        let text = WwaText::new(s)?;
        self.fill_reserved();
        self.messages.push(text);
        Ok((self.messages.len() - 1) as u16)
    }

    /// 予約された枠が足りない場合に、空のメッセージで補う。末尾の空のメッセージを省略した
    /// ファイルでは、メッセージの数が予約された枠の数より少ないことがある
    fn fill_reserved(&mut self) {
        if self.messages.len() < RESERVED_MESSAGES {
            self.messages
                .resize_with(RESERVED_MESSAGES, WwaText::default);
        }
    }

    /// システムメッセージ。メッセージテーブルが短く、その番号がない場合は`None`を返す
    pub fn system_message(&self, which: SystemMessage) -> Option<&WwaText> {
        let (table, index) = which.location();
        match table {
            MessageTable::Main => self.messages.get(index),
            MessageTable::Extended => self.extend.get(index),
        }
    }

    /// 特別な値（空文字列、`"BLANK"`、`"ON"`、`"OFF"`）の意味は、[`SystemMessage`]を
    /// 参照
    pub fn set_system_message(&mut self, which: SystemMessage, s: &str) -> Result<(), EditError> {
        let text = WwaText::new(s)?;
        let (table, index) = which.location();
        let table = match table {
            MessageTable::Main => &mut self.messages,
            MessageTable::Extended => &mut self.extend,
        };
        if index >= table.len() {
            table.resize_with(RESERVED_MESSAGES, WwaText::default);
        }
        table[index] = text;
        Ok(())
    }
}

/// 暗証番号と保存用の値を相互に変換する。保存用の値は、番号に一次式を適用した結果を10進数で
/// 表記し、末尾に数字を1桁付けたものである。この1桁は読み取り時に捨てる
pub(crate) mod password {
    use super::WwaText;
    use alloc::string::ToString;

    /// Cの`atoi`に相当する処理。ここで扱うのは負でない数だけなので、先頭に並ぶ数字だけを
    /// 読む。数字がない場合は0、桁あふれする場合は最大値を返す
    pub(crate) fn leading_number(units: &[u16]) -> i64 {
        units
            .iter()
            .map_while(|&u| char::from_u32(u.into())?.to_digit(10))
            .fold(0i64, |n, d| n.saturating_mul(10).saturating_add(d.into()))
    }

    pub(crate) fn encode(n: u32) -> WwaText {
        let n = u64::from(n);
        let stored = ((n + 2357) * 17 + 1197) * 10 + n % 9;
        WwaText::from_units(stored.to_string().encode_utf16().collect())
    }

    pub(super) fn decode(text: &WwaText) -> Option<u32> {
        let stored = leading_number(text.as_units());
        let n = (stored / 10 - 1197) / 17 - 2357;
        u32::try_from(n).ok().filter(|&n| n != 0)
    }
}
