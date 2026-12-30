/* @ts-self-types="./wwamap_wasm.d.ts" */

/**
 * 編集できるWWAのマップ。`new WWADocument(bytes)`で読み込み、各メソッドで編集し、
 * `toBytes()`で保存用のバイト列に変換する
 */
export class WWADocument {
    static __wrap(ptr) {
        const obj = Object.create(WWADocument.prototype);
        obj.__wbg_ptr = ptr;
        WWADocumentFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        WWADocumentFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_wwadocument_free(ptr, 0);
    }
    /**
     * メッセージを追加し、パーツの`messageIndex`に使う番号を返す
     * @param {string} s
     * @returns {number}
     */
    addMessage(s) {
        const ptr0 = passStringToWasm0(s, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.wwadocument_addMessage(this.__wbg_ptr, ptr0, len0);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return ret[0];
    }
    /**
     * 誤りを検査し、深刻な順に並べた`{ severity: "error" | "warning", message }`の
     * リストを返す。見つからない場合は空のリストを返す
     * @returns {Issue[]}
     */
    check() {
        const ret = wasm.wwadocument_check(this.__wbg_ptr);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return takeFromExternrefTable0(ret[0]);
    }
    /**
     * `clearObjectPart`を参照
     * @param {number} id
     * @returns {boolean}
     */
    clearMapPart(id) {
        const ret = wasm.wwadocument_clearMapPart(this.__wbg_ptr, id);
        return ret !== 0;
    }
    /**
     * 物体パーツの属性をすべて0にして、未定義に戻す。他のパーツの番号は変わらない。
     * `id`がテーブルの末尾を超えている場合は`false`を返す
     * @param {number} id
     * @returns {boolean}
     */
    clearObjectPart(id) {
        const ret = wasm.wwadocument_clearObjectPart(this.__wbg_ptr, id);
        return ret !== 0;
    }
    /**
     * 101×101マスの空のマップ
     * @returns {WWADocument}
     */
    static createEmpty() {
        const ret = wasm.wwadocument_createEmpty();
        return WWADocument.__wrap(ret);
    }
    /**
     * `defineObjectPart`を参照
     * @param {MapPartData} attrs
     * @returns {number}
     */
    defineMapPart(attrs) {
        const ret = wasm.wwadocument_defineMapPart(this.__wbg_ptr, attrs);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return ret[0];
    }
    /**
     * 物体パーツを作成または変更し、その番号を返す。指定できるのは、`id`と、
     * `updateObjectPart`で指定できるフィールドである。`id`がない場合は、テーブルの
     * 末尾の次の番号を使う。新しいパーツには、`kind`に加えて、`image`など、空の枠と
     * 区別できる内容が必要である。不正な値がある場合は、何も変更せずに例外を投げる
     * @param {ObjectPartData} attrs
     * @returns {number}
     */
    defineObjectPart(attrs) {
        const ret = wasm.wwadocument_defineObjectPart(this.__wbg_ptr, attrs);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return ret[0];
    }
    /**
     * 背景パーツの番号。0は背景がないことを表し、そのマスには進入できない。マップの外の
     * 場合は`undefined`になる
     * @param {number} x
     * @param {number} y
     * @returns {number | undefined}
     */
    getMapTile(x, y) {
        const ret = wasm.wwadocument_getMapTile(this.__wbg_ptr, x, y);
        return ret === 0xFFFFFF ? undefined : ret;
    }
    /**
     * 物体パーツの番号。0は物体がないことを表す。マップの外の場合は`undefined`になる
     * @param {number} x
     * @param {number} y
     * @returns {number | undefined}
     */
    getObjectTile(x, y) {
        const ret = wasm.wwadocument_getObjectTile(this.__wbg_ptr, x, y);
        return ret === 0xFFFFFF ? undefined : ret;
    }
    /**
     * パーツの画像ファイル名（例: `"caves01.gif"`）。フォルダーは含まない。画像はマップと
     * 同じフォルダーに置く
     * @returns {string}
     */
    get imageFile() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.wwadocument_imageFile(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * 最初から持っているアイテムの物体番号12個。0は空の枠を表す
     * @returns {Uint8Array}
     */
    initialItems() {
        const ret = wasm.wwadocument_initialItems(this.__wbg_ptr);
        var v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        return v1;
    }
    /**
     * `objectPartCommonAttrs`を参照
     * @param {number} id
     * @returns {CommonPartAttrs | null}
     */
    mapPartAttrs(id) {
        const ret = wasm.wwadocument_mapPartAttrs(this.__wbg_ptr, id);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return takeFromExternrefTable0(ret[0]);
    }
    /**
     * `objectPartIds`を参照
     * @returns {Uint16Array}
     */
    mapPartIds() {
        const ret = wasm.wwadocument_mapPartIds(this.__wbg_ptr);
        var v1 = getArrayU16FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 2, 2);
        return v1;
    }
    /**
     * `objectPart`を参照
     * @param {number} id
     * @returns {(PartInfo & { kind: MapPartKind }) | null}
     */
    mapPart(id) {
        const ret = wasm.wwadocument_mapPart(this.__wbg_ptr, id);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return takeFromExternrefTable0(ret[0]);
    }
    /**
     * 各マスの背景パーツの番号を、行ごとに並べた`Uint16Array`（要素数は`size * size`）
     * @returns {Uint16Array}
     */
    mapTiles() {
        const ret = wasm.wwadocument_mapTiles(this.__wbg_ptr);
        var v1 = getArrayU16FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 2, 2);
        return v1;
    }
    /**
     * メッセージテーブルの要素数。0〜9番は予約されている
     * @returns {number}
     */
    get messageCount() {
        const ret = wasm.wwadocument_messageCount(this.__wbg_ptr);
        return ret;
    }
    /**
     * `index`番のメッセージ。テーブルの末尾を超えている場合は`undefined`になる
     * @param {number} index
     * @returns {string | undefined}
     */
    message(index) {
        const ret = wasm.wwadocument_message(this.__wbg_ptr, index);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * `.dat`ファイルを読み込む。内容が壊れている場合、チェックサムが合わない場合、
     * 対応していないバージョンの場合は例外を投げる。問題が複数ある場合は、例外の
     * `message`にすべての問題を1行に1つずつ書く
     * @param {Uint8Array | number[]} bytes
     */
    constructor(bytes) {
        const ptr0 = passArray8ToWasm0(bytes, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.wwadocument_new(ptr0, len0);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        WWADocumentFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * 物体パーツだけの属性
     * `{ mode, energy, strength, defence, gold, movement, randomParts }`。その番号の
     * パーツがない場合は`null`になる。パーツの種類に該当しないフィールドは省略される
     * @param {number} id
     * @returns {ObjectPartAttrs | null}
     */
    objectPartAttrs(id) {
        const ret = wasm.wwadocument_objectPartAttrs(this.__wbg_ptr, id);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return takeFromExternrefTable0(ret[0]);
    }
    /**
     * 背景パーツと物体パーツに共通する属性`{ item, number, sound, jump, appearances }`。
     * その番号のパーツがない場合は`null`になる。`jump`があるのは、`kind`が
     * `"LocalGate"`のパーツだけである
     * @param {number} id
     * @returns {CommonPartAttrs | null}
     */
    objectPartCommonAttrs(id) {
        const ret = wasm.wwadocument_objectPartCommonAttrs(this.__wbg_ptr, id);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return takeFromExternrefTable0(ret[0]);
    }
    /**
     * 定義済みの物体パーツのすべての番号。番号はテーブルの中の位置なので、途中が
     * 抜けていることもある
     * @returns {Uint16Array}
     */
    objectPartIds() {
        const ret = wasm.wwadocument_objectPartIds(this.__wbg_ptr);
        var v1 = getArrayU16FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 2, 2);
        return v1;
    }
    /**
     * `{ id, kind, kindCode, messageIndex, image, imageAlt, words }`の形のパーツ。その
     * 番号のパーツがない場合は`null`になる
     * @param {number} id
     * @returns {(PartInfo & { kind: ObjectPartKind }) | null}
     */
    objectPart(id) {
        const ret = wasm.wwadocument_objectPart(this.__wbg_ptr, id);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return takeFromExternrefTable0(ret[0]);
    }
    /**
     * 各マスの物体パーツの番号を、行ごとに並べた`Uint16Array`
     * @returns {Uint16Array}
     */
    objectTiles() {
        const ret = wasm.wwadocument_objectTiles(this.__wbg_ptr);
        var v1 = getArrayU16FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 2, 2);
        return v1;
    }
    /**
     * コンストラクターでは例外になる、チェックサムが合わないマップと、対応していない
     * バージョンのマップも読み込む。結果が正しいとは限らないため、先に利用者に警告する必要が
     * ある。途中で切れているなど、読み取れないマップの場合は例外を投げる
     * @param {Uint8Array | number[]} bytes
     * @returns {WWADocument}
     */
    static parseUnsupported(bytes) {
        const ptr0 = passArray8ToWasm0(bytes, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.wwadocument_parseUnsupported(ptr0, len0);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return WWADocument.__wrap(ret[0]);
    }
    /**
     * 暗証番号。設定されていない場合は`undefined`になる
     *
     * マップの読み書きに暗証番号は必須でない
     * @returns {number | undefined}
     */
    get password() {
        const ret = wasm.wwadocument_password(this.__wbg_ptr);
        return ret === Number.MAX_SAFE_INTEGER ? undefined : ret;
    }
    /**
     * `{ position: {x, y}, gameoverPosition: {x, y}, energy, strength, defence, gold, energyMax }`。
     * 位置の単位はマスである
     * @returns {PlayerData}
     */
    player() {
        const ret = wasm.wwadocument_player(this.__wbg_ptr);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return takeFromExternrefTable0(ret[0]);
    }
    /**
     * `putObjectPart`を参照
     * @param {number} id
     * @param {Uint16Array | number[]} words
     */
    putMapPart(id, words) {
        const val2 = +id;
        const ptr0 = passArray16ToWasm0(words, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.wwadocument_putMapPart(this.__wbg_ptr, val2, ptr0, len0);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * `words`と同じ60ワードの属性を、`id`番の物体パーツとして格納し、元の内容を
     * 置き換える。`id`がテーブルの末尾を超えている場合は、間を空のパーツで補う
     * @param {number} id
     * @param {Uint16Array | number[]} words
     */
    putObjectPart(id, words) {
        const val2 = +id;
        const ptr0 = passArray16ToWasm0(words, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.wwadocument_putObjectPart(this.__wbg_ptr, val2, ptr0, len0);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * マップサイズ（1辺のマス数。101, 151, ..., 1001）を変更する。マップの外に出る内容が
     * ある場合は、何も変更せずに例外を投げる
     * @param {number} size
     */
    resize(size) {
        const ret = wasm.wwadocument_resize(this.__wbg_ptr, size);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * プレーヤーの初期アイテムを設定する
     * @param {Uint16Array | number[]} items
     */
    setInitialItems(items) {
        const ptr0 = passArray16ToWasm0(items, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.wwadocument_setInitialItems(this.__wbg_ptr, ptr0, len0);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * `id`番の背景パーツを配置する。0を指定するとマスが空になる。未定義の番号も
     * 指定できる。マップの外の場合は例外を投げる
     * @param {number} x
     * @param {number} y
     * @param {number} id
     */
    setMapTile(x, y, id) {
        const ret = wasm.wwadocument_setMapTile(this.__wbg_ptr, x, y, id);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * `index`番のメッセージを置き換える。テーブルの末尾を超えている場合は例外を投げる。
     * 追加には`addMessage`を使う
     * @param {number} index
     * @param {string} s
     */
    setMessage(index, s) {
        const val2 = +index;
        const ptr0 = passStringToWasm0(s, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.wwadocument_setMessage(this.__wbg_ptr, val2, ptr0, len0);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * `id`番の物体パーツを配置する。0を指定するとマスが空になる。未定義の番号も
     * 指定できる。マップの外の場合は例外を投げる
     * @param {number} x
     * @param {number} y
     * @param {number} id
     */
    setObjectTile(x, y, id) {
        const ret = wasm.wwadocument_setObjectTile(this.__wbg_ptr, x, y, id);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * `player()`の戻り値と同じ形の値を渡す
     * @param {PlayerData} value
     */
    setPlayer(value) {
        const ret = wasm.wwadocument_setPlayer(this.__wbg_ptr, value);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * 特別な値（空文字列、`"BLANK"`、`"ON"`、`"OFF"`）の意味は、`WWASystemMessage`を
     * 参照
     * @param {WWASystemMessage} which
     * @param {string} s
     */
    setSystemMessage(which, s) {
        const val2 = +which;
        const ptr0 = passStringToWasm0(s, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.wwadocument_setSystemMessage(this.__wbg_ptr, val2, ptr0, len0);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * @param {string} s
     */
    set imageFile(s) {
        const ptr0 = passStringToWasm0(s, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.wwadocument_set_imageFile(this.__wbg_ptr, ptr0, len0);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * 1〜999999のうち9999以外の値を指定する。`undefined`を指定すると削除する
     * @param {number | null} [password]
     */
    set password(password) {
        const ret = wasm.wwadocument_set_password(this.__wbg_ptr, isLikeNone(password) ? Number.MAX_SAFE_INTEGER : (password) >>> 0);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * @param {string} s
     */
    set title(s) {
        const ptr0 = passStringToWasm0(s, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.wwadocument_set_title(this.__wbg_ptr, ptr0, len0);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * マップサイズ。マップは正方形で、1辺のマス数で表す
     * @returns {number}
     */
    get size() {
        const ret = wasm.wwadocument_size(this.__wbg_ptr);
        return ret;
    }
    /**
     * `which`のシステムメッセージ。ファイルのメッセージテーブルが短く、その位置がない場合は
     * `undefined`になる
     * @param {WWASystemMessage} which
     * @returns {string | undefined}
     */
    systemMessage(which) {
        const ret = wasm.wwadocument_systemMessage(this.__wbg_ptr, which);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * ワールド名
     * @returns {string}
     */
    get title() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.wwadocument_title(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * マップをファイルに保存するバイト列（`Uint8Array`）に変換する。圧縮とチェックサムの
     * 計算も行う
     * @returns {Uint8Array}
     */
    toBytes() {
        const ret = wasm.wwadocument_toBytes(this.__wbg_ptr);
        var v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        return v1;
    }
    /**
     * 既存の背景パーツの、指定したフィールドだけを変更する。指定できるのは、
     * `mapPartAttrs`のフィールドに加えて、`updateObjectPart`の説明で挙げた
     * フィールドである。不正な値がある場合は、何も変更せずに例外を投げる
     * @param {number} id
     * @param {MapPartData} attrs
     */
    updateMapPart(id, attrs) {
        const ret = wasm.wwadocument_updateMapPart(this.__wbg_ptr, id, attrs);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * 既存の物体パーツの、指定したフィールドだけを変更する。指定できるのは、
     * `objectPartAttrs`と`objectPartCommonAttrs`のフィールドに加えて、`kind`、
     * `image`、`imageAlt`、`messageIndex`か`message`である。不正な値がある
     * 場合は、何も変更せずに例外を投げる
     * @param {number} id
     * @param {ObjectPartData} attrs
     */
    updateObjectPart(id, attrs) {
        const ret = wasm.wwadocument_updateObjectPart(this.__wbg_ptr, id, attrs);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * ファイル形式のバージョン。例: 31は3.1を表す
     * @returns {number}
     */
    get version() {
        const ret = wasm.wwadocument_version(this.__wbg_ptr);
        return ret;
    }
}
if (Symbol.dispose) WWADocument.prototype[Symbol.dispose] = WWADocument.prototype.free;

/**
 * システムメッセージ。空文字列を指定すると既定の文になり、`"BLANK"`を指定すると表示
 * されない。確認のメッセージに`"BLANK"`を指定すると、「はい」と同じ扱いになる。ただし、
 * `SoundConfirm`では`"BLANK"`は無効である
 * @enum {0 | 1 | 2 | 3 | 4 | 5 | 6}
 */
export const WWASystemMessage = Object.freeze({
    /**
     * リンクするときに表示する確認メッセージ
     */
    ConfirmLink: 0, "0": "ConfirmLink",
    /**
     * 物を買うときに所持金が足りない場合のメッセージ
     */
    InsufficientFunds: 1, "1": "InsufficientFunds",
    /**
     * 物を売るときにアイテムを持っていない場合のメッセージ
     */
    NoItem: 2, "2": "NoItem",
    /**
     * アイテムを使用するときの確認メッセージ
     */
    UseItem: 3, "3": "UseItem",
    /**
     * クリック型アイテムを取ったときのメッセージ。最初の一度だけ表示される
     */
    GetItem: 4, "4": "GetItem",
    /**
     * アイテムがこれ以上持てないときのメッセージ
     */
    FullItem: 5, "5": "FullItem",
    /**
     * ゲームスタート時の、効果音を読み込むかどうかの確認メッセージ。`"ON"`か`"OFF"`の
     * 場合は、確認せずにその設定を適用する
     */
    SoundConfirm: 6, "6": "SoundConfirm",
});

/**
 * エラーの説明や`check()`の結果に使う言語を設定する。既定は英語である
 * @param {WWALanguage} language
 */
export function setLanguage(language) {
    const ret = wasm.setLanguage((__wbindgen_enum_WWALanguage.indexOf(language) + 1 || 3) - 1);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbg_Error_562e9416b3d784fb: function(arg0, arg1) {
            const ret = Error(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_Number_de2ab425d9b8b3e8: function(arg0) {
            const ret = Number(arg0);
            return ret;
        },
        __wbg_String_8564e559799eccda: function(arg0, arg1) {
            const ret = String(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_bigint_get_as_i64_72b11ef758a09f43: function(arg0, arg1) {
            const v = arg1;
            const ret = typeof(v) === 'bigint' ? v : undefined;
            getDataViewMemory0().setBigInt64((arg0 >>> 0) + 8 * 1, isLikeNone(ret) ? BigInt(0) : ret, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, !isLikeNone(ret), true);
        },
        __wbg___wbindgen_boolean_get_7ad5fa40acd34b97: function(arg0) {
            const v = arg0;
            const ret = typeof(v) === 'boolean' ? v : undefined;
            return isLikeNone(ret) ? 0xFFFFFF : ret ? 1 : 0;
        },
        __wbg___wbindgen_debug_string_dc1dadd35b3e7e2d: function(arg0, arg1) {
            const ret = debugString(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_in_7762ce0ce674c936: function(arg0, arg1) {
            const ret = arg0 in arg1;
            return ret;
        },
        __wbg___wbindgen_is_bigint_aa73974e4ecf1816: function(arg0) {
            const ret = typeof(arg0) === 'bigint';
            return ret;
        },
        __wbg___wbindgen_is_function_4c000aa02c8b9599: function(arg0) {
            const ret = typeof(arg0) === 'function';
            return ret;
        },
        __wbg___wbindgen_is_object_4d0b3e7add4a4675: function(arg0) {
            const val = arg0;
            const ret = typeof(val) === 'object' && val !== null;
            return ret;
        },
        __wbg___wbindgen_is_string_025f5a7e962c86ed: function(arg0) {
            const ret = typeof(arg0) === 'string';
            return ret;
        },
        __wbg___wbindgen_is_undefined_d7900680c4b516fa: function(arg0) {
            const ret = arg0 === undefined;
            return ret;
        },
        __wbg___wbindgen_jsval_eq_a6eb8430514a3851: function(arg0, arg1) {
            const ret = arg0 === arg1;
            return ret;
        },
        __wbg___wbindgen_jsval_loose_eq_922a1281bffd8150: function(arg0, arg1) {
            const ret = arg0 == arg1;
            return ret;
        },
        __wbg___wbindgen_number_get_b43464d9a51bf96f: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'number' ? obj : undefined;
            getDataViewMemory0().setFloat64((arg0 >>> 0) + 8 * 1, isLikeNone(ret) ? 0 : ret, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, !isLikeNone(ret), true);
        },
        __wbg___wbindgen_string_get_79aced79d7fa0b56: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'string' ? obj : undefined;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_throw_a69a1cfc42edeaa0: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbg_call_b2e2ed489b729391: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.call(arg1);
            return ret;
        }, arguments); },
        __wbg_done_41e55af55bb94b06: function(arg0) {
            const ret = arg0.done;
            return ret;
        },
        __wbg_entries_a31dffc9f67b64e3: function(arg0) {
            const ret = Object.entries(arg0);
            return ret;
        },
        __wbg_error_757e9472f8410341: function(arg0, arg1) {
            let deferred0_0;
            let deferred0_1;
            try {
                deferred0_0 = arg0;
                deferred0_1 = arg1;
                console.error(getStringFromWasm0(arg0, arg1));
            } finally {
                wasm.__wbindgen_free(deferred0_0, deferred0_1, 1);
            }
        },
        __wbg_get_36ef201c5738bd16: function() { return handleError(function (arg0, arg1) {
            const ret = Reflect.get(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_get_7fc740d84c515190: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return ret;
        },
        __wbg_get_unchecked_d336d9096ad9175f: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return ret;
        },
        __wbg_get_with_ref_key_fc601247060b7204: function(arg0, arg1) {
            const ret = arg0[arg1];
            return ret;
        },
        __wbg_instanceof_ArrayBuffer_b34c238bb3272da7: function(arg0) {
            let result;
            try {
                result = arg0 instanceof ArrayBuffer;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Map_20b28558888621cc: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Map;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Uint8Array_0ac50cdf1cf32205: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Uint8Array;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_isArray_8492a18557f65e14: function(arg0) {
            const ret = Array.isArray(arg0);
            return ret;
        },
        __wbg_isSafeInteger_0c415db762494101: function(arg0) {
            const ret = Number.isSafeInteger(arg0);
            return ret;
        },
        __wbg_iterator_6affe24e895f4d1e: function() {
            const ret = Symbol.iterator;
            return ret;
        },
        __wbg_length_b759258cbcb7eee4: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_length_f910e4387e9c59ad: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_new_12418175a4e88b0d: function(arg0, arg1) {
            const ret = new Error(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_new_47440762304a86e7: function(arg0) {
            const ret = new Uint8Array(arg0);
            return ret;
        },
        __wbg_new_6c8302ee24a11b7b: function() {
            const ret = new Object();
            return ret;
        },
        __wbg_new_bb74001155cb8ca8: function() {
            const ret = new Error();
            return ret;
        },
        __wbg_new_faf1c9a2329cf89c: function() {
            const ret = new Array();
            return ret;
        },
        __wbg_next_1cc2e4027cf9472d: function() { return handleError(function (arg0) {
            const ret = arg0.next();
            return ret;
        }, arguments); },
        __wbg_next_a8b66715790d7b74: function(arg0) {
            const ret = arg0.next;
            return ret;
        },
        __wbg_prototypesetcall_bbd428f999d16198: function(arg0, arg1, arg2) {
            Uint8Array.prototype.set.call(getArrayU8FromWasm0(arg0, arg1), arg2);
        },
        __wbg_set_3912bdb7f7ef34c4: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = Reflect.set(arg0, arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_set_7bc5962bc5c5e39a: function(arg0, arg1, arg2) {
            arg0[arg1 >>> 0] = arg2;
        },
        __wbg_set_e4b9a833d288759a: function(arg0, arg1, arg2) {
            arg0[arg1] = arg2;
        },
        __wbg_stack_575c4e0918581b9c: function(arg0, arg1) {
            const ret = arg1.stack;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_value_0cfd08ada53ba480: function(arg0) {
            const ret = arg0.value;
            return ret;
        },
        __wbindgen_generic_0000000000000001: function(arg0) {
            // Cast intrinsic for `F64 -> Externref`.
            const ret = arg0;
            return ret;
        },
        __wbindgen_generic_0000000000000002: function(arg0) {
            // Cast intrinsic for `I64 -> Externref`.
            const ret = arg0;
            return ret;
        },
        __wbindgen_generic_0000000000000003: function(arg0, arg1) {
            // Cast intrinsic for `Ref(String) -> Externref`.
            const ret = getStringFromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_generic_0000000000000004: function(arg0) {
            // Cast intrinsic for `U64 -> Externref`.
            const ret = BigInt.asUintN(64, arg0);
            return ret;
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            table.set(0, undefined);
            table.set(1024, undefined);
            table.set(1025, null);
            table.set(1026, true);
            table.set(1027, false);
        },
    };
    return {
        __proto__: null,
        "./wwamap_wasm_bg.js": import0,
    };
}

const __wbindgen_enum_WWALanguage = ["en", "ja"];
const WWADocumentFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_wwadocument_free(ptr, 1));

function addToExternrefTable0(obj) {
    const idx = wasm.__externref_table_alloc();
    wasm.__wbindgen_externrefs.set(idx, obj);
    return idx;
}

function debugString(val) {
    switch (typeof val) {
        // primitive types
        case 'number':
        case 'boolean':
        case 'undefined':
        return `${val}`;
        case 'string':
        return JSON.stringify(val);
        case 'bigint':
        return `${val}n`;
        case 'symbol':
        return val.description !== undefined
            ? `Symbol(${val.description})`
            : 'Symbol';
        case 'function':
        return typeof val.name === 'string' && val.name !== ''
            ? `Function(${val.name})`
            : 'Function';
        case 'object': {
            if (val === null) {
                return 'null';
            }
            // objects
            if (Array.isArray(val)) {
                return '[' + Array.from(val, debugString).join(', ') + ']';
            }
            // errors
            if (val instanceof Error) {
                return `${val.name}: ${val.message}\n${val.stack}`;
            }

            const toStringOutput = toString.call(val);
            // Test for built-in
            const className = /\[object ([^\]]+)\]/.exec(toStringOutput)?.[1];

            // Failed to match the standard '[object ClassName]'
            if (className === undefined) {
                return toStringOutput;
            }
            if (className === 'Object') {
                // we're a user defined class or Object
                // JSON.stringify avoids problems with cycles, and is generally much
                // easier than looping through ownProperties of `val`.
                try {
                    return 'Object(' + JSON.stringify(val) + ')';
                } catch (_) {
                    return 'Object';
                }
            }
            // TODO we could test for more things here, like `Set`s and `Map`s.
            return className;
        }
        // Per MDN: 'This list of values is exhaustive.'
        // https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/typeof#description
    }
}

function getArrayU16FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint16ArrayMemory0().subarray(ptr / 2, ptr / 2 + len);
}

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

let cachedDataViewMemory0 = null;
function getDataViewMemory0() {
    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer.detached === true || (cachedDataViewMemory0.buffer.detached === undefined && cachedDataViewMemory0.buffer !== wasm.memory.buffer)) {
        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
    }
    return cachedDataViewMemory0;
}

function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    if (len <= 12) {
        const mem = getUint8ArrayMemory0();
        const end = ptr + len;
        let str = '';
        let i = ptr;
        for (; i + 4 <= end; i += 4) {
            const a = mem[i], b = mem[i + 1], c = mem[i + 2], d = mem[i + 3];
            if ((a | b | c | d) > 0x7F) break;
            str += String.fromCharCode(a, b, c, d);
        }
        for (; i < end; i++) {
            if (mem[i] > 0x7F) break;
            str += String.fromCharCode(mem[i]);
        }
        if (i === end) return str;
    }
    return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

let cachedUint16ArrayMemory0 = null;
function getUint16ArrayMemory0() {
    if (cachedUint16ArrayMemory0 === null || cachedUint16ArrayMemory0.byteLength === 0) {
        cachedUint16ArrayMemory0 = new Uint16Array(wasm.memory.buffer);
    }
    return cachedUint16ArrayMemory0;
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function handleError(f, args) {
    try {
        return f.apply(this, args);
    } catch (e) {
        const idx = addToExternrefTable0(e);
        wasm.__wbindgen_exn_store(idx);
        return null;
    }
}

function isLikeNone(x) {
    return x === undefined || x === null;
}

function passArray16ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 2, 2) >>> 0;
    getUint16ArrayMemory0().set(arg, ptr / 2);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
}

function passArray8ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 1, 1) >>> 0;
    getUint8ArrayMemory0().set(arg, ptr / 1);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_externrefs.get(idx);
    wasm.__externref_table_dealloc(idx);
    return value;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(bytes) {
    numBytesDecoded += bytes.length;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
        cachedTextDecoder.decode();
        numBytesDecoded = bytes.length;
    }
    return cachedTextDecoder.decode(bytes);
}

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedDataViewMemory0 = null;
    cachedUint16ArrayMemory0 = null;
    cachedUint8ArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (!module.ok) {
            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
        }

        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

let __wbg_init_promise;
async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;
    if (__wbg_init_promise === undefined) {
        __wbg_init_promise = __wbg_init_once(module_or_path);
        __wbg_init_promise.catch(() => { __wbg_init_promise = undefined; });
    }
    return __wbg_init_promise;
}

async function __wbg_init_once(module_or_path) {

    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('wwamap_wasm_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };
