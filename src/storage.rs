use std::env;
use std::fs;
use std::io::{self, Read, Write};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::SystemTime;
#[cfg(test)]
use std::{cell::RefCell, thread_local};

use crate::todo::Todo;

static CACHED_STORAGE_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

const MAX_FILE_SIZE: u64 = 10 * 1024 * 1024; // 10MB

pub(crate) const STORAGE_DIR_NAME: &str = ".quicktodo";
pub(crate) const STORAGE_FILENAME: &str = "todos.md";

#[cfg(unix)]
pub(crate) const DIR_PERMISSIONS: u32 = 0o700;
#[cfg(unix)]
const FILE_PERMISSIONS: u32 = 0o600;

#[cfg(test)]
thread_local! {
    static TEST_STORAGE_PATH: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

#[cfg(test)]
pub(crate) fn set_test_storage_path(path: Option<PathBuf>) {
    TEST_STORAGE_PATH.with(|p| *p.borrow_mut() = path);
}

fn is_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_symlink())
}

fn symlink_error(path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("{} is a symbolic link, so it was not used", path.display()),
    )
}

/// A cloned project can contain a linked `.quicktodo` that would redirect
/// permission changes and writes outside it. The home directory belongs to the
/// user, so a link there is a deliberate choice and stays allowed.
fn check_local_dir(local_dir: &Path) -> io::Result<()> {
    let is_home = dirs::home_dir().is_some_and(|home| home.join(STORAGE_DIR_NAME) == local_dir);
    if is_symlink(local_dir) && !is_home {
        return Err(symlink_error(local_dir));
    }
    Ok(())
}

/// ストレージパスを解決（内部用）
fn resolve_storage_path() -> io::Result<PathBuf> {
    let local_dir = env::current_dir()?.join(STORAGE_DIR_NAME);

    check_local_dir(&local_dir)?;

    // ローカルディレクトリが存在すればローカルを使用
    if local_dir.exists() {
        return Ok(local_dir.join(STORAGE_FILENAME));
    }

    // グローバルにフォールバック
    let home = dirs::home_dir()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Home directory not found"))?;
    Ok(home.join(STORAGE_DIR_NAME).join(STORAGE_FILENAME))
}

/// ストレージパスを取得（ローカル優先、グローバルフォールバック）
///
/// 1. カレントディレクトリに `.quicktodo/` があればローカル
/// 2. なければ `~/.quicktodo/` をグローバルとして使用
pub(crate) fn get_storage_path() -> io::Result<PathBuf> {
    #[cfg(test)]
    if let Some(path) = TEST_STORAGE_PATH.with(|p| p.borrow().clone()) {
        return Ok(path);
    }

    let mut cached = CACHED_STORAGE_PATH
        .lock()
        .map_err(|_| io::Error::other("Storage path lock poisoned"))?;
    if let Some(path) = cached.as_ref() {
        return Ok(path.clone());
    }
    let path = resolve_storage_path()?;
    *cached = Some(path.clone());
    Ok(path)
}

/// カレントディレクトリに `.quicktodo/` を作成してローカルストレージを初期化する
pub(crate) fn init_local() -> io::Result<PathBuf> {
    let local_dir = env::current_dir()?.join(STORAGE_DIR_NAME);
    check_local_dir(&local_dir)?;
    fs::create_dir_all(&local_dir)?;
    #[cfg(unix)]
    fs::set_permissions(&local_dir, fs::Permissions::from_mode(DIR_PERMISSIONS))?;
    let path = local_dir.join(STORAGE_FILENAME);
    *CACHED_STORAGE_PATH
        .lock()
        .map_err(|_| io::Error::other("Storage path lock poisoned"))? = Some(path.clone());
    Ok(path)
}

/// ストレージファイルの最終更新時刻を取得する
pub(crate) fn get_modified_time() -> io::Result<Option<SystemTime>> {
    let path = get_storage_path()?;
    match fs::metadata(&path) {
        Ok(metadata) => Ok(Some(metadata.modified()?)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn check_conflict(mtime: &Option<SystemTime>) -> io::Result<()> {
    if get_modified_time()? != *mtime {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "File was modified by another process. Please reload and retry.",
        ));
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

/// ストレージからタスク一覧とタイムスタンプを読み込む
pub(crate) fn load_todos() -> io::Result<(Vec<Todo>, Option<SystemTime>)> {
    let path = get_storage_path()?;
    let file = match fs::File::open(&path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok((Vec::new(), None)),
        Err(e) => return Err(e),
    };
    let metadata = file.metadata()?;
    check_file_size(&metadata)?;
    let mut content = String::with_capacity(metadata.len() as usize);
    file.take(MAX_FILE_SIZE + 1).read_to_string(&mut content)?;
    if content.len() as u64 > MAX_FILE_SIZE {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "File too large"));
    }
    let todos = parse_markdown(&content);
    let mtime = Some(metadata.modified()?);
    Ok((todos, mtime))
}

/// ストレージディレクトリを作成し権限を設定
fn ensure_storage_dir(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
        #[cfg(unix)]
        fs::set_permissions(parent, fs::Permissions::from_mode(DIR_PERMISSIONS))?;
    }
    Ok(())
}

