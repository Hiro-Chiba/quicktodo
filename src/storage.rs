use std::env;
use std::fs;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::SystemTime;
#[cfg(test)]
use std::{cell::RefCell, thread_local};

use crate::todo::Todo;

const MAX_FILE_SIZE: u64 = 10 * 1024 * 1024; // 10MB

pub(crate) const STORAGE_DIR_NAME: &str = ".tui-todo";
pub(crate) const STORAGE_FILENAME: &str = "todos.md";

#[cfg(unix)]
pub(crate) const DIR_PERMISSIONS: u32 = 0o700;
#[cfg(unix)]
const FILE_PERMISSIONS: u32 = 0o600;

/// キャッシュされたストレージパス（プロセス起動時に1回だけ解決）
static CACHED_STORAGE_PATH: OnceLock<Result<PathBuf, String>> = OnceLock::new();

#[cfg(test)]
thread_local! {
    static TEST_STORAGE_PATH: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

#[cfg(test)]
pub(crate) fn set_test_storage_path(path: Option<PathBuf>) {
    TEST_STORAGE_PATH.with(|p| *p.borrow_mut() = path);
}

/// ストレージパスを解決（内部用）
fn resolve_storage_path() -> io::Result<PathBuf> {
    let local_dir = env::current_dir()?.join(STORAGE_DIR_NAME);

    // ローカルディレクトリが存在すればローカルを使用
    if local_dir.exists() {
        return Ok(local_dir.join(STORAGE_FILENAME));
    }

    // グローバルにフォールバック
    let home = dirs::home_dir()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Home directory not found"))?;
    Ok(home.join(STORAGE_DIR_NAME).join(STORAGE_FILENAME))
}

/// ストレージパスを取得（キャッシュ付き、ローカル優先、グローバルフォールバック）
///
/// 1. カレントディレクトリに `.tui-todo/` があればローカル
/// 2. なければ `~/.tui-todo/` をグローバルとして使用
pub(crate) fn get_storage_path() -> io::Result<PathBuf> {
    #[cfg(test)]
    if let Some(path) = TEST_STORAGE_PATH.with(|p| p.borrow().clone()) {
        return Ok(path);
    }

    // OnceLock でキャッシュ：初回のみ resolve_storage_path() を呼び出す
    let result = CACHED_STORAGE_PATH.get_or_init(|| {
        resolve_storage_path().map_err(|e| e.to_string())
    });
    match result {
        Ok(path) => Ok(path.clone()),
        Err(msg) => Err(io::Error::new(io::ErrorKind::NotFound, msg.as_str())),
    }
}

/// カレントディレクトリに `.tui-todo/` を作成してローカルストレージを初期化する
pub(crate) fn init_local() -> io::Result<PathBuf> {
    let local_dir = env::current_dir()?.join(STORAGE_DIR_NAME);
    fs::create_dir_all(&local_dir)?;
    #[cfg(unix)]
    fs::set_permissions(&local_dir, fs::Permissions::from_mode(DIR_PERMISSIONS))?;
    Ok(local_dir.join(STORAGE_FILENAME))
}

/// ストレージファイルの最終更新時刻を取得する
pub(crate) fn get_modified_time() -> io::Result<Option<SystemTime>> {
    let path = get_storage_path()?;
    Ok(fs::metadata(&path).ok().and_then(|m| m.modified().ok()))
}

/// 競合チェック：load時のmtimeと現在のmtimeを比較
pub(crate) fn check_conflict(mtime: &Option<SystemTime>) -> io::Result<()> {
    if let Some(last_mtime) = mtime {
        if let Ok(Some(current_mtime)) = get_modified_time() {
            if current_mtime > *last_mtime {
                return Err(io::Error::other(
                    "File was modified by another process. Please retry.",
                ));
            }
        }
    }
    Ok(())
}

fn check_file_size(metadata: &fs::Metadata) -> io::Result<()> {
    if metadata.len() > MAX_FILE_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "File too large ({} bytes, max {} bytes)",
                metadata.len(),
                MAX_FILE_SIZE
            ),
        ));
    }
    Ok(())
}

/// ストレージからタスク一覧を読み込む
pub(crate) fn load_todos() -> io::Result<Vec<Todo>> {
    let path = get_storage_path()?;
    let metadata = match fs::metadata(&path) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    check_file_size(&metadata)?;
    let content = fs::read_to_string(&path)?;
    Ok(parse_markdown(&content))
}

/// todosとタイムスタンプを単一パス解決で取得
pub(crate) fn load_todos_with_timestamp() -> io::Result<(Vec<Todo>, Option<SystemTime>)> {
    let path = get_storage_path()?;
    let metadata = match fs::metadata(&path) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok((Vec::new(), None)),
        Err(e) => return Err(e),
    };
    check_file_size(&metadata)?;
    let content = fs::read_to_string(&path)?;
    let todos = parse_markdown(&content);
    let mtime = metadata.modified().ok();
    Ok((todos, mtime))
}

/// ストレージディレクトリを作成し権限を設定
fn ensure_storage_dir(path: &std::path::Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
        #[cfg(unix)]
        fs::set_permissions(parent, fs::Permissions::from_mode(DIR_PERMISSIONS))?;
    }
    Ok(())
}

/// 一時ファイル経由のアトミック書込（POSIX rename）
fn atomic_write(path: &std::path::Path, content: &str) -> io::Result<()> {
    let tmp_path = path.with_extension("tmp");
    fs::write(&tmp_path, content)?;
    #[cfg(unix)]
    if let Err(e) = fs::set_permissions(&tmp_path, fs::Permissions::from_mode(FILE_PERMISSIONS)) {
        let _ = fs::remove_file(&tmp_path);
        return Err(e);
    }
    if let Err(e) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(e);
    }
    Ok(())
}

