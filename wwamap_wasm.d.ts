/* tslint:disable */
/* eslint-disable */
/**
 * エラーの説明や`check()`の結果に使える言語
 */

export type WWALanguage = "en" | "ja";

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


/**
 * LocalGateのジャンプ先。相対座標の基準はプレーヤーの位置である。`player`は指定できない
 */
export interface JumpData {
    x: CoordData;
    y: CoordData;
}

/**
 * `check()`で見つかった問題
 */
export interface Issue {
    severity: "error" | "warning";
    message: string;
}

/**
 * パーツの基本情報
 */
export interface PartInfo {
    id: number;
    /**
     * 種類の名前。例: `"Message"`、`"Door"`、`"Unknown"`。ライブラリの
     * バージョンが変わっても変わらない
     */
    kind: ObjectPartKind | MapPartKind;
    /**
     * ファイルに保存されている種類の番号。`kind`が`"Unknown"`のときに使う
     */
    kindCode: number;
    /**
     * メッセージテーブルの番号。0はメッセージがないことを表す
     */
    messageIndex: number;
    /**
     * 画像ファイル内での位置。0から数えた列（x）と行（y）で表す。元のファイルの値が40の
     * 倍数でない場合は、切り捨てる。正確なピクセル値は`words`にある
     */
    image: PointData;
    /**
     * 物体のアニメーションの2コマ目。形式は`image`と同じで、(0, 0)は2コマ目が
     * ないことを表す
     */
    imageAlt: PointData;
    /**
     * 種類、画像、生命力などの属性を、ファイルと同じ60ワード（1ワードは2バイト）で
     * 表した配列。編集して、`putObjectPart`か`putMapPart`に渡すこともできる
     */
    words: number[];
}

/**
 * パーツの属性。パーツの定義と変更に使う。省略したフィールドは変更しない
 */
export interface PartData {
    /**
     * パーツの番号。レイヤーにパーツを置くときに使う
     */
    id?: number;
    /**
     * 物体パーツ: Normal、Message、UrlGate、Status、Item、Door、Monster、Score、Sell、
     * Buy、Random、Select、LocalGate。背景パーツ: Street、Wall、LocalGate、WorldGate、
     * UrlGate。種類を変えた場合、種類によって意味が変わるフィールドは初期化される
     */
    kind?: ObjectPartKind | MapPartKind;
    /**
     * 種類を表す数値。`kind`が"Unknown"のときだけ必要である
     */
    kindCode?: number;
    /**
     * パーツのメッセージ。長さの上限は、全角だけの場合は754文字、半角だけの場合は1500文字で
     * ある。""を指定すると削除する。メッセージテーブルに保存され、`messageIndex`もそれに
     * 合わせて設定される
     */
    message?: string;
    /**
     * メッセージテーブルの番号。0はメッセージがないことを表す。通常は`message`を使う
     */
    messageIndex?: number;
    /**
     * 画像ファイル内での、パーツの画像の位置。ピクセルではなく、0から数えた列（x、
     * 0〜9）と行（y）で表す
     */
    image?: PointData;
    /**
     * 物体のアニメーションの2コマ目。形式は`image`と同じで、(0, 0)は2コマ目が
     * ないことを表す
     */
    imageAlt?: PointData;
    /**
     * アイテムの物体番号。意味は種類によって異なる。Door: 対応するアイテム（鍵）。
     * Monster: モンスターの所持アイテム。倒すと落とす。Sell: 売るアイテム。プレーヤーに
     * 渡す。Buy: 買うアイテム。プレーヤーから受け取る。Street: 反応するアイテム。
     * プレーヤーが持っているときだけ作動する
     */
    item?: number;
    /**
     * MessageとStreet: 待ち時間（0.1秒単位）。Item: アイテムボックスへの格納位置
     * （1〜12）。0は最初の空き枠を表す。Door: 通行区分。1の場合は鍵がなくても通り抜けられる
     */
    number?: number;
    /**
     * サウンド番号。`<number>.au`を再生する。0は効果音なし、99は背景音楽の停止を表す
     */
    sound?: number;
    /**
     * LocalGate専用
     */
    jump?: JumpData;
    /**
     * 出現パーツ。最大10個で、残りの枠は消去される。Selectでは、最初の5個を
     * 「はい」、最後の5個を「いいえ」のときに適用する
     */
    appearances?: AppearanceData[];
    /**
     * 物体専用。Normal: 通行区分。1の場合は通り抜けられる。Door: 扉の種類。1の場合は鍵が
     * なくならない。Item: 使用属性。0は使用できないアイテム、1はアイテムボックスでクリック
     * すると使ってなくなるもの、2はクリックして使ってもなくならないものを表す
     */
    mode?: number;
    /**
     * 物体専用（`strength`、`defence`、`gold`も同じ）。Monster: モンスターの生命力。
     * StatusとSell: プレーヤーの生命力に加える値（-30000までの負の値も指定できる）。
     * Score: プレーヤーの生命力に掛ける値。`strength`、`defence`、`gold`でも同じように
     * 掛け、その合計がスコアになる
     */
    energy?: number;
    /**
     * Monster: モンスターの攻撃力。Status: プレーヤーの攻撃力に加える値（負の値も
     * 指定できる）。Sell: 加える値。Item: 持っている間だけ加わる値。
     * Score: プレーヤーの攻撃力に掛ける値
     */
    strength?: number;
    /**
     * 意味は`strength`と同様で、防御力が対象になる
     */
    defence?: number;
    /**
     * Monster: 倒すと得られる金額。Status: プレーヤーの所持金に加える値（負の値も
     * 指定できる）。Sell: 販売金額。プレーヤーが支払う。Buy: 買い取り金額。プレーヤーが
     * 受け取る。Score: プレーヤーの所持金に掛ける値
     */
    gold?: number;
    /**
     * 物体専用の動作属性。0の場合は静止し、1の場合はプレーヤーを追尾する。2の場合は逃げ、
     * 3の場合はうろうろする
     */
    movement?: number;
    /**
     * Random専用。選択するパーツの物体番号を10個指定する。ゲームの開始時か、
     * 途中で出現したときに、このうち1つに置き換わる。0は何も置かないことを表す
     */
    randomParts?: number[];
    /**
     * 上のフィールドで表せないワードの値。通常は使わない
     */
    extraWords?: ExtraWord[];
}

