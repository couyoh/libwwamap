# libwwamap - WWAマップ編集ライブラリ

WWA（World Wide Adventure）マップデータ（`.dat`）の読み込みや編集ができるライブラリです。
現在はRustとWebAssemblyに対応しています。

## 使用例

- [迷路を自動生成するWWA](https://couyoh.github.io/libwwamap/examples/maze/) ([ソースコード](crates/wwamap-wasm/examples/maze/))
- [WWAEditor](https://couyoh.github.io/WWAEditor/) ([ソースコード](https://github.com/couyoh/WWAEditor))

## JavaScript / TypeScript

ビルド済みファイルを`wasm-dist`ブランチで配布しています。submoduleとして追加すれば、Rustをインストールせずに使えます。TypeScriptの型定義も含まれています。

```sh
git submodule add -b wasm-dist https://github.com/couyoh/libwwamap pkg
```

次の例では、マップを読み込み、物体パーツを1つ置いて、保存用のデータを作ります。

```js
import init, { WWADocument } from "./pkg/wwamap_wasm.js";

await init();

const response = await fetch("caves01.dat");
const doc = new WWADocument(new Uint8Array(await response.arrayBuffer()));

doc.setObjectTile(10, 5, 42); // 物体パーツ42番を(10, 5)に置く

const bytes = doc.toBytes();
```

APIの詳細は、[JavaScript / TypeScript版のAPIドキュメント](https://couyoh.github.io/libwwamap/js/)を参照してください。


## Rust

`Cargo.toml` に次の指定を追加します。Rust 1.88以降が必要です。

```toml
[dependencies]
wwamap = { git = "https://github.com/couyoh/libwwamap", tag = "v0.1.0" }
```

次の例では、ワールド名を変え、物体パーツを1つ置いて保存します。

```rust
use wwamap::MapDocument;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("caves01.dat")?;
    let mut doc = MapDocument::parse(&bytes)?;

    doc.strings_mut().set_title("My dungeon")?;
    doc.object_layer_mut().set(10, 5, 42)?; // 物体パーツ42番を(10, 5)に置く

    std::fs::write("caves01-new.dat", doc.to_bytes())?;
    Ok(())
}
```

APIの詳細は、[Rust版のAPIドキュメント](https://couyoh.github.io/libwwamap/rust/wwamap/)を参照してください。

## ライセンス

[LGPL-3.0-or-later](LICENSE)
