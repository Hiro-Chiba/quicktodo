# コントリビューションガイド

`tui-todo` へのコントリビューションを歓迎します。

## 前提

- Rust stable ツールチェーン
- Git

## セットアップ

```bash
git clone https://github.com/Hiro-Chiba/tui-todo.git
cd tui-todo
cargo build --locked
```

## PR前チェック（必須）

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
cargo test --locked
cargo test --locked --no-default-features
```

## Pull Request方針

- 変更は小さく、目的を絞る
- 原則として `MINIMAL_POLICY_ja.md` に従う
- 挙動変更時はドキュメントも更新する
- バグ修正・機能変更にはテストを追加/更新する
- コミットメッセージは明確に書く

## スコープ方針

- 新機能提案は原則スコープ外とする
- 受け入れる範囲: バグ修正、安全性改善、ドキュメント整合、依存メンテナンス
- ユーザー向け複雑性が増える変更は、必要性の明確な根拠を添える

## リリースノート

ユーザー影響のある変更は同じPRで `CHANGELOG.md` を更新してください。可能なら `CHANGELOG_ja.md` も更新します。

GitHub ActionsのCIは手動実行です。既定ブランチへプッシュする前に、ローカルの検証コマンドを実行してください。
