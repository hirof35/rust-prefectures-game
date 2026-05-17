# 47都道府県当てゲーム (Rust Edition)
<img width="998" height="786" alt="スクリーンショット 2026-05-17 165302" src="https://github.com/user-attachments/assets/f83c3be0-d1f4-4385-9813-0470d514a79e" />

Rustの軽量2Dゲームフレームワーク `macroquad` を使用して作られた、日本の47都道府県を当てるタイムアタッククイズゲームです。画面に提示された都道府県を日本地図からクリックして探し出し、全問正解するまでの時間を競います。

## 🎮 機能・特徴

- **ゲームサイクル管理**: タイトル画面 ➔ クイズ本編 ➔ 結果発表（リザルト）のスムーズな遷移。
- **マルチポリゴン対応**: 離島（長崎県、沖縄県など）や飛び地もしっかりカバーした正確なクリック判定。
- **ポップアップ演出**: 正解時は「正解！」、お手付き（ミス）時は「クリックした県名」がマウス位置にフワッと浮かび上がるアニメーションエフェクト。
- **ランキングシステム**: 過去のクリアタイム上位5件を `ranking.json` に自動保存。ハイスコア更新時は色が変わってお知らせ。
- **セーフティ設計**: 地図データ（GeoJSON）がない場合でも、ダミーデータ（北海道・東京都）で起動してテストプレイが可能。

## 🛠️ 動作環境・前提条件

- **Rust**: 1.70.0 以上推奨
- **OS**: Windows / macOS / Linux

## 📦 セットアップと実行手順

### 1. リポジトリのクローン、またはプロジェクトの作成
```bash
cargo new rust-prefectures-game
cd rust-prefectures-game
2. 依存関係の追加 (Cargo.toml)
Cargo.toml の [dependencies] に以下を追記してください。

Ini, TOML
[dependencies]
macroquad = "0.4"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
3. ソースコードの配置
src/main.rs にゲームの本体コードを貼り付けます。

4. 外部リソース（フォント・地図）の配置
ゲームを正常に（日本語で）動かすために、プロジェクトのルートディレクトリ（Cargo.toml と同じフォルダ）に以下の2つのファイルを配置してください。

font.ttf (必須):

日本語に対応したTrueTypeフォントファイル。

（Windowsの場合、C:\Windows\Fonts\msgothic.ttc などをコピーして font.ttf にリネームして配置すれば手軽に動かせます）

japan.geojson (推奨):

都道府県の境界データが含まれたGeoJSONファイル。各要素の properties 内に "name": "東京都" のような日本語名が含まれている必要があります。

※ファイルがない場合は、自動的にデモモード（北海道と東京都のみ）で起動します。

5. 実行
準備が整ったら、以下のコマンドでゲームが起動します。

Bash
cargo run --release
(※初回起動時はビルドに少し時間がかかります)

⌨️ 操作方法
タイトル画面: マウス左クリックでゲーム開始

ゲーム画面:

マウス移動：カーソル操作

マウス左クリック：都道府県の選択

リザルト画面: [スペースキー] を押すとタイトル画面に戻る

🗂️ データ構造について
ランキングデータ
ゲームをクリアすると、実行ファイルと同じ階層に ranking.json が自動生成されます。手動でランキングをリセットしたい場合は、このファイルを削除してください。

📄 ライセンス
This project is licensed under the MIT License.


---

### 追加のカスタマイズのヒント
もし今後、効果音（SE）を追加した場合は、上記の「外部リソースの配置」の項目に `correct.wav` や `miss.wav` の説明を追記すると、さらに親切なREADMEになります！<img width="998" height="786" alt="スクリーンショット 2026-05-17 165302" src="https://github.com/user-attachments/assets/436e9d5e-82a3-4569-9b97-95111d883e67" />
<img width="998" height="786" alt="スクリーンショット 2026-05-17 165302" src="https://github.com/user-attachments/assets/22a8efeb-b144-4f24-b72e-cf58fc03684f" />
