# 変更履歴

このプロジェクトの主な変更はこのファイルに記録します。

形式は [Keep a Changelog](https://keepachangelog.com/ja/1.1.0/) に準拠し、
バージョニングは [Semantic Versioning](https://semver.org/lang/ja/) に従います。

## [Unreleased]

### 追加
- サービス層 `service.rs` を導入（CLI/MCP共通のビジネスロジック集約）
- MCP ツール実装を `mcp/tools.rs` に分離
- `watch` feature flag（notify を条件付き依存に変更）
- MCP JSON リクエストサイズ制限（1MB）
- 全公開関数に doc comment を追加
- GitHub Actions CI ワークフロー（`fmt`、`clippy`、`test`、`build`）
- タグ起点の GitHub Release ワークフロー（複数OSバイナリ + SHA256）
- 公開向けドキュメント（`CONTRIBUTING.md`, `docs/RELEASE_GUIDE.md`）
- `storage` / `cli` の最小自動テスト
- ミニマル方針ドキュメント（`MINIMAL_POLICY.md`, `MINIMAL_POLICY_ja.md`）
- Cargo と GitHub Actions の Dependabot 設定

### 変更
- `toggle_task`/`toggle_important`/`toggle_multiple` のクロージャ内で値を返すように修正（パニック防止）
- `App::new()` のエラーハンドリングを `unwrap_or_default` から明示的な match に変更
- UI 描画の allocation 削減（`truncate_middle`、`render_chip`、タイトル生成）
- マジックナンバーを名前付き定数に置換
- CLI/MCP間のバリデーションロジックを重複排除
- 保存処理をアトミック書込（一時ファイル経由 rename）に変更
- Cargo 公開メタデータを強化（`authors`, `homepage`, `documentation`, `readme`）
- README（英日）に開発・リリース情報を追記
- CONTRIBUTING（英日）に最小スコープ運用ルールを明記
- CIを拡張（OS/Rustマトリクス build+test、docチェック、security audit）
- `Cargo.toml` に `rust-version = "1.90.0"` を追加

### 修正
- `toggle_task`/`toggle_important`/`toggle_multiple` でクロージャ外の配列アクセスによる潜在的パニック

## [0.1.0] - 2026-02-13

### 追加
- ターミナルTUIでのタスク管理
- CLIコマンド: `add`, `list`, `done`, `delete`, `clear`, `init`, `path`
- AI連携用 MCP サーバーモード（`tui-todo mcp`）
- ローカル優先ストレージ（`./.tui-todo/todos.md`、なければホーム配下）
