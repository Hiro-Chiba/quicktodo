use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::mpsc::SyncSender;

use notify::{Event, EventKind, RecommendedWatcher, Watcher};

pub enum WatcherEvent {
    FileChanged,
}

pub fn start_watcher(
    path: &Path,
    tx: SyncSender<WatcherEvent>,
) -> anyhow::Result<RecommendedWatcher> {
    let watched_path = path.to_path_buf();
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
        if let Ok(event) = res {
            forward_event(event, &watched_path, &tx);
        }
    })?;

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
        watcher.watch(parent, notify::RecursiveMode::NonRecursive)?;
    }

    Ok(watcher)
}

fn forward_event(event: Event, path: &Path, tx: &SyncSender<WatcherEvent>) {
    if event.need_rescan()
        || (matches!(
            event.kind,
            EventKind::Any | EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
        ) && event.paths.iter().any(|changed| changed == path))
    {
        // One pending notification is enough. The TUI reloads the latest state.
        let _ = tx.try_send(WatcherEvent::FileChanged);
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
        let dir = std::env::temp_dir().join(format!(
            "quicktodo-watcher-{}-{}",
            std::process::id(),
            nanos
        ));
        std::fs::create_dir_all(&dir).expect("failed to create temp dir");
        dir
    }

    #[test]
    fn start_watcher_creates_parent_directory() {
        let base = unique_temp_dir();
        let path = base.join(".quicktodo").join("todos.md");
        assert!(!path.parent().expect("has parent").exists());

        let (tx, _rx) = mpsc::sync_channel(1);
        let _watcher = start_watcher(&path, tx).expect("watcher should start");

        assert!(path.parent().expect("has parent").exists());

        std::fs::remove_dir_all(&base).expect("failed to cleanup temp dir");
    }

    #[test]
    fn changes_coalesce_until_the_receiver_consumes_them() {
        let (tx, rx) = mpsc::sync_channel(1);
        for _ in 0..1_000 {
            forward_event(
                Event::new(EventKind::Any).add_path("a".into()),
                Path::new("a"),
                &tx,
            );
        }
        assert!(matches!(rx.try_recv(), Ok(WatcherEvent::FileChanged)));
        assert!(rx.try_recv().is_err());
        forward_event(
            Event::new(EventKind::Any).add_path("a".into()),
            Path::new("a"),
            &tx,
        );
        assert!(rx.try_recv().is_ok());
    }

    #[test]
    fn create_modify_remove_and_atomic_replacement_trigger_reload() {
        use notify::event::{CreateKind, ModifyKind, RemoveKind, RenameMode};

        let (tx, rx) = mpsc::sync_channel(1);
        for kind in [
            EventKind::Create(CreateKind::File),
            EventKind::Modify(ModifyKind::Any),
            EventKind::Remove(RemoveKind::File),
        ] {
            forward_event(Event::new(kind).add_path("a".into()), Path::new("a"), &tx);
            assert!(rx.try_recv().is_ok(), "{kind:?}");
        }
        // Atomic saves report both the temporary source and destination paths.
        let replacement = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::Both)))
            .add_path("temporary".into())
            .add_path("a".into());
        forward_event(replacement, Path::new("a"), &tx);
        assert!(rx.try_recv().is_ok());
    }

    #[test]
    fn unrelated_changes_and_reads_do_not_trigger_reload() {
        use notify::event::AccessKind;

        let (tx, rx) = mpsc::sync_channel(1);
        forward_event(
            Event::new(EventKind::Any).add_path("other".into()),
            Path::new("a"),
            &tx,
        );
        forward_event(
            Event::new(EventKind::Access(AccessKind::Read)).add_path("a".into()),
            Path::new("a"),
            &tx,
        );
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn dropped_backend_events_trigger_a_rescan_without_paths() {
        let (tx, rx) = mpsc::sync_channel(1);
        forward_event(
            Event::new(EventKind::Other).set_flag(notify::event::Flag::Rescan),
            Path::new("a"),
            &tx,
        );
        assert!(rx.try_recv().is_ok());
    }
}