/// Keep this guard alive for the entire read, modify, and write transaction.
/// A separate file keeps the lock stable when the Markdown file is replaced.
pub(crate) struct StorageLock {
    _file: fs::File,
}

impl StorageLock {
    pub(crate) fn acquire() -> io::Result<Self> {
        let path = get_storage_path()?;
        ensure_storage_dir(&path)?;
        let mut options = fs::OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(FILE_PERMISSIONS);
        }
        let lock_path = path.with_extension("lock");
        if is_symlink(&lock_path) {
            return Err(symlink_error(&lock_path));
        }
        let file = options.open(lock_path)?;
        file.lock()?;
        Ok(Self { _file: file })
    }

    pub(crate) fn save(&self, todos: &[Todo]) -> io::Result<Option<SystemTime>> {
        let path = get_storage_path()?;
        let content = to_markdown(todos);
        if content.len() as u64 > MAX_FILE_SIZE {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "File too large"));
        }
        atomic_write(&path, &content)?;
        get_modified_time()
    }
}

fn atomic_write(path: &Path, content: &str) -> io::Result<()> {
    // Renaming would replace the link and leave its target stale. Following it
    // instead would let a cloned project redirect writes to any file.
    if is_symlink(path) {
        return Err(symlink_error(path));
    }
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let (tmp_path, mut file) = loop {
        let id = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let tmp_path = path.with_extension(format!("{}.{}.tmp", std::process::id(), id));
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(FILE_PERMISSIONS);
        }
        match options.open(&tmp_path) {
            Ok(file) => break (tmp_path, file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    };
    let result = (|| {
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp_path, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    result
}

pub(crate) fn save_todos(todos: &[Todo]) -> io::Result<Option<SystemTime>> {
    StorageLock::acquire()?.save(todos)
}

pub(crate) fn save_todos_if_unchanged(
    todos: &[Todo],
    mtime: &Option<SystemTime>,
) -> io::Result<Option<SystemTime>> {
    let lock = StorageLock::acquire()?;
    check_conflict(mtime)?;
    lock.save(todos)
}

fn parse_markdown(content: &str) -> Vec<Todo> {
    let mut todos = Vec::new();

    for line in content.lines() {
        // Markdown allows all three bullets, and a skipped line is lost on save.
        let Some(item) = line.trim_start().strip_prefix(['-', '*', '+']) else {
            continue;
        };
        let (rest, completed) = if let Some(r) = item
            .strip_prefix(" [x] ")
            .or_else(|| item.strip_prefix(" [X] "))
        {
            (r, true)
        } else if let Some(r) = item.strip_prefix(" [ ] ") {
            (r, false)
        } else {
            continue;
        };

        let (important, text) = parse_importance(rest);
        todos.push(Todo {
            text: replace_control_characters(
                if text.starts_with(r"\[!]") || text.starts_with(r"\\") {
                    &text[1..]
                } else {
                    text
                },
            ),
            completed,
            important,
        });
    }

    todos
}

/// The file can be edited elsewhere or arrive with a cloned project, so its
/// text must not reach the terminal as escape sequences.
fn replace_control_characters(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\t' => ' ',
            c if c.is_control() => char::REPLACEMENT_CHARACTER,
            c => c,
        })
        .collect()
}

fn parse_importance(text: &str) -> (bool, &str) {
    if let Some(rest) = text.strip_prefix("[!]") {
        (true, rest.strip_prefix(' ').unwrap_or(rest))
    } else {
        (false, text)
    }
}

fn to_markdown(todos: &[Todo]) -> String {
    let capacity = 9 + todos
        .iter()
        .map(|todo| {
            7 + todo.text.len()
                + usize::from(todo.important) * 4
                + usize::from(todo.text.starts_with("[!]") || todo.text.starts_with('\\'))
        })
        .sum::<usize>();
    let mut buf = String::with_capacity(capacity);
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
        if todo.text.starts_with("[!]") || todo.text.starts_with('\\') {
            buf.push('\\');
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
        static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);
        let id = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time before unix epoch")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "quicktodo-{}-{}-{}-{}",
            prefix,
            std::process::id(),
            nanos,
            id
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
    fn parallel_guards_with_same_prefix_keep_storage_independent() {
        let barrier = std::sync::Barrier::new(16);
        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..16)
                .map(|index| {
                    let barrier = &barrier;
                    scope.spawn(move || {
                        barrier.wait();
                        let guard = StorageGuard::new("same-prefix");
                        let path = get_storage_path().unwrap();
                        let text = format!("task {index}");
                        let saved = save_todos(&[Todo::new(text.clone())]);
                        barrier.wait();
                        let loaded = load_todos();
                        drop(guard);
                        saved.unwrap();
                        assert_eq!(loaded.unwrap().0[0].text, text);
                        path
                    })
                })
                .collect();
            let paths: std::collections::HashSet<_> = handles
                .into_iter()
                .map(|handle| handle.join().unwrap())
                .collect();
            assert_eq!(paths.len(), 16);
            assert!(paths.iter().all(|path| !path.exists()));
        });
    }

    #[test]
    fn markdown_roundtrip_preserves_literal_markers_and_whitespace() {
        for text in [
            "[!] literal",
            "[!]",
            r"\[!] literal",
            r"\\path",
            "  padded  ",
            "日本語",
        ] {
            for important in [false, true] {
                let original = Todo::test_full(text, false, important);
                let parsed = parse_markdown(&to_markdown(&[original]));
                assert_eq!(parsed.len(), 1);
                assert_eq!(parsed[0].text, text);
                assert_eq!(parsed[0].important, important);
            }
        }
    }

    #[test]
    fn conditional_save_rejects_creation_deletion_and_changed_timestamp() {
        let _guard = StorageGuard::new("conditional");
        let initial = vec![Todo::test("original")];
        let mtime = save_todos(&initial).unwrap();
        assert_eq!(
            save_todos_if_unchanged(&[], &None).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        let path = get_storage_path().unwrap();
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(SystemTime::UNIX_EPOCH)
            .unwrap();
        assert_eq!(
            save_todos_if_unchanged(&[], &mtime).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(load_todos().unwrap().0[0].text, "original");
        fs::remove_file(path).unwrap();
        assert_eq!(
            save_todos_if_unchanged(&initial, &mtime)
                .unwrap_err()
                .kind(),
            io::ErrorKind::AlreadyExists
        );
    }

    #[test]
    fn simultaneous_first_saves_have_only_one_winner() {
        let _guard = StorageGuard::new("first-save");
        let path = get_storage_path().unwrap();
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(8));
        let handles: Vec<_> = (0..8)
            .map(|i| {
                let path = path.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    set_test_storage_path(Some(path));
                    barrier.wait();
                    save_todos_if_unchanged(&[Todo::new(i.to_string())], &None).is_ok()
                })
            })
            .collect();
        let successes = handles
            .into_iter()
            .filter_map(|handle| handle.join().unwrap().then_some(()))
            .count();
        assert_eq!(successes, 1);
        assert_eq!(load_todos().unwrap().0.len(), 1);
    }

    #[test]
    fn failed_atomic_replace_cleans_up_temporary_file() {
        let _guard = StorageGuard::new("replace-failure");
        let path = get_storage_path().unwrap();
        fs::create_dir(&path).unwrap();
        assert!(save_todos(&[Todo::test("task")]).is_err());
        assert!(path.is_dir());
        assert!(fs::read_dir(path.parent().unwrap()).unwrap().all(|entry| {
            entry
                .unwrap()
                .path()
                .extension()
                .is_none_or(|ext| ext != "tmp")
        }));
    }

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
    fn parse_markdown_accepts_every_bullet_style() {
        let todos = parse_markdown("* [ ] star\n+ [x] plus\n- [X] dash\n*[ ] prose\n");
        let read: Vec<_> = todos
            .iter()
            .map(|todo| (todo.text.as_str(), todo.completed))
            .collect();
        assert_eq!(read, [("star", false), ("plus", true), ("dash", true)]);
    }

    #[test]
    fn parse_markdown_neutralizes_terminal_escapes() {
        let todos = parse_markdown("- [ ] \u{1b}[31mred\u{7}\tend\n");
        assert_eq!(todos[0].text, "\u{fffd}[31mred\u{fffd} end");
    }

    #[cfg(unix)]
    #[test]
    fn save_refuses_symbolic_links_and_keeps_their_target() {
        let guard = StorageGuard::new("symlink");
        let target = guard.dir.join("real.md");
        fs::write(&target, "- [ ] original\n").unwrap();
        let link = get_storage_path().unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();

        let error = save_todos(&[Todo::test("new")]).unwrap_err();

        assert!(error.to_string().contains("symbolic link"));
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(fs::read_to_string(&target).unwrap(), "- [ ] original\n");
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
    fn load_todos_rejects_oversized_file() {
        let guard = StorageGuard::new("storage-oversize");
        let path = get_storage_path().expect("path");
        // MAX_FILE_SIZE + 1 バイトのファイルを作成
        fs::File::create(&path)
            .unwrap()
            .set_len(MAX_FILE_SIZE + 1)
            .unwrap();
        let result = load_todos().map(|(todos, _)| todos);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        drop(guard);
    }
}