/**
 * ファイル形式の16ビットのワードのうち、専用のフィールドがないものの値
 */
export interface ExtraWord {
    word: number;
    value: number;
}

/**
 * プレーヤーの初期状態。位置の単位はマスである
 */
export interface PlayerData {
    position: PointData;
    /**
     * ゲームオーバー位置。生命力が0になったプレーヤーの移動先である
     */
    gameoverPosition: PointData;
    energy: number;
    strength: number;
    defence: number;
    gold: number;
    /**
     * 生命力上限。0は上限がないことを表す
     */
    energyMax: number;
}

/**
 * マップ上の座標か、画像ファイル内でのパーツの画像の位置。`x`は列、`y`は行を表し、
 * どちらも0から数える。単位はピクセルではなくマス
 */
export interface PointData {
    x: number;
    y: number;
}

/**
 * 出現パーツ。相対座標の基準は、出現させる側のパーツがあるマスである
 */
export interface AppearanceData {
    /**
     * 出現させるパーツの番号。0を指定するとマスが空になる
     */
    part: number;
    x: CoordData;
    y: CoordData;
    /**
     * 0は物体レイヤー、1は背景レイヤーを表す
     */
    layer: number;
}

/**
 * 対象の位置の1軸分。`{"type": "absolute", "value": 12}`はマップ上の座標、
 * `{"type": "relative", "value": -1}`は相対座標（最大100マス）、`{"type": "player"}`は
 * プレーヤーの位置を表す
 */
export type CoordData = { type: "absolute"; value: number } | { type: "relative"; value: number } | { type: "player" };


/**
 * 編集できるWWAのマップ。`new WWADocument(bytes)`で読み込み、各メソッドで編集し、
 * `toBytes()`で保存用のバイト列に変換する
 */
