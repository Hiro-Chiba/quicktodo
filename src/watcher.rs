use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::mpsc::Sender;
use std::time::Duration;

use notify_debouncer_mini::{new_debouncer, DebouncedEvent, DebouncedEventKind};

pub enum WatcherEvent {
    FileChanged,
}

pub fn start_watcher(
    path: &Path,
    tx: Sender<WatcherEvent>,
) -> anyhow::Result<notify_debouncer_mini::Debouncer<notify::RecommendedWatcher>> {
    let mut debouncer = new_debouncer(
        Duration::from_millis(200),
        move |res: Result<Vec<DebouncedEvent>, notify::Error>| {
            if let Ok(events) = res {
                for event in events {
                    if event.kind == DebouncedEventKind::Any {
                        let _ = tx.send(WatcherEvent::FileChanged);
                    }
                }
            }
        },
    )?;

    if let Some(parent) = path.parent() {
        // ディレクトリが存在しない場合は作成
        if !parent.exists() {
            fs::create_dir_all(parent)?;
            #[cfg(unix)]
            fs::set_permissions(parent, fs::Permissions::from_mode(0o700))?;
        }
        debouncer
            .watcher()
            .watch(parent, notify::RecursiveMode::NonRecursive)?;
    }

    Ok(debouncer)
}
