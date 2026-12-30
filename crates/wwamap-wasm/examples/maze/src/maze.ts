// 迷路を生成し、WWAのマップに変換する
import { WWADocument, WWASystemMessage, type PointData } from "wwamap-wasm";

export interface Maze {
    /** 1辺のマス数 */
    size: number;
    /** `open[y][x]`は、通路ならtrue */
    open: boolean[][];
    start: PointData;
    key: PointData;
    door: PointData;
    goal: PointData;
}

const DIRECTIONS: PointData[] = [
    { x: 0, y: -1 },
    { x: 1, y: 0 },
    { x: 0, y: 1 },
    { x: -1, y: 0 },
];

function neighbors(from: PointData, steps: number): PointData[] {
    return DIRECTIONS.map((d) => ({ x: from.x + d.x * steps, y: from.y + d.y * steps }));
}

function carve(size: number, random: () => number, start: PointData): boolean[][] {
    const open = Array.from({ length: size }, () => Array<boolean>(size).fill(false));
    open[start.y][start.x] = true;
    const path = [start];
    while (path.length > 0) {
        const here = path[path.length - 1];
        const next = neighbors(here, 2).filter((p) => open[p.y]?.[p.x] === false);
        if (next.length === 0) {
            path.pop();
            continue;
        }
        const to = next[Math.floor(random() * next.length)];
        open[(here.y + to.y) / 2][(here.x + to.x) / 2] = true;
        open[to.y][to.x] = true;
        path.push(to);
    }
    return open;
}

function roomsByDistance(open: boolean[][], start: PointData): PointData[] {
    const rooms: (PointData & { isDeadEnd: boolean })[] = [];
    const seen = open.map((row) => row.map((isOpen) => !isOpen));
    seen[start.y][start.x] = true;
    const queue = [start];
    for (const here of queue) {
        const exits = neighbors(here, 1).filter((p) => open[p.y][p.x]);
        if (here !== start && here.x % 2 === 1 && here.y % 2 === 1) {
            rooms.push({ ...here, isDeadEnd: exits.length === 1 });
        }
        for (const p of exits.filter((p) => !seen[p.y][p.x])) {
            seen[p.y][p.x] = true;
            queue.push(p);
        }
    }
    rooms.reverse();
    return [...rooms.filter((r) => r.isDeadEnd), ...rooms.filter((r) => !r.isDeadEnd)];
}

/**
 * 鍵と扉のある迷路。扉の先はゴールだけなので、鍵には必ずたどり着ける
 * @param size 1辺のマス数。画面の数×10+1（11、21、…、1001）
 * @param random 乱数（0以上1未満）
 */
export function generateMaze(size: number, random: () => number = Math.random): Maze {
    const start = { x: 1, y: 1 };
    const open = carve(size, random, start);
    const [goal, key] = roomsByDistance(open, start);
    const door = neighbors(goal, 1).find((p) => open[p.y][p.x]);
    if (!door) {
        throw new Error("ゴールへの通路なし");
    }
    return { size, open, start, key, door, goal };
}

export function mazeToMap(maze: Maze): Uint8Array {
    const doc = WWADocument.createEmpty();
    try {
        // マップサイズは101マスから50マス刻みである。迷路が収まる最小の大きさに変更する
        doc.resize(Math.max(101, Math.ceil((maze.size - 1) / 50) * 50 + 1));
        doc.title = "迷路";
        doc.imageFile = "mapcg.gif";
        // 効果音をオンにするため、システムメッセージに"ON"を設定する
        doc.setSystemMessage(WWASystemMessage.SoundConfirm, "ON");

        // imageはmapcg.gifの中での列（x）と行（y）。どちらも0から数える
        const floor = doc.defineMapPart({ kind: "Street", image: { x: 0, y: 4 } });
        const wall = doc.defineMapPart({ kind: "Wall", image: { x: 6, y: 5 } });
        const entrance = doc.defineMapPart({
            kind: "Street",
            image: { x: 1, y: 4 },
            message: "鍵を見つけて、扉の先の宝箱を目指そう！",
        });
        const key = doc.defineObjectPart({
            kind: "Item",
            image: { x: 4, y: 5 },
            message: "鍵を手に入れた！",
            sound: 15,
        });
        const door = doc.defineObjectPart({
            kind: "Door",
            image: { x: 4, y: 4 },
            item: key,
            sound: 13,
        });
        const goal = doc.defineObjectPart({
            kind: "Message",
            image: { x: 6, y: 8 },
            message: "宝箱を見つけた！\nゴール！",
            sound: 10,
        });

        maze.open.forEach((row, y) => {
            row.forEach((isOpen, x) => doc.setMapTile(x, y, isOpen ? floor : wall));
        });
        doc.setMapTile(maze.start.x, maze.start.y, entrance);
        doc.setObjectTile(maze.key.x, maze.key.y, key);
        doc.setObjectTile(maze.door.x, maze.door.y, door);
        doc.setObjectTile(maze.goal.x, maze.goal.y, goal);
        doc.setPlayer({
            ...doc.player(),
            position: maze.start,
            gameoverPosition: maze.start,
            energy: 100,
        });

        return doc.toBytes();
    } finally {
        doc.free();
    }
}
