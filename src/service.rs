use std::collections::HashSet;

use crate::storage;
use crate::todo::{Todo, MAX_TEXT_LENGTH, MAX_TODOS};

/// Shared by the CLI, which converts it into `anyhow::Error`, and the MCP
/// server, which reads the message from `.0`.
#[derive(Debug)]
pub struct ServiceError(pub String);

impl std::fmt::Display for ServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ServiceError {}

impl From<std::io::Error> for ServiceError {
    fn from(e: std::io::Error) -> Self {
        ServiceError(e.to_string())
    }
}

/// Holds the lock for the whole load, change, and save.
pub fn load_modify_save<T>(
    mutate: impl FnOnce(&mut Vec<Todo>) -> Result<T, ServiceError>,
) -> Result<(Vec<Todo>, T), ServiceError> {
    load_modify_save_if_changed(|todos| mutate(todos).map(|value| (value, true)))
}

fn load_modify_save_if_changed<T>(
    mutate: impl FnOnce(&mut Vec<Todo>) -> Result<(T, bool), ServiceError>,
) -> Result<(Vec<Todo>, T), ServiceError> {
    let lock = storage::StorageLock::acquire()?;
    let (mut todos, _) = storage::load_todos()?;
    let (value, changed) = mutate(&mut todos)?;
    if changed {
        lock.save(&todos)?;
    }
    Ok((todos, value))
}

pub(crate) fn validate_text(text: &str) -> Result<(), ServiceError> {
    if text.trim().is_empty() {
        return Err(ServiceError("Text must not be empty".to_string()));
    }
    if text.chars().any(|c| c.is_control() && c != ' ') {
        return Err(ServiceError(
            "Text must not contain control characters".to_string(),
        ));
    }
    let char_count = text.chars().count();
    if char_count > MAX_TEXT_LENGTH {
        return Err(ServiceError(format!(
            "Text too long ({} chars, max {})",
            char_count, MAX_TEXT_LENGTH
        )));
    }
    Ok(())
}

fn validate_task_number(number: usize, total: usize) -> Result<usize, ServiceError> {
    if number == 0 {
        return Err(ServiceError("Task number must be >= 1".to_string()));
    }
    let index = number - 1;
    if index >= total {
        return Err(ServiceError(format!(
            "Task {} not found (total: {})",
            number, total
        )));
    }
    Ok(index)
}

pub fn validate_task_numbers(numbers: &[usize], total: usize) -> Result<(), ServiceError> {
    let mut seen = HashSet::with_capacity(numbers.len());
    for &number in numbers {
        validate_task_number(number, total)?;
        if !seen.insert(number) {
            return Err(ServiceError(format!("Duplicate task number: {}", number)));
        }
    }
    Ok(())
}

pub fn add_task(text: &str) -> Result<(), ServiceError> {
    validate_text(text)?;
    load_modify_save(|todos| {
        if todos.len() >= MAX_TODOS {
            return Err(ServiceError(format!(
                "Too many tasks ({}, max {})",
                todos.len(),
                MAX_TODOS
            )));
        }
        todos.push(Todo::new(text.to_string()));
        Ok(())
    })?;
    Ok(())
}

/// Returns the text and the new completed state.
pub fn toggle_task(number: usize) -> Result<(String, bool), ServiceError> {
    let (_, result) = load_modify_save(|todos| {
        let index = validate_task_number(number, todos.len())?;
        todos[index].completed = !todos[index].completed;
        Ok((todos[index].text.clone(), todos[index].completed))
    })?;
    Ok(result)
}

/// Returns the deleted text.
pub fn delete_task(number: usize) -> Result<String, ServiceError> {
    let (_, removed_text) = load_modify_save(|todos| {
        let index = validate_task_number(number, todos.len())?;
        let removed = todos.remove(index);
        Ok(removed.text)
    })?;

    Ok(removed_text)
}

/// Returns how many tasks were deleted.
pub fn clear_tasks() -> Result<usize, ServiceError> {
    let (_, count) = load_modify_save_if_changed(|todos| {
        let count = todos.len();
        todos.clear();
        Ok((count, count > 0))
    })?;
    Ok(count)
}

