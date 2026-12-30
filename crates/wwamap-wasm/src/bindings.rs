use serde::Serialize;
use std::cell::Cell;
use tsify::Tsify;
use wasm_bindgen::prelude::*;
use wwamap::codec::DecodeOptions;
use wwamap::{
    EditError, Language, MapDocument, MapPart, ObjectPart, ParseError, Point, Severity,
    SystemMessage as CoreSystemMessage, CELL_PX, ITEM_SLOTS,
};
use wwamap_types::{define_part, PartData, PartLayer, PartLike, PlayerData, PointData};

// 種類の名前はwwamapの`ObjectKind::name`と`MapKind::name`の戻り値である。
// `CommonPartAttrs`と`ObjectPartAttrs`では、パーツの種類によって省略されるフィールド
// だけを省略可能にする。`ObjectOnly`は、背景パーツに指定するとwwamapでエラーになる
// フィールドを表す。変数に入れてから渡した場合も型エラーになるように、`never`にする
#[wasm_bindgen(typescript_custom_section)]
const PART_TYPES: &str = r#"
/**
 * 物体パーツの種類の名前。物体は、プレーヤーが触れたときに作動する
 *
 * - `"Normal"`: 通常物体。動作はない。`mode`が1の場合は通り抜けられる
 * - `"Message"`: メッセージ
 * - `"UrlGate"`: URLゲート。メッセージに書いたURLに移動する
 * - `"Status"`: ステータス変化。プレーヤーのステータスと所持金を増減する
 * - `"Item"`: アイテム。アイテムボックスに入る
 * - `"Door"`: 扉。鍵になるアイテムを持っていると開く
 * - `"Monster"`: モンスター。プレーヤーと戦う
 * - `"Score"`: スコア表示。ステータスと所持金から計算した成績を表示する
 * - `"Sell"`: 物を売る。プレーヤーにアイテムやステータスを売る
 * - `"Buy"`: 物を買う。プレーヤーからアイテムを買い取る
 * - `"Random"`: ランダム選択。候補のうちの1つに置き換わる
 * - `"Select"`: 二者択一。「はい」と「いいえ」のどちらを選ぶかで、出現するパーツが変わる
 * - `"LocalGate"`: ジャンプゲート。マップ内の別の位置に移動する
 * - `"Unknown"`: このライブラリで定義されていない種類
 */
export type ObjectPartKind =
    | "Normal"
    | "Message"
    | "UrlGate"
    | "Status"
    | "Item"
    | "Door"
    | "Monster"
    | "Score"
    | "Sell"
    | "Buy"
    | "Random"
    | "Select"
    | "LocalGate"
    | "Unknown";

/**
 * 背景パーツの種類の名前
 *
 * - `"Street"`: 道
 * - `"Wall"`: 壁
 * - `"LocalGate"`: ジャンプゲート。マップ内の別の位置に移動する
 * - `"WorldGate"`: 不明
 * - `"UrlGate"`: URLゲート。メッセージに書いたURLに移動する
 * - `"Unknown"`: このライブラリで定義されていない種類
 */
export type MapPartKind =
    | "Street"
    | "Wall"
    | "LocalGate"
    | "WorldGate"
    | "UrlGate"
    | "Unknown";

type ObjectOnly = "mode" | "energy" | "strength" | "defence" | "gold" | "movement" | "randomParts";

/** 物体パーツの属性。パーツの定義と変更に使う。省略したフィールドは変更しない */
export type ObjectPartData = Omit<PartData, "kind"> & { kind?: ObjectPartKind };

/** 背景パーツの属性。パーツの定義と変更に使う。省略したフィールドは変更しない。物体専用のフィールドは指定できない */
export type MapPartData = Omit<PartData, "kind" | ObjectOnly> & { kind?: MapPartKind } & {
    [K in ObjectOnly]?: never;
};

/** 背景パーツと物体パーツに共通する属性 */
export type CommonPartAttrs = Required<Pick<PartData, "appearances">> &
    Pick<PartData, "item" | "number" | "sound" | "jump">;

/** 物体パーツだけの属性 */
export type ObjectPartAttrs = Required<Pick<PartData, "mode">> &
    Pick<PartData, "energy" | "strength" | "defence" | "gold" | "movement" | "randomParts">;
"#;

thread_local! {
    static LANGUAGE: Cell<Language> = const { Cell::new(Language::English) };
}

