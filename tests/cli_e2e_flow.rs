mod common;

use common::{run_ok, unique_temp_dir};

#[test]
fn cli_e2e_basic_flow() {
    let dir = unique_temp_dir("quicktodo-e2e");

    run_ok(&dir, &["init"]);

    run_ok(&dir, &["add", "task one"]);
    run_ok(&dir, &["add", "task two"]);

    let list_before = run_ok(&dir, &["list"]);
    assert!(list_before.contains("1: [ ] task one"));
    assert!(list_before.contains("2: [ ] task two"));

    run_ok(&dir, &["done", "1"]);
    run_ok(&dir, &["done", "1"]);
    let list_after_done = run_ok(&dir, &["list"]);
    assert!(list_after_done.contains("1: [x] task one"));

    run_ok(&dir, &["delete", "2"]);
    let list_after_delete = run_ok(&dir, &["list"]);
    assert!(list_after_delete.contains("1: [x] task one"));
    assert!(!list_after_delete.contains("task two"));

    run_ok(&dir, &["clear", "-f"]);
    let list_after_clear = run_ok(&dir, &["list"]);
    assert!(list_after_clear.contains("No tasks."));

    std::fs::remove_dir_all(&dir).expect("failed to cleanup temp dir");
}

#[test]
fn parallel_adds_preserve_every_successful_write() {
    use std::process::{Command, Stdio};
    let dir = unique_temp_dir("quicktodo-parallel");
    run_ok(&dir, &["init"]);
    let children: Vec<_> = (0..24)
        .map(|i| {
            Command::new(env!("CARGO_BIN_EXE_quicktodo"))
                .args(["add", &format!("task-{i}")])
                .current_dir(&dir)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    for child in children {
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let list = run_ok(&dir, &["list"]);
    assert_eq!(list.lines().count(), 24);
    for i in 0..24 {
        assert_eq!(
            list.lines()
                .filter(|line| line.ends_with(&format!(" task-{i}")))
                .count(),
            1
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn list_exits_cleanly_when_the_reader_closes_the_pipe() {
    use std::process::{Command, Stdio};
    let dir = unique_temp_dir("quicktodo-pipe");
    run_ok(&dir, &["init"]);
    // Larger than any pipe buffer, so writing must notice the closed reader.
    let line = format!("- [ ] {}\n", "x".repeat(900));
    std::fs::write(dir.join(".quicktodo/todos.md"), line.repeat(1000)).unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_quicktodo"))
        .arg("list")
        .current_dir(&dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();

    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    std::fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn links_in_a_cloned_project_cannot_reach_outside_it() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    use std::process::Command;
    let root = unique_temp_dir("quicktodo-links");
    let (outside, home) = (root.join("outside"), root.join("home"));
    let (linked_dir, linked_lock) = (root.join("linked-dir"), root.join("linked-lock"));
    for dir in [
        &outside,
        &home,
        &linked_dir,
        &linked_lock.join(".quicktodo"),
    ] {
        std::fs::create_dir_all(dir).unwrap();
    }
    std::fs::set_permissions(&outside, PermissionsExt::from_mode(0o755)).unwrap();
    symlink(&outside, linked_dir.join(".quicktodo")).unwrap();
    symlink(
        outside.join("created"),
        linked_lock.join(".quicktodo/todos.lock"),
    )
    .unwrap();
    let run = |cwd: &std::path::Path, args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_quicktodo"))
            .args(args)
            .current_dir(cwd)
            .env("HOME", &home)
            .output()
            .unwrap()
    };

    for (cwd, args) in [
        (&linked_dir, &["add", "x"][..]),
        (&linked_dir, &["init"][..]),
        (&linked_lock, &["add", "x"][..]),
    ] {
        let output = run(cwd, args);
        assert!(!output.status.success(), "{args:?} in {cwd:?}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("symbolic link"));
    }
    assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
    let mode = std::fs::metadata(&outside).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o755);

    // The user's own link in the home directory keeps working.
    symlink(&outside, home.join(".quicktodo")).unwrap();
    assert!(run(&root, &["add", "x"]).status.success());
    assert!(outside.join("todos.md").exists());
    std::fs::remove_dir_all(root).unwrap();
}
