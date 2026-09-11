use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::mpsc::Sender;
use std::time::Duration;

use notify_debouncer_mini::{new_debouncer, DebouncedEvent, DebouncedEventKind};

const DEBOUNCE_MS: u64 = 200;

pub enum WatcherEvent {
    FileChanged,
}

pub fn start_watcher(
    path: &Path,
    tx: Sender<WatcherEvent>,
) -> anyhow::Result<notify_debouncer_mini::Debouncer<notify::RecommendedWatcher>> {
    let watched_path = path.to_path_buf();
    let mut debouncer = new_debouncer(
        Duration::from_millis(DEBOUNCE_MS),
        move |res: Result<Vec<DebouncedEvent>, notify::Error>| {
            if let Ok(events) = res {
                forward_events(events, &watched_path, &tx);
            }
        },
    )?;

    if let Some(parent) = path.parent() {
        // ディレクトリが存在しない場合は作成
        if !parent.exists() {
            fs::create_dir_all(parent)?;
            #[cfg(unix)]
            fs::set_permissions(
                parent,
                fs::Permissions::from_mode(crate::storage::DIR_PERMISSIONS),
            )?;
        }
        debouncer
            .watcher()
            .watch(parent, notify::RecursiveMode::NonRecursive)?;
    }

    Ok(debouncer)
}

fn forward_events(events: Vec<DebouncedEvent>, path: &Path, tx: &Sender<WatcherEvent>) {
    if events.iter().any(|event| {
        event.path == path
            && matches!(
                event.kind,
                DebouncedEventKind::Any | DebouncedEventKind::AnyContinuous
            )
    }) {
        let _ = tx.send(WatcherEvent::FileChanged);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::mpsc;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time before unix epoch")
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("tui-todo-watcher-{}-{}", std::process::id(), nanos));
        std::fs::create_dir_all(&dir).expect("failed to create temp dir");
        dir
    }

    #[test]
    fn start_watcher_creates_parent_directory() {
        let base = unique_temp_dir();
        let path = base.join(".tui-todo").join("todos.md");
        assert!(!path.parent().expect("has parent").exists());

        let (tx, _rx) = mpsc::channel();
        let _debouncer = start_watcher(&path, tx).expect("watcher should start");

        assert!(path.parent().expect("has parent").exists());

        std::fs::remove_dir_all(&base).expect("failed to cleanup temp dir");
    }

    #[test]
    fn forward_events_filters_unrelated_paths_and_coalesces_changes() {
        let (tx, rx) = mpsc::channel();
        let events = vec![
            DebouncedEvent {
                path: PathBuf::from("a"),
                kind: DebouncedEventKind::Any,
            },
            DebouncedEvent {
                path: PathBuf::from("a"),
                kind: DebouncedEventKind::AnyContinuous,
            },
        ];

        forward_events(events, Path::new("a"), &tx);

        let first = rx.recv().expect("first event");
        assert!(rx.try_recv().is_err());
        assert!(matches!(first, WatcherEvent::FileChanged));
        forward_events(
            vec![DebouncedEvent {
                path: PathBuf::from("other"),
                kind: DebouncedEventKind::Any,
            }],
            Path::new("a"),
            &tx,
        );
        assert!(rx.try_recv().is_err());
    }
}
