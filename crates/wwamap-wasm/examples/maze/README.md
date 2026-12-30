# 迷路を自動生成するWWAサンプル

## 動かし方

次のコマンドを実行し、<http://localhost:8000/examples/maze/>へアクセスする

```sh
cargo install wasm-pack --locked  # wasm-packのインストール（初回のみ）
npm ci                      # WWA WingとTypeScriptの取得
npm run build               # WASM版のビルド（pkg/）
npm start -w examples/maze  # 迷路のコンパイル（src/ → js/）と配信
```