/// タスク一覧をストレージに保存する（アトミック書込）
pub(crate) fn save_todos(todos: &[Todo]) -> io::Result<()> {
    let path = get_storage_path()?;
    ensure_storage_dir(&path)?;
    let content = to_markdown(todos);
    atomic_write(&path, &content)?;
    Ok(())
}

/// 保存してタイムスタンプを単一パス解決で返す
pub(crate) fn save_todos_with_timestamp(todos: &[Todo]) -> io::Result<Option<SystemTime>> {
    let path = get_storage_path()?;
    ensure_storage_dir(&path)?;
    let content = to_markdown(todos);
    atomic_write(&path, &content)?;
    let mtime = fs::metadata(&path).ok().and_then(|m| m.modified().ok());
    Ok(mtime)
}

fn parse_markdown(content: &str) -> Vec<Todo> {
    // 行数から概算容量を確保（ヘッダ・空行を除くためやや少なめ）
    let estimated = content.lines().count().saturating_sub(2);
    let mut todos = Vec::with_capacity(estimated);

    for line in content.lines() {
        let trimmed = line.trim();

        if let Some(rest) = trimmed
            .strip_prefix("- [x] ")
            .or_else(|| trimmed.strip_prefix("- [X] "))
        {
            let (important, text) = parse_importance(rest);
            todos.push(Todo {
                text: text.to_string(),
                completed: true,
                important,
            });
        } else if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
            let (important, text) = parse_importance(rest);
            todos.push(Todo {
                text: text.to_string(),
                completed: false,
                important,
            });
        }
    }

    todos
}

fn parse_importance(text: &str) -> (bool, &str) {
    if let Some(stripped) = text.strip_prefix("[!] ") {
        (true, stripped)
    } else if let Some(stripped) = text.strip_prefix("[!]") {
        (true, stripped.trim_start())
    } else {
        (false, text)
    }
}

fn to_markdown(todos: &[Todo]) -> String {
    // "# Todos\n\n" (9) + 各行の概算(20バイト) + 末尾改行
    let mut buf = String::with_capacity(9 + todos.len() * 20 + 1);
    buf.push_str("# Todos\n\n");

    for todo in todos {
        buf.push_str("- ");
        if todo.completed {
            buf.push_str("[x] ");
        } else {
            buf.push_str("[ ] ");
        }
        if todo.important {
            buf.push_str("[!] ");
        }
        buf.push_str(&todo.text);
        buf.push('\n');
    }

    buf
}

#[cfg(test)]
pub(crate) struct StorageGuard {
    dir: std::path::PathBuf,
}

#[cfg(test)]
impl StorageGuard {
    pub(crate) fn new(prefix: &str) -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time before unix epoch")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "tui-todo-{}-{}-{}",
            prefix,
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).expect("failed to create temp dir");
        let path = dir.join(STORAGE_FILENAME);
        set_test_storage_path(Some(path));
        Self { dir }
    }
}

#[cfg(test)]
impl Drop for StorageGuard {
    fn drop(&mut self) {
        set_test_storage_path(None);
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_markdown_reads_checkboxes_only() {
        let content = "\
# Todos

- [ ] write docs
- [x] release prep
not-a-task line
- [X] uppercase done
";

        let todos = parse_markdown(content);

        assert_eq!(todos.len(), 3);
        assert_eq!(todos[0].text, "write docs");
        assert!(!todos[0].completed);
        assert!(!todos[0].important);
        assert_eq!(todos[1].text, "release prep");
        assert!(todos[1].completed);
        assert!(!todos[1].important);
        assert_eq!(todos[2].text, "uppercase done");
        assert!(todos[2].completed);
        assert!(!todos[2].important);
    }

    #[test]
    fn parse_markdown_reads_importance_marker() {
        let content = "\
# Todos

- [ ] [!] urgent bug
- [x] [!] shipped hotfix
- [ ] normal task
";

        let todos = parse_markdown(content);

        assert_eq!(todos.len(), 3);
        assert_eq!(todos[0].text, "urgent bug");
        assert!(!todos[0].completed);
        assert!(todos[0].important);
        assert_eq!(todos[1].text, "shipped hotfix");
        assert!(todos[1].completed);
        assert!(todos[1].important);
        assert_eq!(todos[2].text, "normal task");
        assert!(!todos[2].important);
    }

    #[test]
    fn markdown_roundtrip_preserves_order_and_state() {
        let original = vec![
            Todo {
                text: "task one".to_string(),
                completed: false,
                important: false,
            },
            Todo {
                text: "task two".to_string(),
                completed: true,
                important: true,
            },
        ];

        let markdown = to_markdown(&original);
        let parsed = parse_markdown(&markdown);

        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].text, "task one");
        assert!(!parsed[0].completed);
        assert!(!parsed[0].important);
        assert_eq!(parsed[1].text, "task two");
        assert!(parsed[1].completed);
        assert!(parsed[1].important);
    }

    #[test]
    #[ignore] // 10MB+ ファイルを生成するため通常テストでは除外
    fn load_todos_rejects_oversized_file() {
        let guard = StorageGuard::new("storage-oversize");
        let path = get_storage_path().expect("path");
        // MAX_FILE_SIZE + 1 バイトのファイルを作成
        let content = "x".repeat((MAX_FILE_SIZE as usize) + 1);
        fs::write(&path, &content).expect("write");
        let result = load_todos();
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        drop(guard);
    }
}
