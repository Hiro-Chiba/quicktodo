# 変更履歴

このプロジェクトの主な変更はこのファイルに記録します。

形式は [Keep a Changelog](https://keepachangelog.com/ja/1.1.0/) に準拠し、
バージョニングは [Semantic Versioning](https://semver.org/lang/ja/) に従います。

## [Unreleased]

### 追加
- GitHub Actions CI ワークフロー（`fmt`、`clippy`、`test`、`build`）
- タグ起点の GitHub Release ワークフロー（複数OSバイナリ + SHA256）
- 公開向けドキュメント（`CONTRIBUTING.md`, `docs/RELEASE_GUIDE.md`）
- `storage` / `cli` の最小自動テスト
- ミニマル方針ドキュメント（`MINIMAL_POLICY.md`, `MINIMAL_POLICY_ja.md`）
- Cargo と GitHub Actions の Dependabot 設定

### 変更
- Cargo 公開メタデータを強化（`authors`, `homepage`, `documentation`, `readme`）
- README（英日）に開発・リリース情報を追記
- CONTRIBUTING（英日）に最小スコープ運用ルールを明記
- CIを拡張（OS/Rustマトリクス build+test、docチェック、security audit）
- `Cargo.toml` に `rust-version = "1.90.0"` を追加

## [0.1.0] - 2026-02-13

### 追加
- ターミナルTUIでのタスク管理
- CLIコマンド: `add`, `list`, `done`, `delete`, `clear`, `init`, `path`
- AI連携用 MCP サーバーモード（`tui-todo mcp`）
- ローカル優先ストレージ（`./.tui-todo/todos.md`、なければホーム配下）
