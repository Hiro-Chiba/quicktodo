# tui-todo

Claude Code連携可能なターミナルタスク管理TUI

## インストール

```bash
cargo install --path .
```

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
| `d` | 削除 |
| `Enter` / `Space` | 完了/未完了切替 |
| `q` / `Ctrl+C` | 終了 |

### CLIモード

```bash
tui-todo add "タスク名"    # 追加
tui-todo list              # 一覧
tui-todo done 1            # 完了（番号指定）
tui-todo delete 1          # 削除（番号指定）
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

## Claude Code連携（MCP）

### 設定

`~/.claude/claude_desktop_config.json`:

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

設定後、Claude Codeを再起動。

### MCPツール（5種）

| ツール | 説明 |
|--------|------|
| `tui_todo_add` | タスク追加 |
| `tui_todo_list` | 一覧 + ステータス表示 |
| `tui_todo_toggle` | 完了/未完了切替 |
| `tui_todo_delete` | 削除 |
| `tui_todo_init` | ローカル初期化 |

### 使用例

```
「バグ修正をタスクに追加して」→ tui_todo_add
「タスク一覧を見せて」→ tui_todo_list
「1番を完了にして」→ tui_todo_toggle
```

## ライセンス

MIT