fn language() -> Language {
    LANGUAGE.get()
}

/// エラーの説明や`check()`の結果に使える言語
#[wasm_bindgen(js_name = WWALanguage)]
#[derive(Clone, Copy)]
pub enum WwaLanguage {
    English = "en",
    Japanese = "ja",
}

/// エラーの説明や`check()`の結果に使う言語を設定する。既定は英語である
#[wasm_bindgen(js_name = setLanguage)]
pub fn set_language(language: WwaLanguage) -> Result<(), Failure> {
    LANGUAGE.set(match language {
        WwaLanguage::English => Language::English,
        WwaLanguage::Japanese => Language::Japanese,
        _ => return Err(Failure::new("unknown language (use en or ja)")),
    });
    Ok(())
}

/// JavaScriptの`Error`。`message`のほかに`detail`を持つ。`detail`は`message`から
/// 先頭のフィールド名を除いたもので、入力欄の横への表示に使う
pub struct Failure(JsValue);

impl Failure {
    fn new(message: &str) -> Self {
        Self::with_detail(message, message)
    }

    fn with_detail(message: &str, detail: &str) -> Self {
        let error = js_sys::Error::new(message);
        // 作成した直後のオブジェクトなので失敗しない
        let _ = js_sys::Reflect::set(&error, &"detail".into(), &detail.into());
        Self(error.into())
    }
}

impl From<Failure> for JsValue {
    fn from(failure: Failure) -> Self {
        failure.0
    }
}

fn edit_err(e: EditError) -> Failure {
    Failure::new(&e.message(language()))
}

fn parse_err(e: ParseError) -> Failure {
    Failure::new(&e.message(language()))
}

/// 読み込めないマップの問題をすべて集める。無視できる問題が見つかるたびに、それを無視して
/// 読み込み直す。読み込めるか、無視できない問題が見つかったら終える
fn parse_problems(bytes: &[u8]) -> Failure {
    let mut options = DecodeOptions::default();
    let mut problems = Vec::new();
    while let Err(e) = MapDocument::parse_with(bytes, &options) {
        problems.push(e.message(language()));
        match e {
            ParseError::ChecksumMismatch { .. } => options.validate_checksum = false,
            ParseError::UnsupportedVersion { .. } => options.allow_unsupported_version = true,
            _ => break,
        }
    }
    Failure::new(&problems.join("\n"))
}

fn exact<T, const N: usize>(what: &str, v: Vec<T>) -> Result<[T; N], Failure> {
    v.try_into()
        .map_err(|_| Failure::new(&format!("{what} must have exactly {N} entries")))
}

fn from_js<T: serde::de::DeserializeOwned>(value: JsValue) -> Result<T, Failure> {
    serde_wasm_bindgen::from_value(value).map_err(|e| Failure::new(&e.to_string()))
}

fn to_js<T: Serialize>(value: &T) -> Result<JsValue, Failure> {
    serde_wasm_bindgen::to_value(value).map_err(|e| Failure::new(&e.to_string()))
}

/// ピクセル位置`p`を含むマスの列と行
fn image_cell(p: Point) -> PointData {
    PointData {
        x: p.x / CELL_PX,
        y: p.y / CELL_PX,
    }
}

fn common_attrs(p: &impl PartLike) -> PartData {
    let d = p.to_data();
    PartData {
        item: d.item,
        number: d.number,
        sound: d.sound,
        jump: d.jump,
        appearances: d.appearances,
        ..PartData::default()
    }
}

fn object_attrs(p: &ObjectPart) -> PartData {
    let d = p.to_data();
    PartData {
        mode: d.mode,
        energy: d.energy,
        strength: d.strength,
        defence: d.defence,
        gold: d.gold,
        movement: d.movement,
        random_parts: d.random_parts,
        ..PartData::default()
    }
}