export class WWADocument {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * メッセージを追加し、パーツの`messageIndex`に使う番号を返す
     */
    addMessage(s: string): number;
    /**
     * 誤りを検査し、深刻な順に並べた`{ severity: "error" | "warning", message }`の
     * リストを返す。見つからない場合は空のリストを返す
     */
    check(): Issue[];
    /**
     * `clearObjectPart`を参照
     */
    clearMapPart(id: number): boolean;
    /**
     * 物体パーツの属性をすべて0にして、未定義に戻す。他のパーツの番号は変わらない。
     * `id`がテーブルの末尾を超えている場合は`false`を返す
     */
    clearObjectPart(id: number): boolean;
    /**
     * 101×101マスの空のマップ
     */
    static createEmpty(): WWADocument;
    /**
     * `defineObjectPart`を参照
     */
    defineMapPart(attrs: MapPartData): number;
    /**
     * 物体パーツを作成または変更し、その番号を返す。指定できるのは、`id`と、
     * `updateObjectPart`で指定できるフィールドである。`id`がない場合は、テーブルの
     * 末尾の次の番号を使う。新しいパーツには、`kind`に加えて、`image`など、空の枠と
     * 区別できる内容が必要である。不正な値がある場合は、何も変更せずに例外を投げる
     */
    defineObjectPart(attrs: ObjectPartData): number;
    /**
     * 背景パーツの番号。0は背景がないことを表し、そのマスには進入できない。マップの外の
     * 場合は`undefined`になる
     */
    getMapTile(x: number, y: number): number | undefined;
    /**
     * 物体パーツの番号。0は物体がないことを表す。マップの外の場合は`undefined`になる
     */
    getObjectTile(x: number, y: number): number | undefined;
    /**
     * 最初から持っているアイテムの物体番号12個。0は空の枠を表す
     */
    initialItems(): Uint8Array;
    /**
     * `objectPartCommonAttrs`を参照
     */
    mapPartAttrs(id: number): CommonPartAttrs | null;
    /**
     * `objectPartIds`を参照
     */
    mapPartIds(): Uint16Array;
    /**
     * `objectPart`を参照
     */
    mapPart(id: number): (PartInfo & { kind: MapPartKind }) | null;
    /**
     * 各マスの背景パーツの番号を、行ごとに並べた`Uint16Array`（要素数は`size * size`）
     */
    mapTiles(): Uint16Array;
    /**
     * `index`番のメッセージ。テーブルの末尾を超えている場合は`undefined`になる
     */
    message(index: number): string | undefined;
    /**
     * `.dat`ファイルを読み込む。内容が壊れている場合、チェックサムが合わない場合、
     * 対応していないバージョンの場合は例外を投げる。問題が複数ある場合は、例外の
     * `message`にすべての問題を1行に1つずつ書く
     */
    constructor(bytes: Uint8Array | number[]);
    /**
     * 物体パーツだけの属性
     * `{ mode, energy, strength, defence, gold, movement, randomParts }`。その番号の
     * パーツがない場合は`null`になる。パーツの種類に該当しないフィールドは省略される
     */
    objectPartAttrs(id: number): ObjectPartAttrs | null;
    /**
     * 背景パーツと物体パーツに共通する属性`{ item, number, sound, jump, appearances }`。
     * その番号のパーツがない場合は`null`になる。`jump`があるのは、`kind`が
     * `"LocalGate"`のパーツだけである
     */
    objectPartCommonAttrs(id: number): CommonPartAttrs | null;
    /**
     * 定義済みの物体パーツのすべての番号。番号はテーブルの中の位置なので、途中が
     * 抜けていることもある
     */
    objectPartIds(): Uint16Array;
    /**
     * `{ id, kind, kindCode, messageIndex, image, imageAlt, words }`の形のパーツ。その
     * 番号のパーツがない場合は`null`になる
     */
    objectPart(id: number): (PartInfo & { kind: ObjectPartKind }) | null;
    /**
     * 各マスの物体パーツの番号を、行ごとに並べた`Uint16Array`
     */
    objectTiles(): Uint16Array;
    /**
     * コンストラクターでは例外になる、チェックサムが合わないマップと、対応していない
     * バージョンのマップも読み込む。結果が正しいとは限らないため、先に利用者に警告する必要が
     * ある。途中で切れているなど、読み取れないマップの場合は例外を投げる
     */
    static parseUnsupported(bytes: Uint8Array | number[]): WWADocument;
    /**
     * `{ position: {x, y}, gameoverPosition: {x, y}, energy, strength, defence, gold, energyMax }`。
     * 位置の単位はマスである
     */
    player(): PlayerData;
    /**
     * `putObjectPart`を参照
     */
    putMapPart(id: number, words: Uint16Array | number[]): void;
    /**
     * `words`と同じ60ワードの属性を、`id`番の物体パーツとして格納し、元の内容を
     * 置き換える。`id`がテーブルの末尾を超えている場合は、間を空のパーツで補う
     */
    putObjectPart(id: number, words: Uint16Array | number[]): void;
    /**
     * マップサイズ（1辺のマス数。101, 151, ..., 1001）を変更する。マップの外に出る内容が
     * ある場合は、何も変更せずに例外を投げる
     */
    resize(size: number): void;
    /**
     * プレーヤーの初期アイテムを設定する
     */
    setInitialItems(items: Uint16Array | number[]): void;
    /**
     * `id`番の背景パーツを配置する。0を指定するとマスが空になる。未定義の番号も
     * 指定できる。マップの外の場合は例外を投げる
     */
    setMapTile(x: number, y: number, id: number): void;
    /**
     * `index`番のメッセージを置き換える。テーブルの末尾を超えている場合は例外を投げる。
     * 追加には`addMessage`を使う
     */
    setMessage(index: number, s: string): void;
    /**
     * `id`番の物体パーツを配置する。0を指定するとマスが空になる。未定義の番号も
     * 指定できる。マップの外の場合は例外を投げる
     */
    setObjectTile(x: number, y: number, id: number): void;
    /**
     * `player()`の戻り値と同じ形の値を渡す
     */
    setPlayer(value: PlayerData): void;
    /**
     * 特別な値（空文字列、`"BLANK"`、`"ON"`、`"OFF"`）の意味は、`WWASystemMessage`を
     * 参照
     */
    setSystemMessage(which: WWASystemMessage, s: string): void;
    /**
     * `which`のシステムメッセージ。ファイルのメッセージテーブルが短く、その位置がない場合は
     * `undefined`になる
     */
    systemMessage(which: WWASystemMessage): string | undefined;
    /**
     * マップをファイルに保存するバイト列（`Uint8Array`）に変換する。圧縮とチェックサムの
     * 計算も行う
     */
    toBytes(): Uint8Array;
    /**
     * 既存の背景パーツの、指定したフィールドだけを変更する。指定できるのは、
     * `mapPartAttrs`のフィールドに加えて、`updateObjectPart`の説明で挙げた
     * フィールドである。不正な値がある場合は、何も変更せずに例外を投げる
     */
    updateMapPart(id: number, attrs: MapPartData): void;
    /**
     * 既存の物体パーツの、指定したフィールドだけを変更する。指定できるのは、
     * `objectPartAttrs`と`objectPartCommonAttrs`のフィールドに加えて、`kind`、
     * `image`、`imageAlt`、`messageIndex`か`message`である。不正な値がある
     * 場合は、何も変更せずに例外を投げる
     */
    updateObjectPart(id: number, attrs: ObjectPartData): void;
    /**
     * パーツの画像ファイル名（例: `"caves01.gif"`）。フォルダーは含まない。画像はマップと
     * 同じフォルダーに置く
     */
    imageFile: string;
    /**
     * メッセージテーブルの要素数。0〜9番は予約されている
     */
    readonly messageCount: number;
    /**
     * 暗証番号。設定されていない場合は`undefined`になる
     *
     * マップの読み書きに暗証番号は必須でない
     */
    get password(): number | undefined;
    /**
     * 1〜999999のうち9999以外の値を指定する。`undefined`を指定すると削除する
     */
    set password(value: number | null | undefined);
    /**
     * ワールド名
     */
    title: string;
    /**
     * マップサイズ。マップは正方形で、1辺のマス数で表す
     */
    readonly size: number;
    /**
     * ファイル形式のバージョン。例: 31は3.1を表す
     */
    readonly version: number;
}

