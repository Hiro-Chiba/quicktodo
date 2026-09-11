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
- anyhow と Ratatui のパッチ更新により、ロックファイルのRustSec警告を解消。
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
- CLI/MCPの同時保存をファイルロックと個別の一時ファイルで保護し、全削除の確認中に更新があれば中止するように修正。
- CLIの `done` を繰り返しても完了状態を維持し、`list` の重要表示と `--version` を追加。
- MCPのローカル初期化で同一プロセスの保存先を切り替え、大きな要求は読み込み中からサイズを制限。
- 外部更新で編集中の入力や競合表示を失わないようにし、起動途中の失敗でも端末状態を復元。
- 長い日本語入力の末尾とカーソルを表示し、貼り付けをテキストとして処理。修飾キーによる誤操作も抑制。
- Markdown保存時に文字としての重要マーカー、先頭のバックスラッシュ、末尾の空白を保持。
- `toggle_task`/`toggle_important`/`toggle_multiple` でクロージャ外の配列アクセスによる潜在的パニック

## [0.1.0] - 2026-02-13

### 追加
- ターミナルTUIでのタスク管理
- CLIコマンド: `add`, `list`, `done`, `delete`, `clear`, `init`, `path`
- AI連携用 MCP サーバーモード（`tui-todo mcp`）
- ローカル優先ストレージ（`./.tui-todo/todos.md`、なければホーム配下）