/// パーツの基本情報
#[derive(Serialize, Tsify)]
#[serde(rename_all = "camelCase")]
struct PartInfo {
    id: u16,
    /// 種類の名前。例: `"Message"`、`"Door"`、`"Unknown"`。ライブラリの
    /// バージョンが変わっても変わらない
    #[tsify(type = "ObjectPartKind | MapPartKind")]
    kind: String,
    /// ファイルに保存されている種類の番号。`kind`が`"Unknown"`のときに使う
    kind_code: u16,
    /// メッセージテーブルの番号。0はメッセージがないことを表す
    message_index: u16,
    /// 画像ファイル内での位置。0から数えた列（x）と行（y）で表す。元のファイルの値が40の
    /// 倍数でない場合は、切り捨てる。正確なピクセル値は`words`にある
    image: PointData,
    /// 物体のアニメーションの2コマ目。形式は`image`と同じで、(0, 0)は2コマ目が
    /// ないことを表す
    image_alt: PointData,
    /// 種類、画像、生命力などの属性を、ファイルと同じ60ワード（1ワードは2バイト）で
    /// 表した配列。編集して、`putObjectPart`か`putMapPart`に渡すこともできる
    words: Vec<u16>,
}

/// `check()`で見つかった問題
#[derive(Serialize, Tsify)]
struct Issue {
    #[tsify(type = "\"error\" | \"warning\"")]
    severity: &'static str,
    message: String,
}

/// システムメッセージ。空文字列を指定すると既定の文になり、`"BLANK"`を指定すると表示
/// されない。確認のメッセージに`"BLANK"`を指定すると、「はい」と同じ扱いになる。ただし、
/// `SoundConfirm`では`"BLANK"`は無効である
#[wasm_bindgen(js_name = WWASystemMessage)]
#[derive(Clone, Copy)]
pub enum WwaSystemMessage {
    /// リンクするときに表示する確認メッセージ
    ConfirmLink,
    /// 物を買うときに所持金が足りない場合のメッセージ
    InsufficientFunds,
    /// 物を売るときにアイテムを持っていない場合のメッセージ
    NoItem,
    /// アイテムを使用するときの確認メッセージ
    UseItem,
    /// クリック型アイテムを取ったときのメッセージ。最初の一度だけ表示される
    GetItem,
    /// アイテムがこれ以上持てないときのメッセージ
    FullItem,
    /// ゲームスタート時の、効果音を読み込むかどうかの確認メッセージ。`"ON"`か`"OFF"`の
    /// 場合は、確認せずにその設定を適用する
    SoundConfirm,
}

impl From<WwaSystemMessage> for CoreSystemMessage {
    fn from(m: WwaSystemMessage) -> Self {
        match m {
            WwaSystemMessage::ConfirmLink => Self::ConfirmLink,
            WwaSystemMessage::InsufficientFunds => Self::InsufficientFunds,
            WwaSystemMessage::NoItem => Self::NoItem,
            WwaSystemMessage::UseItem => Self::UseItem,
            WwaSystemMessage::GetItem => Self::GetItem,
            WwaSystemMessage::FullItem => Self::FullItem,
            WwaSystemMessage::SoundConfirm => Self::SoundConfirm,
        }
    }
}

/// 編集できるWWAのマップ。`new WWADocument(bytes)`で読み込み、各メソッドで編集し、
/// `toBytes()`で保存用のバイト列に変換する
#[wasm_bindgen(js_name = WWADocument)]
pub struct WwaDocument(MapDocument);