/**
 * システムメッセージ。空文字列を指定すると既定の文になり、`"BLANK"`を指定すると表示
 * されない。確認のメッセージに`"BLANK"`を指定すると、「はい」と同じ扱いになる。ただし、
 * `SoundConfirm`では`"BLANK"`は無効である
 */
export enum WWASystemMessage {
    /**
     * リンクするときに表示する確認メッセージ
     */
    ConfirmLink = 0,
    /**
     * 物を買うときに所持金が足りない場合のメッセージ
     */
    InsufficientFunds = 1,
    /**
     * 物を売るときにアイテムを持っていない場合のメッセージ
     */
    NoItem = 2,
    /**
     * アイテムを使用するときの確認メッセージ
     */
    UseItem = 3,
    /**
     * クリック型アイテムを取ったときのメッセージ。最初の一度だけ表示される
     */
    GetItem = 4,
    /**
     * アイテムがこれ以上持てないときのメッセージ
     */
    FullItem = 5,
    /**
     * ゲームスタート時の、効果音を読み込むかどうかの確認メッセージ。`"ON"`か`"OFF"`の
     * 場合は、確認せずにその設定を適用する
     */
    SoundConfirm = 6,
}

/**
 * エラーの説明や`check()`の結果に使う言語を設定する。既定は英語である
 */
