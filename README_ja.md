# quicktodo

[![CI](https://github.com/Hiro-Chiba/quicktodo/actions/workflows/ci.yml/badge.svg)](https://github.com/Hiro-Chiba/quicktodo/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![MSRV](https://img.shields.io/badge/MSRV-1.91-blue.svg)](Cargo.toml)

**ターミナルから離れずに使える、小さなTodoリスト。**

![タスクの完了と解除、追加、重要マーク、並べ替え、編集、絞り込み、削除と取り消し](assets/demo.gif)

キーボードで操作でき、タスクはMarkdownファイルに保存されます。MCPサーバーも備えており、AIエージェントと同じリストを使えます。

[English](README.md) · [使い方ガイド](docs/usage_ja.md) · [変更履歴](CHANGELOG.md)

## インストール

Rust 1.91以降が必要です。

```bash
cargo install --locked --git https://github.com/Hiro-Chiba/quicktodo
```

macOS・Linux・Windowsで動きます。`--no-default-features` を付けるとファイル監視を省けます。その場合、ほかで行った変更はTUIを開き直すと反映されます。

## 使い方

`quicktodo` を実行するとリストが開きます。

| キー | 動作 |
| --- | --- |
| `j` / `k` または矢印 | タスクを選ぶ |
| `a` / `e` | 追加、編集 |
| `Enter` | 完了、未完了の切り替え |
| `!` | 重要マーク |
| `J` / `K` | 並べ替え |
| `Tab` | 全件と未完了の切り替え |
| `d` / `u` | 削除、直前の削除の取り消し |
| `v` | 全文を読む |
| `?` | すべての操作を表示 |
| `q` | 終了 |

マウスでの選択と、ドラッグでの並べ替えもできます。変更はすぐに保存されます。

<details>
<summary>全文表示と操作一覧</summary>

![長いタスクの全文を読み、操作一覧を開く様子](assets/details.gif)

</details>

シェルからも同じリストを扱えます。

```bash
quicktodo add "ドキュメントを書く"
quicktodo list
quicktodo done 1
quicktodo delete 1
quicktodo clear             # 確認のうえ全削除
```

<details>
<summary>シェルでの操作例</summary>

![シェルからタスクを追加、完了、削除、一覧表示する様子](assets/cli.gif)

</details>

## AIエージェントと共有する

`quicktodo mcp` でstdioのMCPサーバーが起動します。エージェントが追加したタスクは、開いたままのリストにも現れます。

![MCPで送った3件のタスクが、開いているリストに現れる様子](assets/mcp.gif)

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

追加・一覧・編集・完了・削除・並べ替えができます（[ツールの一覧](docs/usage_ja.md#mcpのツール)）。プロジェクトごとのリストを使うときは、そのディレクトリでサーバーを起動してください。

## 保存場所

タスクは `~/.quicktodo/todos.md` に保存されます。`quicktodo init` を実行すると、そのディレクトリ専用のリストを `./.quicktodo/todos.md` に作ります。使用中のファイルは `quicktodo path` で確認できます。親ディレクトリは探しません。

```markdown
- [ ] [!] Record a quick demo
- [x] Ship something small
```

ファイルは手で編集できますが、次の点にご注意ください。

- 残るのはチェックボックスの行だけです。ほかの文章は次の保存で消えます。
- タスク番号はリスト内の位置です。削除や並べ替えで変わります。
- quicktodo同士の書き込みは調整されますが、ほかのエディタとは調整されません。同時の保存は避けてください。
- cloneしたリポジトリに書き込み先を変えられないよう、プロジェクト内のシンボリックリンクには書き込みません。全体のリストを別の場所に置くときは、`~/.quicktodo` ディレクトリをリンクにしてください。

## 開発への参加

不具合の修正や、データの保護、互換性の改善を歓迎します。[Issue](https://github.com/Hiro-Chiba/quicktodo/issues) か [Pull Request](https://github.com/Hiro-Chiba/quicktodo/pulls) をお送りください。機能は意図的に小さく保っているため、新しいコマンドの追加は先にIssueでご相談ください。

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
cargo test --locked
python3 tests/terminal_e2e.py --binary target/debug/quicktodo
cargo test --locked --no-default-features
cargo audit
```

設計とCIの範囲は[設計](docs/architecture.md)、リリースは[リリース手順](docs/releasing.md)、上の動画の撮り方は[デモの収録](assets/README.md)にまとめています。

[MITライセンス](LICENSE)
