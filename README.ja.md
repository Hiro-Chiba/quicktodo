# tui-todo

[![CI](https://github.com/Hiro-Chiba/tui-todo/actions/workflows/ci.yml/badge.svg)](https://github.com/Hiro-Chiba/tui-todo/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

TUI・CLI・MCPサーバーを備えた、小さなターミナルタスク管理ツールです。タスクはローカルのMarkdownファイルに保存し、アカウント・データベース・常駐サービスは不要です。

[English](./README.md)

## プロジェクト状態

ミニマルなコア用途に対しては機能完成とみなします。  
新機能追加は原則凍結し、バグ修正・安全性・ドキュメント品質の改善を優先します。

## インストール

Rust 1.90以降が必要です。Linux・macOS・WindowsをCIで検証します。

ソースからインストールします。

```bash
git clone https://github.com/Hiro-Chiba/tui-todo.git
cd tui-todo
cargo install --locked --path .
```

ファイル変更監視の依存を省く場合は、インストール時に `--no-default-features` を追加してください。このビルドでは外部編集が自動反映されないため、再起動して読み込み直します。

## 使い方

### TUIモード

```bash
tui-todo
```

| キー | 動作 |
|------|------|
| `j` / `↓` | 下に移動 |
| `k` / `↑` | 上に移動 |
| `a` | タスク追加 |
| `e` | タスク編集 |
| `J` / `K` | タスクを下 / 上へ並べ替え |
| `d` | 削除 |
| `!` | 重要タスク切替（未完了は赤、完了済みは暗い赤） |
| `v` | 詳細表示 |
| `Enter` | 完了/未完了切替 |
| `q` / `Ctrl+C` | 終了 |

追加・編集中は `Enter` で保存し、`Esc` でキャンセルします。削除は即時に保存され、元に戻す機能はありません。

表示ルール: 完了タスクは `!` の有無に関係なく常に暗色で表示され、選択中でも行の文字色は上書きされません。

### CLIモード

```bash
tui-todo add "タスク名"    # 追加
tui-todo list              # 一覧
tui-todo done 1            # 完了（番号指定）
tui-todo delete 1          # 削除（番号指定）
tui-todo clear             # 全削除（確認あり）
tui-todo clear -f          # 全削除（確認なし）
tui-todo init              # ローカル初期化
tui-todo path              # 保存場所表示
```

## 保存場所

- **ローカル優先**: `./.tui-todo/todos.md`（`init`で作成）
- **グローバル**: `~/.tui-todo/todos.md`（フォールバック）

```bash
# プロジェクトごとに管理する場合
cd ~/my-project
tui-todo init
```

保存先は起動したカレントディレクトリで決まり、親ディレクトリは探索しません。`path` で確認できます。タスク番号は現在の一覧の1始まりの位置で、削除や並べ替えで変わります。

ファイルは `- [ ] タスク` / `- [x] 完了タスク` の形式です。専用のタスクファイルとして使用してください。通常のMarkdown文書の見出しや段落は保存時に保持されません。

tui-todo同士の書き込みはファイルロックで調整します。外部エディタはこのロックに従うとは限らないため、保存中の同時編集は避けてください。

## AI連携（MCP）

### Claude Code

プロジェクトルートに `.mcp.json` を作成:

```json
{
  "mcpServers": {
    "tui-todo": {
      "command": "tui-todo",
      "args": ["mcp"]
    }
  }
}
```

### Codex

CLIで追加:

```bash
codex mcp add tui-todo -- tui-todo mcp
```

または `~/.codex/config.toml` に追記:

```toml
[mcp_servers.tui-todo]
command = "tui-todo"
args = ["mcp"]
```

### MCPツール

| ツール | 説明 |
|--------|------|
| `tui_todo_add` | タスク追加 |
| `tui_todo_list` | 一覧表示（`status`: `all`/`pending`/`completed`） |
| `tui_todo_toggle` | 完了/未完了切替 |
| `tui_todo_delete` | 削除 |
| `tui_todo_toggle_multiple` | 複数タスクの完了/未完了切替 |
| `tui_todo_delete_multiple` | 複数タスクを一括削除（原子的） |
| `tui_todo_clear` | 全削除 |
| `tui_todo_init` | ローカル初期化 |
| `tui_todo_edit` | テキスト編集 |
| `tui_todo_toggle_important` | 重要フラグ切替 |
| `tui_todo_apply_priority_order` | AI指定の優先順を適用（完了は末尾維持） |

### 使用例

```
「バグ修正をタスクに追加して」→ tui_todo_add
「タスク一覧を見せて」→ tui_todo_list
「未完了だけ見せて」→ tui_todo_list({"status":"pending"})
「1番の完了・未完了を切り替えて」→ tui_todo_toggle
「3番・11番・12番をまとめて切り替えて」→ tui_todo_toggle_multiple
「17番・18番・19番をまとめて削除して」→ tui_todo_delete_multiple
「全部消して」→ tui_todo_clear
「2番を重要にして」→ tui_todo_toggle_important
「優先順を [3,1,2] にして」→ tui_todo_apply_priority_order
```

## 開発

GitHub ActionsのCIは手動実行です。既定ブランチへプッシュする前に、ローカルの検証コマンドを実行してください。

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
cargo test --locked
cargo test --locked --no-default-features  # watch feature 無効ビルド
```

`watch` feature（`notify` によるファイル変更監視）はデフォルト有効です。`--no-default-features` で無効ビルドが可能です。

## リリース

- [Release Guide](docs/RELEASE_GUIDE.md)
- [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md)
- [Minimal Policy](MINIMAL_POLICY_ja.md)

## ライセンス

MIT