export function setLanguage(language: WWALanguage): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_wwadocument_free: (a: number, b: number) => void;
    readonly setLanguage: (a: number) => [number, number];
    readonly wwadocument_addMessage: (a: number, b: number, c: number) => [number, number, number];
    readonly wwadocument_check: (a: number) => [number, number, number];
    readonly wwadocument_clearMapPart: (a: number, b: number) => number;
    readonly wwadocument_clearObjectPart: (a: number, b: number) => number;
    readonly wwadocument_createEmpty: () => number;
    readonly wwadocument_defineMapPart: (a: number, b: any) => [number, number, number];
    readonly wwadocument_defineObjectPart: (a: number, b: any) => [number, number, number];
    readonly wwadocument_getMapTile: (a: number, b: number, c: number) => number;
    readonly wwadocument_getObjectTile: (a: number, b: number, c: number) => number;
    readonly wwadocument_imageFile: (a: number) => [number, number];
    readonly wwadocument_initialItems: (a: number) => [number, number];
    readonly wwadocument_mapPart: (a: number, b: number) => [number, number, number];
    readonly wwadocument_mapPartAttrs: (a: number, b: number) => [number, number, number];
    readonly wwadocument_mapPartIds: (a: number) => [number, number];
    readonly wwadocument_mapTiles: (a: number) => [number, number];
    readonly wwadocument_message: (a: number, b: number) => [number, number];
    readonly wwadocument_messageCount: (a: number) => number;
    readonly wwadocument_new: (a: number, b: number) => [number, number, number];
    readonly wwadocument_objectPart: (a: number, b: number) => [number, number, number];
    readonly wwadocument_objectPartAttrs: (a: number, b: number) => [number, number, number];
    readonly wwadocument_objectPartCommonAttrs: (a: number, b: number) => [number, number, number];
    readonly wwadocument_objectPartIds: (a: number) => [number, number];
    readonly wwadocument_objectTiles: (a: number) => [number, number];
    readonly wwadocument_parseUnsupported: (a: number, b: number) => [number, number, number];
    readonly wwadocument_password: (a: number) => number;
    readonly wwadocument_player: (a: number) => [number, number, number];
    readonly wwadocument_putMapPart: (a: number, b: number, c: number, d: number) => [number, number];
    readonly wwadocument_putObjectPart: (a: number, b: number, c: number, d: number) => [number, number];
    readonly wwadocument_resize: (a: number, b: number) => [number, number];
    readonly wwadocument_setInitialItems: (a: number, b: number, c: number) => [number, number];
    readonly wwadocument_setMapTile: (a: number, b: number, c: number, d: number) => [number, number];
    readonly wwadocument_setMessage: (a: number, b: number, c: number, d: number) => [number, number];
    readonly wwadocument_setObjectTile: (a: number, b: number, c: number, d: number) => [number, number];
    readonly wwadocument_setPlayer: (a: number, b: any) => [number, number];
    readonly wwadocument_setSystemMessage: (a: number, b: number, c: number, d: number) => [number, number];
    readonly wwadocument_set_imageFile: (a: number, b: number, c: number) => [number, number];
    readonly wwadocument_set_password: (a: number, b: number) => [number, number];
    readonly wwadocument_set_title: (a: number, b: number, c: number) => [number, number];
    readonly wwadocument_size: (a: number) => number;
    readonly wwadocument_systemMessage: (a: number, b: number) => [number, number];
    readonly wwadocument_title: (a: number) => [number, number];
    readonly wwadocument_toBytes: (a: number) => [number, number];
    readonly wwadocument_updateMapPart: (a: number, b: number, c: any) => [number, number];
    readonly wwadocument_updateObjectPart: (a: number, b: number, c: any) => [number, number];
    readonly wwadocument_version: (a: number) => number;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