pub fn clear_tasks_if_unchanged(
    mtime: &Option<std::time::SystemTime>,
) -> Result<usize, ServiceError> {
    let lock = storage::StorageLock::acquire()?;
    let (todos, current) = storage::load_todos()?;
    if current != *mtime {
        return Err(ServiceError(
            "File was modified by another process. Please retry.".into(),
        ));
    }
    let count = todos.len();
    if count > 0 {
        lock.save(&[])?;
    }
    Ok(count)
}

pub fn complete_task(number: usize) -> Result<(String, bool), ServiceError> {
    let (_, result) = load_modify_save_if_changed(|todos| {
        let index = validate_task_number(number, todos.len())?;
        let changed = !todos[index].completed;
        todos[index].completed = true;
        Ok(((todos[index].text.clone(), true), changed))
    })?;
    Ok(result)
}

/// Returns the previous text.
pub fn edit_task(number: usize, new_text: &str) -> Result<String, ServiceError> {
    validate_text(new_text)?;

    let (_, old_text) = load_modify_save_if_changed(|todos| {
        let index = validate_task_number(number, todos.len())?;
        if todos[index].text == new_text {
            return Ok((todos[index].text.clone(), false));
        }
        let old = std::mem::replace(&mut todos[index].text, new_text.to_string());
        Ok((old, true))
    })?;

    Ok(old_text)
}

/// Returns the text and the new important state.
pub fn toggle_important(number: usize) -> Result<(String, bool), ServiceError> {
    let (_, result) = load_modify_save(|todos| {
        let index = validate_task_number(number, todos.len())?;
        todos[index].important = !todos[index].important;
        Ok((todos[index].text.clone(), todos[index].important))
    })?;
    Ok(result)
}

/// Returns how many tasks were deleted. One invalid number changes nothing.
pub fn delete_multiple(numbers: &[usize]) -> Result<usize, ServiceError> {
    if numbers.is_empty() {
        return Ok(0);
    }

    let count = numbers.len();
    load_modify_save(|todos| {
        validate_task_numbers(numbers, todos.len())?;

        let remove_set: HashSet<usize> = numbers.iter().map(|n| n - 1).collect();
        let mut i = 0;
        todos.retain(|_| {
            let keep = !remove_set.contains(&i);
            i += 1;
            keep
        });
        Ok(())
    })?;

    Ok(count)
}

/// Returns each text and new state. One invalid number changes nothing.
pub fn toggle_multiple(numbers: &[usize]) -> Result<Vec<(String, bool)>, ServiceError> {
    if numbers.is_empty() {
        return Ok(Vec::new());
    }

    let (_, results) = load_modify_save(|todos| {
        validate_task_numbers(numbers, todos.len())?;
        let mut results = Vec::with_capacity(numbers.len());
        for number in numbers {
            let index = *number - 1;
            todos[index].completed = !todos[index].completed;
            results.push((todos[index].text.clone(), todos[index].completed));
        }
        Ok(results)
    })?;
    Ok(results)
}

