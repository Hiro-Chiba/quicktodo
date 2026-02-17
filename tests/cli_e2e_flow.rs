mod common;

use common::{run_ok, unique_temp_dir};

#[test]
fn cli_e2e_basic_flow() {
    let dir = unique_temp_dir("tui-todo-e2e");

    run_ok(&dir, &["init"]);

    run_ok(&dir, &["add", "task one"]);
    run_ok(&dir, &["add", "task two"]);

    let list_before = run_ok(&dir, &["list"]);
    assert!(list_before.contains("1: [ ] task one"));
    assert!(list_before.contains("2: [ ] task two"));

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
