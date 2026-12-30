import init, { WWADocument } from "wwamap-wasm";
import { generateMaze, mazeToMap } from "./maze.js";

const IMAGE_URL = "../../node_modules/@wwawing/assets/images/mapcg.gif";

function find<T extends Element>(selector: string, type: new () => T): T {
    const element = document.querySelector(selector);
    if (!(element instanceof type)) {
        throw new Error(`${selector} が見つかりません`);
    }
    return element;
}

const form = find("form", HTMLFormElement);
const size = find("#size", HTMLInputElement);
const save = find("#save", HTMLAnchorElement);
const game = find("#game", HTMLElement);
const status = find("#status", HTMLElement);

function blobId(url: string): string {
    return url.slice(url.lastIndexOf("/") + 1);
}

function mapForPlay(map: Uint8Array, imageUrl: string): Uint8Array {
    const doc = new WWADocument(map);
    try {
        doc.imageFile = blobId(imageUrl);
        return doc.toBytes();
    } finally {
        doc.free();
    }
}

function blobUrl(bytes: Uint8Array): string {
    return URL.createObjectURL(new Blob([new Uint8Array(bytes)]));
}

function play(mapUrl: string): void {
    const frame = document.createElement("iframe");
    frame.title = "迷路";
    // セーブデータはページのURLごとに保存されるため、別の迷路のデータと混ざらないように区別する
    frame.src = `play.html?${blobId(mapUrl)}`;
    frame.dataset.map = mapUrl;
    // フォーカスがないと、キー入力はゲームに届かない
    frame.addEventListener("load", () => frame.contentWindow?.focus());
    game.replaceChildren(frame);
}

async function start(): Promise<void> {
    const response = await fetch(IMAGE_URL);
    if (!response.ok) {
        throw new Error("画像がありません。npm ci を実行してください");
    }
    const [image] = await Promise.all([response.blob(), init()]);
    const imageUrl = URL.createObjectURL(image);
    let playUrl = "";

    const create = () => {
        const map = mazeToMap(generateMaze(size.valueAsNumber * 10 + 1));

        URL.revokeObjectURL(save.href);
        save.href = blobUrl(map);

        URL.revokeObjectURL(playUrl);
        playUrl = blobUrl(mapForPlay(map, imageUrl));
        play(playUrl);
    };
    form.addEventListener("submit", (event) => {
        event.preventDefault();
        create();
    });
    create();
    find("#controls", HTMLFieldSetElement).disabled = false;
    find("#downloads", HTMLElement).hidden = false;
    status.textContent = "";
}

start().catch((error: unknown) => {
    status.textContent = `エラー: ${error instanceof Error ? error.message : error}`;
});
