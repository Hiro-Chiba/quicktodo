# quicktodo

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[English](README.md) · [変更履歴](CHANGELOG.md)

キーボード操作、Markdown保存、MCPサーバーを備えた、小さなターミナルTodoリストです。

<p align="center">
  <img src="assets/demo.gif" alt="quicktodoでタスクの追加・重要マーク・完了・絞り込み・削除の取り消しを行うデモ" width="80%">
</p>

## インストール

Rust 1.90以降が必要です。Linux・macOS・Windowsに対応しています。

```bash
git clone https://github.com/Hiro-Chiba/quicktodo.git
cd quicktodo
cargo install --locked --path .
```

`--no-default-features` を追加すると、ファイル監視とその依存を省けます。この場合、外部編集の反映にはTUIの再起動が必要です。

## 使い方

```bash
quicktodo                  # TUIを開く
quicktodo add "ドキュメントを書く" # タスクを追加
quicktodo list             # 一覧
quicktodo done 1           # 1番を完了にする
quicktodo delete 1         # 1番を削除
quicktodo clear            # 全削除（確認あり）
quicktodo init             # このディレクトリでローカル保存を使う
quicktodo path             # 保存先を表示
```

## キー操作

| キー | 動作 |
| --- | --- |
| `j/k` または矢印 | 選択 |
| `a` / `e` | 追加 / 編集 |
| `Enter` | 完了・未完了の切り替え |
| `!` | 重要マークの切り替え |
| `J/K` | 並べ替え |
| `Tab` | 全件・未完了を切り替え |
| `u` | 直前の削除を取り消す |
| `d` | 削除 |
| `v` | 全文表示 |
| `?` | 全操作を表示 |
| `q` / `Ctrl+C` | 終了 |

全文表示（`v`）では上下キー・`j/k` でスクロール、`Home`・`End` で先頭・末尾へ移動し、`v`・`Esc`・`q` で閉じます。

通常は一覧を広く表示し、追加・編集時だけ入力欄を表示します。`?` で全操作を確認でき、上下キーでスクロール、`?`・`Esc`・`q` で閉じます。

編集中は左右キーと `Home`・`End` でカーソルを移動し、`Backspace`・`Delete` で削除、`Enter` で保存、`Esc` でキャンセルします。長い入力はカーソルに合わせて横スクロールします。マウスでの選択・ドラッグによる並べ替えにも対応しています。変更は即時保存され、結果を画面下部に表示します。`u` で直前の削除を取り消せます。次の変更や再読み込みの成功で取り消し履歴は消えます。

## 保存先

通常は `~/.quicktodo/todos.md` に保存します。`quicktodo init` を実行すると、代わりに `./.quicktodo/todos.md` を使います。確認するのはカレントディレクトリだけで、親は探索しません。タスク番号は一覧の位置で、削除や並べ替えによって変わります。

Markdownのチェックボックスと、重要マーク `[!]` を使う専用ファイルです。タスク以外の文章は保存時に失われます。quicktodo同士の書き込みは調整されますが、保存中に外部エディタで同時編集することは避けてください。

## MCP

`quicktodo mcp` をstdioサーバーとして起動します。JSON形式の設定を使うクライアントでは、次のサーバー設定を追加します。

```json
{
  "mcpServers": {
    "quicktodo": {
      "command": "quicktodo",
      "args": ["mcp"]
    }
  }
}
```

追加・一覧・編集・完了切り替え・削除・並べ替えのツールをクライアントが取得します。ローカル保存を使う場合は、プロジェクトのディレクトリでサーバーを起動してください。

## 開発

小さなコアを維持し、不具合修正・データ保護・互換性の改善を優先します。

```bash
actionlint
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
cargo test --locked
cargo test --locked --no-default-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --no-default-features
cargo audit
```

開発・リリースには `rust-toolchain.toml` のRust 1.98.1を使います。最小対応バージョンはRust 1.90です。プッシュ前にローカルで検証します。GitHub ActionsのCIは手動実行です。通常はワークフローとシェルの構文、整形、型と静的解析、テスト、ドキュメント、依存関係の脆弱性を確認します。実行時に `compatibility` を有効にすると、macOS・Windows・Rust 1.90もテストします。上記のローカル検証には `actionlint`・`shellcheck`・`cargo-audit` も必要です。保守の詳細は[設計](docs/architecture.md)と[リリース手順](docs/releasing.md)にまとめています。

## ライセンス

MIT
