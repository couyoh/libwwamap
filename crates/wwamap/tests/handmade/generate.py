#!/usr/bin/env python3
"""tests/handmade.rs で使うマップファイルの生成

使い方: python3 generate.py（このファイルと同じフォルダに出力）

"""

import struct
from pathlib import Path

SIZE = 101
PART_WORDS = 60
VERSION = 31


def compress(data):
    at = lambda i: data[i] if i < len(data) else 0
    out, i, counter = bytearray(), 0, 0
    while i < len(data):
        b = data[i]
        if b == at(i + 1):
            counter += 1
            if counter == 255 or i + 2 > len(data):
                out += bytes([b, b, counter])
                i += 1
                counter = 0
        else:
            out += bytes([b, b, counter] if counter else [b])
            counter = 0
        i += 1
    return bytes(out) + bytes(3)


def checksum(data):
    signed = lambda b: b - 256 if b > 127 else b
    return sum(signed(b) * (n % 8 + 1) for n, b in enumerate(data) if n >= 2) & 0xFFFF


def part(number, kind, last_layer=0):
    words = [0] * PART_WORDS
    words[0], words[3], words[6] = number, kind, 40
    if last_layer:
        # 最後の出現パーツの枠。パーツ番号、x、y、レイヤーの順に並ぶ
        words[56:60] = [1, 1, 1, last_layer]
    return words


def block(tiles=(), map_parts=None, last_layer=1, version=VERSION, stored=None):
    """展開後のデータ。last_layer が1の場合、最後の2バイトは 01 00"""
    map_parts = map_parts or [[0] * PART_WORDS, part(1, 1)]
    object_parts = [[0] * PART_WORDS, part(1, 1, last_layer)]
    header = [0] * 45
    header[1] = version
    header[5:9] = [1000, 10, 10, 0]  # 生命力、攻撃力、防御力、所持金
    header[17], header[18] = len(map_parts), len(object_parts)
    header[19:23] = [50, 50, 50, 51]  # 初期位置とゲームオーバー位置
    header[23], header[24] = SIZE, 10  # マップサイズとメッセージの個数
    cells = [0] * SIZE**2
    for index, number in dict(tiles).items():
        cells[index] = number
    words = header + cells + [0] * SIZE**2 + sum(map_parts + object_parts, [])
    data = bytearray(struct.pack(f"<{len(words)}H", *words))
    data[:2] = struct.pack("<H", checksum(data) if stored is None else stored)
    return bytes(data)


def strings():
    # 暗証番号、メッセージ10個、ワールド名、旧形式の項目2つ、画像名、拡張メッセージ20個
    items = [""] * 11 + ["handmade", "", "", "handmade.gif"] + [""] * 20
    return "".join(s + "\0" for s in items).encode("utf-16-le")


def run_limits():
    """0の連続が255、256、257、512、513バイト、1の連続が256、258バイトのマップ

    1は 01 00、256は 00 01、257は 01 01 のバイト列
    """
    tiles = {0: 1, 128: 1, 256: 256, 257: 1, 386: 1, 642: 256, 643: 1, 900: 1}
    tiles.update({i: 257 for i in range(901, 1029)})
    tiles.update({i: 257 for i in range(1030, 1159)})
    map_parts = [[0] * PART_WORDS for _ in range(258)]
    for number in (1, 256, 257):
        map_parts[number] = part(number, 1)
    return block(tiles, map_parts)


def checksum_run():
    """チェックサムの2バイトとバージョンのバイトが、すべて31のマップ"""
    remaining = VERSION * 257 - checksum(block())
    tiles = {}
    for index in range(SIZE**2):
        weight = (90 + index * 2) % 8 + 1
        if weight <= remaining:
            tiles[index] = 1
            remaining -= weight
    data = block(tiles)
    assert data[:3] == bytes([VERSION] * 3)
    return data


def main():
    normal = compress(block())
    files = {
        "trailing_zero": normal + strings(),
        "trailing_zeros": compress(block(last_layer=0)) + strings(),
        "run_limits": compress(run_limits()) + strings(),
        "checksum_run": compress(checksum_run()) + strings(),
        "bad_no_terminator": normal[:-1],
        "bad_checksum": compress(block(stored=0x1234)) + strings(),
        "bad_version": compress(block(version=32)) + strings(),
        "bad_too_short": compress(short_block()) + strings(),
        # 最後のNULだけを取り除いた場合は、空の文字列として読み込める
        "bad_strings": normal + strings()[:-4],
    }
    for name, data in files.items():
        Path(__file__).with_name(f"{name}.dat").write_bytes(data)


def short_block():
    """最後のワードがなく、チェックサムは正しいデータ"""
    data = bytearray(block()[:-2])
    data[:2] = struct.pack("<H", checksum(data))
    return bytes(data)


if __name__ == "__main__":
    main()