#[wasm_bindgen(js_class = WWADocument)]
impl WwaDocument {
    /// `.dat`ファイルを読み込む。内容が壊れている場合、チェックサムが合わない場合、
    /// 対応していないバージョンの場合は例外を投げる。問題が複数ある場合は、例外の
    /// `message`にすべての問題を1行に1つずつ書く
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8]) -> Result<WwaDocument, Failure> {
        console_error_panic_hook::set_once();
        MapDocument::parse(bytes)
            .map(Self)
            .map_err(|_| parse_problems(bytes))
    }

    /// コンストラクターでは例外になる、チェックサムが合わないマップと、対応していない
    /// バージョンのマップも読み込む。結果が正しいとは限らないため、先に利用者に警告する必要が
    /// ある。途中で切れているなど、読み取れないマップの場合は例外を投げる
    #[wasm_bindgen(js_name = parseUnsupported)]
    pub fn parse_unsupported(bytes: &[u8]) -> Result<WwaDocument, Failure> {
        console_error_panic_hook::set_once();
        let options = DecodeOptions {
            validate_checksum: false,
            allow_unsupported_version: true,
            ..DecodeOptions::default()
        };
        MapDocument::parse_with(bytes, &options)
            .map(Self)
            .map_err(parse_err)
    }

    /// 101×101マスの空のマップ
    #[wasm_bindgen(js_name = createEmpty)]
    pub fn create_empty() -> WwaDocument {
        console_error_panic_hook::set_once();
        Self(MapDocument::new())
    }

    /// マップサイズ（1辺のマス数。101, 151, ..., 1001）を変更する。マップの外に出る内容が
    /// ある場合は、何も変更せずに例外を投げる
    pub fn resize(&mut self, size: u16) -> Result<(), Failure> {
        self.0.resize(size).map_err(edit_err)
    }

    /// マップをファイルに保存するバイト列（`Uint8Array`）に変換する。圧縮とチェックサムの
    /// 計算も行う
    #[wasm_bindgen(js_name = toBytes)]
    pub fn to_bytes(&self) -> Vec<u8> {
        self.0.to_bytes()
    }

    /// ファイル形式のバージョン。例: 31は3.1を表す
    #[wasm_bindgen(getter)]
    pub fn version(&self) -> u8 {
        self.0.version()
    }

    /// マップサイズ。マップは正方形で、1辺のマス数で表す
    #[wasm_bindgen(getter)]
    pub fn size(&self) -> u16 {
        self.0.size()
    }

    /// 誤りを検査し、深刻な順に並べた`{ severity: "error" | "warning", message }`の
    /// リストを返す。見つからない場合は空のリストを返す
    #[wasm_bindgen(unchecked_return_type = "Issue[]")]
    pub fn check(&self) -> Result<JsValue, Failure> {
        let issues: Vec<Issue> = self
            .0
            .check()
            .into_iter()
            .map(|issue| Issue {
                severity: match issue.severity {
                    Severity::Warning => "warning",
                    Severity::Error => "error",
                },
                message: issue.message(language()),
            })
            .collect();
        to_js(&issues)
    }

    /// ワールド名
    #[wasm_bindgen(getter)]
    pub fn title(&self) -> String {
        self.0.strings().title().to_string_lossy()
    }

    #[wasm_bindgen(setter)]
    pub fn set_title(&mut self, s: &str) -> Result<(), Failure> {
        self.0.strings_mut().set_title(s).map_err(edit_err)
    }

    /// 暗証番号。設定されていない場合は`undefined`になる
    ///
    /// マップの読み書きに暗証番号は必須でない
    #[wasm_bindgen(getter)]
    pub fn password(&self) -> Option<u32> {
        self.0.strings().password()
    }

    /// 1〜999999のうち9999以外の値を指定する。`undefined`を指定すると削除する
    #[wasm_bindgen(setter)]
    pub fn set_password(&mut self, password: Option<u32>) -> Result<(), Failure> {
        self.0
            .strings_mut()
            .set_password(password)
            .map_err(edit_err)
    }

    /// パーツの画像ファイル名（例: `"caves01.gif"`）。フォルダーは含まない。画像はマップと
    /// 同じフォルダーに置く
    #[wasm_bindgen(getter, js_name = imageFile)]
    pub fn image_file(&self) -> String {
        self.0.strings().image_file().to_string_lossy()
    }

    #[wasm_bindgen(setter, js_name = imageFile)]
    pub fn set_image_file(&mut self, s: &str) -> Result<(), Failure> {
        self.0.strings_mut().set_image_file(s).map_err(edit_err)
    }

    /// メッセージテーブルの要素数。0〜9番は予約されている
    #[wasm_bindgen(getter, js_name = messageCount)]
    pub fn message_count(&self) -> u16 {
        self.0.strings().message_count()
    }

    /// `index`番のメッセージ。テーブルの末尾を超えている場合は`undefined`になる
    pub fn message(&self, index: u16) -> Option<String> {
        self.0.strings().message(index).map(|t| t.to_string_lossy())
    }

    /// `index`番のメッセージを置き換える。テーブルの末尾を超えている場合は例外を投げる。
    /// 追加には`addMessage`を使う
    #[wasm_bindgen(js_name = setMessage)]
    pub fn set_message(&mut self, index: u16, s: &str) -> Result<(), Failure> {
        self.0.strings_mut().set_message(index, s).map_err(edit_err)
    }

    /// メッセージを追加し、パーツの`messageIndex`に使う番号を返す
    #[wasm_bindgen(js_name = addMessage)]
    pub fn add_message(&mut self, s: &str) -> Result<u16, Failure> {
        self.0.strings_mut().add_message(s).map_err(edit_err)
    }

    /// `which`のシステムメッセージ。ファイルのメッセージテーブルが短く、その位置がない場合は
    /// `undefined`になる
    #[wasm_bindgen(js_name = systemMessage)]
    pub fn system_message(&self, which: WwaSystemMessage) -> Option<String> {
        self.0
            .strings()
            .system_message(which.into())
            .map(|t| t.to_string_lossy())
    }

    /// 特別な値（空文字列、`"BLANK"`、`"ON"`、`"OFF"`）の意味は、`WWASystemMessage`を
    /// 参照
    #[wasm_bindgen(js_name = setSystemMessage)]
    pub fn set_system_message(&mut self, which: WwaSystemMessage, s: &str) -> Result<(), Failure> {
        self.0
            .strings_mut()
            .set_system_message(which.into(), s)
            .map_err(edit_err)
    }

    /// 最初から持っているアイテムの物体番号12個。0は空の枠を表す
    #[wasm_bindgen(js_name = initialItems)]
    pub fn initial_items(&self) -> Vec<u8> {
        self.0.initial_items().to_vec()
    }

    /// プレーヤーの初期アイテムを設定する
    #[wasm_bindgen(js_name = setInitialItems)]
    pub fn set_initial_items(&mut self, items: Vec<u16>) -> Result<(), Failure> {
        let items: [u16; ITEM_SLOTS] = exact("items", items)?;
        let mut bytes = [0; ITEM_SLOTS];
        for (b, id) in bytes.iter_mut().zip(items) {
            *b = u8::try_from(id).map_err(|_| {
                edit_err(EditError::ValueOutOfRange {
                    value: i32::from(id),
                    min: 0,
                    max: i32::from(u8::MAX),
                })
            })?;
        }
        self.0.set_initial_items(bytes);
        Ok(())
    }

    /// `{ position: {x, y}, gameoverPosition: {x, y}, energy, strength, defence, gold, energyMax }`。
    /// 位置の単位はマスである
    #[wasm_bindgen(unchecked_return_type = "PlayerData")]
    pub fn player(&self) -> Result<JsValue, Failure> {
        to_js(&PlayerData::from(self.0.player()))
    }

    /// `player()`の戻り値と同じ形の値を渡す
    #[wasm_bindgen(js_name = setPlayer)]
    pub fn set_player(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "PlayerData")] value: JsValue,
    ) -> Result<(), Failure> {
        let player: PlayerData = from_js(value)?;
        self.0.set_player(&player.into()).map_err(edit_err)
    }

    /// 各マスの背景パーツの番号を、行ごとに並べた`Uint16Array`（要素数は`size * size`）
    #[wasm_bindgen(js_name = mapTiles)]
    pub fn map_tiles(&self) -> Vec<u16> {
        self.0.map_layer().as_slice().to_vec()
    }

    /// 各マスの物体パーツの番号を、行ごとに並べた`Uint16Array`
    #[wasm_bindgen(js_name = objectTiles)]
    pub fn object_tiles(&self) -> Vec<u16> {
        self.0.object_layer().as_slice().to_vec()
    }

    /// 背景パーツの番号。0は背景がないことを表し、そのマスには進入できない。マップの外の
    /// 場合は`undefined`になる
    #[wasm_bindgen(js_name = getMapTile)]
    pub fn get_map_tile(&self, x: u16, y: u16) -> Option<u16> {
        self.0.map_layer().get(x, y)
    }

    /// `id`番の背景パーツを配置する。0を指定するとマスが空になる。未定義の番号も
    /// 指定できる。マップの外の場合は例外を投げる
    #[wasm_bindgen(js_name = setMapTile)]
    pub fn set_map_tile(&mut self, x: u16, y: u16, id: u16) -> Result<(), Failure> {
        self.0.map_layer_mut().set(x, y, id).map_err(edit_err)
    }

    /// 物体パーツの番号。0は物体がないことを表す。マップの外の場合は`undefined`になる
    #[wasm_bindgen(js_name = getObjectTile)]
    pub fn get_object_tile(&self, x: u16, y: u16) -> Option<u16> {
        self.0.object_layer().get(x, y)
    }

    /// `id`番の物体パーツを配置する。0を指定するとマスが空になる。未定義の番号も
    /// 指定できる。マップの外の場合は例外を投げる
    #[wasm_bindgen(js_name = setObjectTile)]
    pub fn set_object_tile(&mut self, x: u16, y: u16, id: u16) -> Result<(), Failure> {
        self.0.object_layer_mut().set(x, y, id).map_err(edit_err)
    }

    /// 定義済みの物体パーツのすべての番号。番号はテーブルの中の位置なので、途中が
    /// 抜けていることもある
    #[wasm_bindgen(js_name = objectPartIds)]
    pub fn object_part_ids(&self) -> Vec<u16> {
        self.0.object_parts().defined_ids().collect()
    }

    /// `objectPartIds`を参照
    #[wasm_bindgen(js_name = mapPartIds)]
    pub fn map_part_ids(&self) -> Vec<u16> {
        self.0.map_parts().defined_ids().collect()
    }

    /// `{ id, kind, kindCode, messageIndex, image, imageAlt, words }`の形のパーツ。その
    /// 番号のパーツがない場合は`null`になる
    #[wasm_bindgen(js_name = objectPart, unchecked_return_type = "(PartInfo & { kind: ObjectPartKind }) | null")]
    pub fn object_part(&self, id: u16) -> Result<JsValue, Failure> {
        match self.defined_object(id) {
            None => Ok(JsValue::NULL),
            Some(p) => to_js(&PartInfo {
                id,
                kind: p.kind().name().to_string(),
                kind_code: p.kind().code(),
                message_index: p.message_index(),
                image: image_cell(p.image()),
                image_alt: image_cell(p.image_alt()),
                words: p.words().to_vec(),
            }),
        }
    }

    /// `objectPart`を参照
    #[wasm_bindgen(js_name = mapPart, unchecked_return_type = "(PartInfo & { kind: MapPartKind }) | null")]
    pub fn map_part(&self, id: u16) -> Result<JsValue, Failure> {
        match self.defined_map(id) {
            None => Ok(JsValue::NULL),
            Some(p) => to_js(&PartInfo {
                id,
                kind: p.kind().name().to_string(),
                kind_code: p.kind().code(),
                message_index: p.message_index(),
                image: image_cell(p.image()),
                image_alt: image_cell(p.image_alt()),
                words: p.words().to_vec(),
            }),
        }
    }

    /// 背景パーツと物体パーツに共通する属性`{ item, number, sound, jump, appearances }`。
    /// その番号のパーツがない場合は`null`になる。`jump`があるのは、`kind`が
    /// `"LocalGate"`のパーツだけである
    #[wasm_bindgen(js_name = objectPartCommonAttrs, unchecked_return_type = "CommonPartAttrs | null")]
    pub fn object_part_common_attrs(&self, id: u16) -> Result<JsValue, Failure> {
        match self.defined_object(id) {
            None => Ok(JsValue::NULL),
            Some(p) => to_js(&common_attrs(p)),
        }
    }

    /// `objectPartCommonAttrs`を参照
    #[wasm_bindgen(js_name = mapPartAttrs, unchecked_return_type = "CommonPartAttrs | null")]
    pub fn map_part_attrs(&self, id: u16) -> Result<JsValue, Failure> {
        match self.defined_map(id) {
            None => Ok(JsValue::NULL),
            Some(p) => to_js(&common_attrs(p)),
        }
    }

    /// 物体パーツだけの属性
    /// `{ mode, energy, strength, defence, gold, movement, randomParts }`。その番号の
    /// パーツがない場合は`null`になる。パーツの種類に該当しないフィールドは省略される
    #[wasm_bindgen(js_name = objectPartAttrs, unchecked_return_type = "ObjectPartAttrs | null")]
    pub fn object_part_attrs(&self, id: u16) -> Result<JsValue, Failure> {
        match self.defined_object(id) {
            None => Ok(JsValue::NULL),
            Some(p) => to_js(&object_attrs(p)),
        }
    }

    /// 物体パーツを作成または変更し、その番号を返す。指定できるのは、`id`と、
    /// `updateObjectPart`で指定できるフィールドである。`id`がない場合は、テーブルの
    /// 末尾の次の番号を使う。新しいパーツには、`kind`に加えて、`image`など、空の枠と
    /// 区別できる内容が必要である。不正な値がある場合は、何も変更せずに例外を投げる
    #[wasm_bindgen(js_name = defineObjectPart)]
    pub fn define_object_part(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "ObjectPartData")] attrs: JsValue,
    ) -> Result<u16, Failure> {
        self.define(PartLayer::Object, &from_js(attrs)?)
    }

    /// `defineObjectPart`を参照
    #[wasm_bindgen(js_name = defineMapPart)]
    pub fn define_map_part(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "MapPartData")] attrs: JsValue,
    ) -> Result<u16, Failure> {
        self.define(PartLayer::Map, &from_js(attrs)?)
    }

    /// 既存の物体パーツの、指定したフィールドだけを変更する。指定できるのは、
    /// `objectPartAttrs`と`objectPartCommonAttrs`のフィールドに加えて、`kind`、
    /// `image`、`imageAlt`、`messageIndex`か`message`である。不正な値がある
    /// 場合は、何も変更せずに例外を投げる
    #[wasm_bindgen(js_name = updateObjectPart)]
    pub fn update_object_part(
        &mut self,
        id: u16,
        #[wasm_bindgen(unchecked_param_type = "ObjectPartData")] attrs: JsValue,
    ) -> Result<(), Failure> {
        if self.defined_object(id).is_none() {
            return Err(Failure::new("no such object part"));
        }
        self.update(PartLayer::Object, id, attrs)
    }

    /// 既存の背景パーツの、指定したフィールドだけを変更する。指定できるのは、
    /// `mapPartAttrs`のフィールドに加えて、`updateObjectPart`の説明で挙げた
    /// フィールドである。不正な値がある場合は、何も変更せずに例外を投げる
    #[wasm_bindgen(js_name = updateMapPart)]
    pub fn update_map_part(
        &mut self,
        id: u16,
        #[wasm_bindgen(unchecked_param_type = "MapPartData")] attrs: JsValue,
    ) -> Result<(), Failure> {
        if self.defined_map(id).is_none() {
            return Err(Failure::new("no such map part"));
        }
        self.update(PartLayer::Map, id, attrs)
    }

    /// `words`と同じ60ワードの属性を、`id`番の物体パーツとして格納し、元の内容を
    /// 置き換える。`id`がテーブルの末尾を超えている場合は、間を空のパーツで補う
    #[wasm_bindgen(js_name = putObjectPart)]
    pub fn put_object_part(&mut self, id: u16, words: &[u16]) -> Result<(), Failure> {
        let chunk: [u16; wwamap::codec::CHUNK_WORDS] = words
            .try_into()
            .map_err(|_| Failure::new("part chunk must be exactly 60 words"))?;
        self.0
            .object_parts_mut()
            .put(id, ObjectPart::from_words(chunk))
            .map_err(edit_err)
    }

    /// `putObjectPart`を参照
    #[wasm_bindgen(js_name = putMapPart)]
    pub fn put_map_part(&mut self, id: u16, words: &[u16]) -> Result<(), Failure> {
        let chunk: [u16; wwamap::codec::CHUNK_WORDS] = words
            .try_into()
            .map_err(|_| Failure::new("part chunk must be exactly 60 words"))?;
        self.0
            .map_parts_mut()
            .put(id, MapPart::from_words(chunk))
            .map_err(edit_err)
    }

    /// 物体パーツの属性をすべて0にして、未定義に戻す。他のパーツの番号は変わらない。
    /// `id`がテーブルの末尾を超えている場合は`false`を返す
    #[wasm_bindgen(js_name = clearObjectPart)]
    pub fn clear_object_part(&mut self, id: u16) -> bool {
        self.0.object_parts_mut().clear(id)
    }

    /// `clearObjectPart`を参照
    #[wasm_bindgen(js_name = clearMapPart)]
    pub fn clear_map_part(&mut self, id: u16) -> bool {
        self.0.map_parts_mut().clear(id)
    }
}

impl WwaDocument {
    fn defined_object(&self, id: u16) -> Option<&ObjectPart> {
        let parts = self.0.object_parts();
        parts.get(id).filter(|_| parts.is_defined(id))
    }

    fn defined_map(&self, id: u16) -> Option<&MapPart> {
        let parts = self.0.map_parts();
        parts.get(id).filter(|_| parts.is_defined(id))
    }

    fn define(&mut self, layer: PartLayer, data: &PartData) -> Result<u16, Failure> {
        define_part(&mut self.0, layer, data)
            .map_err(|e| Failure::with_detail(&e.message(language()), &e.detail(language())))
    }

    fn update(&mut self, layer: PartLayer, id: u16, attrs: JsValue) -> Result<(), Failure> {
        let data = PartData {
            id: Some(id),
            ..from_js(attrs)?
        };
        self.define(layer, &data).map(|_| ())
    }
}
