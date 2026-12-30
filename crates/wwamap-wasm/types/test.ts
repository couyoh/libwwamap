// 型定義の検査。実行はせず、tscでコンパイルするだけである。間違った使い方には、エラーを
// 期待する指定（ts-expect-error）を付けており、anyの残っている箇所があれば検査は失敗する
import {
    setLanguage,
    WWADocument,
    type CommonPartAttrs,
    type Issue,
    type MapPartKind,
    type ObjectPartAttrs,
    type ObjectPartKind,
    type PlayerData,
} from "../pkg/wwamap_wasm.js";

const doc = WWADocument.createEmpty();

setLanguage("ja");
// @ts-expect-error 未対応の言語
setLanguage("fr");

const player: PlayerData = doc.player();
doc.setPlayer({ ...player, energy: 100 });
// @ts-expect-error 存在しないフィールド
player.enrgy;
// @ts-expect-error フィールドの不足
doc.setPlayer({ energy: 100 });

const issues: Issue[] = doc.check();
issues.filter((issue) => issue.severity === "error").map((issue) => issue.message);
// @ts-expect-error 存在しない深刻度
issues.filter((issue) => issue.severity === "fatal");

const id: number = doc.defineObjectPart({
    kind: "LocalGate",
    image: { x: 3, y: 5 },
    message: "",
    jump: { x: { type: "absolute", value: 12 }, y: { type: "player" } },
    appearances: [{ part: 0, x: { type: "relative", value: -1 }, y: { type: "player" }, layer: 0 }],
});
doc.updateObjectPart(id, { kind: "Monster", energy: 10 });
// @ts-expect-error 背景パーツ専用の種類
doc.defineObjectPart({ kind: "Wall" });
// @ts-expect-error 存在しないフィールド
doc.updateObjectPart(id, { enrgy: 10 });

doc.defineMapPart({ kind: "Wall", image: { x: 1, y: 0 } });
doc.updateMapPart(1, { number: 5 });
// @ts-expect-error 物体パーツ専用の種類
doc.defineMapPart({ kind: "Door" });
// @ts-expect-error 物体パーツ専用のフィールド
doc.defineMapPart({ kind: "Wall", energy: 10 });
const withEnergy = { number: 1, energy: 10 };
// @ts-expect-error 変数を経由した、物体パーツ専用のフィールド
doc.updateMapPart(1, withEnergy);
doc.updateObjectPart(id, withEnergy);
doc.updateMapPart(1, { ...doc.mapPartAttrs(1), sound: 3 });
// @ts-expect-error 値の型の間違い
doc.updateMapPart(1, { number: "5" });

// @ts-expect-error nullの可能性
doc.objectPart(id).kind;
// @ts-expect-error nullの可能性
doc.mapPart(1).kind;
const objectKind: ObjectPartKind | undefined = doc.objectPart(id)?.kind;
const mapKind: MapPartKind | undefined = doc.mapPart(1)?.kind;

const objectAttrs: ObjectPartAttrs | null = doc.objectPartAttrs(id);
const commonAttrs: (CommonPartAttrs | null)[] = [doc.objectPartCommonAttrs(id), doc.mapPartAttrs(1)];
if (objectAttrs) {
    const mode: number = objectAttrs.mode;
    // @ts-expect-error 種類によっては省略されるフィールド
    const energy: number = objectAttrs.energy;
}
// @ts-expect-error 物体パーツ専用のフィールド
commonAttrs[0]?.energy;
// @ts-expect-error 存在しないフィールド
doc.mapPartAttrs(1)?.itme;
