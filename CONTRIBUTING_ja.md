# コントリビューションガイド

`tui-todo` へのコントリビューションを歓迎します。

## 前提

- Rust stable ツールチェーン
- Git

## セットアップ

```bash
git clone https://github.com/Hiro-Chiba/tui-todo.git
cd tui-todo
cargo build
```

## PR前チェック（必須）

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
```

## Pull Request方針

- 変更は小さく、目的を絞る
- 挙動変更時はドキュメントも更新する
- バグ修正・機能変更にはテストを追加/更新する
- コミットメッセージは明確に書く

## リリースノート

ユーザー影響のある変更は同じPRで `CHANGELOG.md` を更新してください。可能なら `CHANGELOG_ja.md` も更新します。