/// Puts the given pending tasks first, then other pending tasks, then completed ones.
pub fn apply_priority_order(ordered_numbers: &[usize]) -> Result<usize, ServiceError> {
    let (_, applied) = load_modify_save(|todos| {
        validate_task_numbers(ordered_numbers, todos.len())?;
        let mut remaining: Vec<_> = todos.drain(..).map(Some).collect();

        for &number in ordered_numbers {
            let todo = &mut remaining[number - 1];
            if todo.as_ref().is_some_and(|todo| !todo.completed) {
                todos.push(todo.take().unwrap());
            }
        }
        let applied = todos.len();

        // Keep unselected incomplete tasks in order, followed by completed tasks.
        for todo in &mut remaining {
            if todo.as_ref().is_some_and(|todo| !todo.completed) {
                todos.push(todo.take().unwrap());
            }
        }
        todos.extend(remaining.into_iter().flatten());
        Ok(applied)
    })?;

    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::*;
    use storage::StorageGuard;

    #[test]
    fn concurrent_adds_preserve_every_task() {
        let _guard = StorageGuard::new("concurrent-adds");
        let path = storage::get_storage_path().unwrap();
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(8));
        let handles: Vec<_> = (0..8)
            .map(|thread| {
                let path = path.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    storage::set_test_storage_path(Some(path));
                    barrier.wait();
                    for task in 0..10 {
                        add_task(&format!("{thread}-{task}")).unwrap();
                    }
                })
            })
            .collect();
        for handle in handles {
            handle.join().unwrap();
        }
        let todos = storage::load_todos().unwrap().0;
        assert_eq!(todos.len(), 80);
        assert_eq!(
            todos
                .into_iter()
                .map(|todo| todo.text)
                .collect::<HashSet<_>>()
                .len(),
            80
        );
    }

    #[test]
    fn complete_is_idempotent() {
        let _guard = StorageGuard::new("complete");
        add_task("task").unwrap();
        complete_task(1).unwrap();
        let path = storage::get_storage_path().unwrap();
        std::fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(std::time::SystemTime::UNIX_EPOCH)
            .unwrap();
        complete_task(1).unwrap();
        let (todos, mtime) = storage::load_todos().unwrap();
        assert!(todos[0].completed);
        assert_eq!(mtime, Some(std::time::SystemTime::UNIX_EPOCH));
    }

    #[test]
    fn unchanged_edit_and_empty_clear_preserve_file() {
        let _guard = StorageGuard::new("no-op");
        assert_eq!(clear_tasks().unwrap(), 0);
        let path = storage::get_storage_path().unwrap();
        assert!(!path.exists());

        add_task("original").unwrap();
        for empty in [false, true] {
            if empty {
                assert_eq!(clear_tasks().unwrap(), 1);
            }
            std::fs::File::options()
                .write(true)
                .open(&path)
                .unwrap()
                .set_modified(std::time::SystemTime::UNIX_EPOCH)
                .unwrap();
            if empty {
                assert_eq!(clear_tasks().unwrap(), 0);
            } else {
                assert_eq!(edit_task(1, "original").unwrap(), "original");
            }
            assert_eq!(
                storage::get_modified_time().unwrap(),
                Some(std::time::SystemTime::UNIX_EPOCH)
            );
        }
    }

    #[test]
    fn priority_order_preserves_unselected_and_completed_order() {
        let _guard = StorageGuard::new("priority-order");
        storage::save_todos(&[
            Todo::test("a"),
            Todo::test_full("b", true, false),
            Todo::test("c"),
            Todo::test_full("d", true, false),
            Todo::test("e"),
        ])
        .unwrap();
        assert_eq!(apply_priority_order(&[4, 5, 3]).unwrap(), 2);
        let todos = storage::load_todos().unwrap().0;
        assert_eq!(
            todos
                .iter()
                .map(|todo| todo.text.as_str())
                .collect::<Vec<_>>(),
            ["e", "c", "a", "b", "d"]
        );
        assert_eq!(apply_priority_order(&[]).unwrap(), 0);
        assert_eq!(storage::load_todos().unwrap().0[0].text, "e");
    }

    #[test]
    fn rejected_mutation_preserves_original_file() {
        let _guard = StorageGuard::new("rollback");
        add_task("original").unwrap();
        let path = storage::get_storage_path().unwrap();
        let before = std::fs::read(&path).unwrap();
        let result: Result<_, ServiceError> = load_modify_save(|todos| {
            todos.clear();
            Err::<(), _>(ServiceError("abort".into()))
        });
        assert!(result.is_err());
        assert_eq!(std::fs::read(path).unwrap(), before);
    }

    #[test]
    fn add_task_validates_text_length() {
        let _guard = StorageGuard::new("svc-add");
        let long_text = "x".repeat(MAX_TEXT_LENGTH + 1);
        let result = add_task(&long_text);
        assert!(result.is_err());
        assert!(result.unwrap_err().0.contains("too long"));
    }

    #[test]
    fn add_task_succeeds() {
        let _guard = StorageGuard::new("svc-add-ok");
        add_task("hello").expect("should succeed");
        let todos = storage::load_todos().map(|(t, _)| t).expect("load");
        assert_eq!(todos.len(), 1);
        assert_eq!(todos[0].text, "hello");
    }

    #[test]
    fn edit_task_validates_text_length() {
        let _guard = StorageGuard::new("svc-edit");
        add_task("original").expect("add");
        let long_text = "x".repeat(MAX_TEXT_LENGTH + 1);
        let result = edit_task(1, &long_text);
        assert!(result.is_err());
        assert!(result.unwrap_err().0.contains("too long"));
    }

    #[test]
    fn toggle_task_works() {
        let _guard = StorageGuard::new("svc-toggle");
        add_task("task").expect("add");
        let (text, completed) = toggle_task(1).expect("toggle");
        assert_eq!(text, "task");
        assert!(completed);
    }

    #[test]
    fn delete_task_works() {
        let _guard = StorageGuard::new("svc-delete");
        add_task("task").expect("add");
        let text = delete_task(1).expect("delete");
        assert_eq!(text, "task");
        let todos = storage::load_todos().map(|(t, _)| t).expect("load");
        assert!(todos.is_empty());
    }

    #[test]
    fn clear_tasks_works() {
        let _guard = StorageGuard::new("svc-clear");
        add_task("a").expect("add");
        add_task("b").expect("add");
        let count = clear_tasks().expect("clear");
        assert_eq!(count, 2);
        let todos = storage::load_todos().map(|(t, _)| t).expect("load");
        assert!(todos.is_empty());
    }

    #[test]
    fn toggle_important_works() {
        let _guard = StorageGuard::new("svc-imp");
        add_task("task").expect("add");
        let (text, important) = toggle_important(1).expect("toggle");
        assert_eq!(text, "task");
        assert!(important);
    }

    #[test]
    fn delete_multiple_works() {
        let _guard = StorageGuard::new("svc-delmulti");
        add_task("a").expect("add");
        add_task("b").expect("add");
        add_task("c").expect("add");
        let count = delete_multiple(&[1, 3]).expect("delete_multiple");
        assert_eq!(count, 2);
        let todos = storage::load_todos().map(|(t, _)| t).expect("load");
        assert_eq!(todos.len(), 1);
        assert_eq!(todos[0].text, "b");
    }

    #[test]
    fn toggle_multiple_works() {
        let _guard = StorageGuard::new("svc-togmulti");
        add_task("a").expect("add");
        add_task("b").expect("add");
        let results = toggle_multiple(&[1, 2]).expect("toggle_multiple");
        assert_eq!(results.len(), 2);
        assert!(results[0].1); // completed
        assert!(results[1].1); // completed
    }

    #[test]
    fn validate_task_numbers_catches_zero() {
        let result = validate_task_numbers(&[0], 5);
        assert!(result.is_err());
    }

    #[test]
    fn validate_task_numbers_catches_out_of_range() {
        let result = validate_task_numbers(&[6], 5);
        assert!(result.is_err());
    }

    #[test]
    fn validate_task_numbers_catches_duplicates() {
        let result = validate_task_numbers(&[1, 1], 5);
        assert!(result.is_err());
    }

    #[test]
    fn validate_task_number_returns_index_on_valid_input() {
        assert_eq!(validate_task_number(1, 5).unwrap(), 0);
        assert_eq!(validate_task_number(5, 5).unwrap(), 4);
    }

    #[test]
    fn validate_task_number_rejects_zero() {
        let result = validate_task_number(0, 5);
        assert!(result.is_err());
        assert!(result.unwrap_err().0.contains(">= 1"));
    }

    #[test]
    fn validate_task_number_rejects_out_of_range() {
        let result = validate_task_number(6, 5);
        assert!(result.is_err());
        assert!(result.unwrap_err().0.contains("not found"));
    }

    #[test]
    fn validate_text_accepts_1000_japanese_chars() {
        let text: String = "あ".repeat(MAX_TEXT_LENGTH);
        assert!(validate_text(&text).is_ok());
    }

    #[test]
    fn validate_text_rejects_1001_japanese_chars() {
        let text: String = "あ".repeat(MAX_TEXT_LENGTH + 1);
        let result = validate_text(&text);
        assert!(result.is_err());
        assert!(result.unwrap_err().0.contains("too long"));
    }

    #[test]
    fn validate_text_rejects_empty_string() {
        assert!(validate_text("").is_err());
        assert!(validate_text("   ").is_err());
    }

    #[test]
    fn validate_text_rejects_control_characters() {
        assert!(validate_text("hello\nworld").is_err());
        assert!(validate_text("tab\there").is_err());
        assert!(validate_text("null\0char").is_err());
    }

    #[test]
    fn add_task_rejects_when_max_todos_reached() {
        let _guard = StorageGuard::new("svc-max-todos");
        storage::save_todos(&vec![Todo::test("task"); MAX_TODOS]).unwrap();
        assert!(add_task("one too many").unwrap_err().0.contains("Too many"));
        assert_eq!(storage::load_todos().unwrap().0.len(), MAX_TODOS);
    }
}
