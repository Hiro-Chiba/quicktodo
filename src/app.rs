use std::time::SystemTime;

use ratatui::layout::Rect;
use ratatui::widgets::ListState;

use crate::storage;
use crate::todo::Todo;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Adding,
    Editing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DragState {
    pub origin: usize,
    pub current: usize,
}

pub struct App {
    pub todos: Vec<Todo>,
    pub selected: usize,
    pub pending_only: bool,
    pub list_state: ListState,
    pub input_mode: InputMode,
    pub input_buffer: String,
    /// UTF-8 byte offset at a character boundary.
    pub input_cursor: usize,
    pub should_quit: bool,
    pub last_modified: Option<SystemTime>,
    pub conflict_detected: bool,
    pub show_detail: bool,
    pub detail_scroll: u16,
    pub show_help: bool,
    pub help_scroll: u16,
    pub save_error: Option<String>,
    /// The file exists but was never read, so saving would erase its tasks.
    pub load_failed: bool,
    pub deleted_todo: Option<(usize, Todo)>,
    pub status_message: Option<&'static str>,
    pub needs_redraw: bool,
    pub drag: Option<DragState>,
    pub list_area: Rect,
}

impl App {
    /// ストレージからタスクを読み込んでアプリケーション状態を初期化する
    pub fn new() -> Self {
        let (todos, mtime, load_error) = match storage::load_todos() {
            Ok((todos, mtime)) => (todos, mtime, None),
            Err(e) => (Vec::new(), None, Some(format!("Load failed: {}", e))),
        };
        let mut list_state = ListState::default();
        if !todos.is_empty() {
            list_state.select(Some(0));
        }
        Self {
            todos,
            selected: 0,
            pending_only: false,
            list_state,
            input_mode: InputMode::Normal,
            input_buffer: String::new(),
            input_cursor: 0,
            should_quit: false,
            last_modified: mtime,
            conflict_detected: false,
            show_detail: false,
            detail_scroll: 0,
            show_help: false,
            help_scroll: 0,
            load_failed: load_error.is_some(),
            save_error: load_error,
            deleted_todo: None,
            status_message: None,
            needs_redraw: true,
            drag: None,
            list_area: Rect::default(),
        }
    }

    pub fn visible_indices(&self) -> impl DoubleEndedIterator<Item = usize> + '_ {
        self.todos
            .iter()
            .enumerate()
            .filter_map(|(index, todo)| (!self.pending_only || !todo.completed).then_some(index))
    }

    pub fn normalize_selection(&mut self) {
        self.drag = None;
        if !self.pending_only {
            self.selected = self.selected.min(self.todos.len().saturating_sub(1));
            self.list_state
                .select((!self.todos.is_empty()).then_some(self.selected));
            return;
        }
        let selected = self
            .visible_indices()
            .find(|&i| i >= self.selected)
            .or_else(|| self.visible_indices().next_back());
        self.selected = selected.unwrap_or(0);
        let row = selected.and_then(|selected| self.visible_indices().position(|i| i == selected));
        self.list_state.select(row);
    }

    pub fn toggle_filter(&mut self) {
        self.pending_only = !self.pending_only;
        self.normalize_selection();
        *self.list_state.offset_mut() = 0;
        self.needs_redraw = true;
    }

    pub fn move_up(&mut self) {
        let previous = self.todos[..self.selected]
            .iter()
            .rposition(|todo| !self.pending_only || !todo.completed);
        if let Some(index) = previous {
            self.selected = index;
            self.normalize_selection();
            self.needs_redraw = true;
        }
    }

    pub fn move_down(&mut self) {
        let start = (self.selected + 1).min(self.todos.len());
        let next = self.todos[start..]
            .iter()
            .position(|todo| !self.pending_only || !todo.completed)
            .map(|i| start + i);
        if let Some(index) = next {
            self.selected = index;
            self.normalize_selection();
            self.needs_redraw = true;
        }
    }

    /// 選択中のタスクの完了状態をトグルして保存する
    pub fn toggle_selected(&mut self) {
        if self.list_state.selected().is_none() {
            return;
        }
        if let Some(todo) = self.todos.get_mut(self.selected) {
            self.deleted_todo = None;
            todo.toggle();
            let message = if todo.completed {
                "Task completed"
            } else {
                "Task reopened"
            };
            self.normalize_selection();
            self.save(message);
            self.needs_redraw = true;
        }
    }

    /// 選択中のタスクの重要フラグをトグルして保存する
    pub fn toggle_selected_important(&mut self) {
        if self.list_state.selected().is_none() {
            return;
        }
        if let Some(todo) = self.todos.get_mut(self.selected) {
            self.deleted_todo = None;
            todo.toggle_important();
            let message = if todo.important {
                "Marked important"
            } else {
                "Importance removed"
            };
            self.save(message);
            self.needs_redraw = true;
        }
    }

    /// 選択中のタスクを削除して保存する
    pub fn delete_selected(&mut self) {
        if self.list_state.selected().is_none() {
            return;
        }
        if !self.todos.is_empty() {
            self.deleted_todo = Some((self.selected, self.todos.remove(self.selected)));
            self.drag = None;
            if self.selected >= self.todos.len() && self.selected > 0 {
                self.selected -= 1;
            }
            self.normalize_selection();
            self.save("Task deleted. u: undo");
            self.needs_redraw = true;
        }
    }

    /// Restore only the latest deletion, consuming undo even when saving fails.
    pub fn undo_delete(&mut self) {
        if let Some((index, todo)) = self.deleted_todo.take() {
            let index = index.min(self.todos.len());
            self.todos.insert(index, todo);
            self.selected = index;
            self.normalize_selection();
            self.save("Task restored");
            self.needs_redraw = true;
        }
    }

    /// タスク追加モードに入り、入力バッファをクリアする
    pub fn start_adding(&mut self) {
        self.drag = None;
        self.input_mode = InputMode::Adding;
        self.input_buffer.clear();
        self.input_cursor = 0;
        self.needs_redraw = true;
    }

    /// タスク追加をキャンセルして通常モードに戻る
    pub fn cancel_adding(&mut self) {
        self.input_mode = InputMode::Normal;
        self.input_buffer.clear();
        self.input_cursor = 0;
        self.needs_redraw = true;
    }

    /// 入力バッファの内容でタスクを追加し、通常モードに戻る
    pub fn confirm_adding(&mut self) {
        if self.todos.len() >= crate::todo::MAX_TODOS {
            self.save_error = Some("Task limit reached".into());
            self.needs_redraw = true;
            return;
        }
        if !self.input_buffer.trim().is_empty() {
            if let Err(error) = crate::service::validate_text(self.input_buffer.trim()) {
                self.save_error = Some(error.to_string());
                self.needs_redraw = true;
                return;
            }
            let text = self.input_buffer.trim().to_string();
            self.deleted_todo = None;
            self.todos.push(Todo::new(text));
            self.selected = self.todos.len() - 1;
            self.normalize_selection();
            self.save("Task added");
        }
        self.input_mode = InputMode::Normal;
        self.input_buffer.clear();
        self.input_cursor = 0;
        self.needs_redraw = true;
    }

    /// 入力バッファに文字を追加する（最大文字数制限あり）
    pub fn input_char(&mut self, c: char) {
        if c.is_control() {
            return;
        }
        // Fast path: バイト長 < MAX なら文字数も必ず MAX 未満（1文字 ≥ 1バイト）
        if self.input_buffer.len() < crate::todo::MAX_TEXT_LENGTH
            || self.input_buffer.chars().count() < crate::todo::MAX_TEXT_LENGTH
        {
            self.input_buffer.insert(self.input_cursor, c);
            self.input_cursor += c.len_utf8();
            self.needs_redraw = true;
        }
    }

    /// カーソル直前の1文字を削除する
    pub fn input_backspace(&mut self) {
        if self.input_cursor > 0 {
            let end = self.input_cursor;
            self.input_left();
            self.input_buffer.drain(self.input_cursor..end);
        }
    }

    pub fn input_delete(&mut self) {
        if self.input_cursor < self.input_buffer.len() {
            self.input_buffer.remove(self.input_cursor);
            self.needs_redraw = true;
        }
    }

    pub fn input_left(&mut self) {
        if let Some((offset, _)) = self.input_buffer[..self.input_cursor]
            .char_indices()
            .next_back()
        {
            self.input_cursor = offset;
            self.needs_redraw = true;
        }
    }

    pub fn input_right(&mut self) {
        if let Some(ch) = self.input_buffer[self.input_cursor..].chars().next() {
            self.input_cursor += ch.len_utf8();
            self.needs_redraw = true;
        }
    }

    pub fn input_home(&mut self) {
        self.needs_redraw |= self.input_cursor != 0;
        self.input_cursor = 0;
    }

    pub fn input_end(&mut self) {
        self.needs_redraw |= self.input_cursor != self.input_buffer.len();
        self.input_cursor = self.input_buffer.len();
    }

    /// タスク編集モードに入り、選択中タスクのテキストを入力バッファにコピーする
    pub fn start_editing(&mut self) {
        if self.list_state.selected().is_none() {
            return;
        }
        if !self.todos.is_empty() {
            self.drag = None;
            self.input_buffer = self.todos[self.selected].text.clone();
            self.input_cursor = self.input_buffer.len();
            self.input_mode = InputMode::Editing;
            self.needs_redraw = true;
        }
    }

    /// 入力バッファの内容でタスクテキストを更新し、通常モードに戻る
    pub fn confirm_editing(&mut self) {
        if !self.input_buffer.trim().is_empty() {
            if let Err(error) = crate::service::validate_text(self.input_buffer.trim()) {
                self.save_error = Some(error.to_string());
                self.needs_redraw = true;
                return;
            }
            if let Some(todo) = self.todos.get_mut(self.selected) {
                if todo.text != self.input_buffer.trim() {
                    self.deleted_todo = None;
                    todo.text = self.input_buffer.trim().to_string();
                    self.save("Task updated");
                }
            }
        }
        self.input_mode = InputMode::Normal;
        self.input_buffer.clear();
        self.input_cursor = 0;
        self.needs_redraw = true;
    }

    /// タスク編集をキャンセルして通常モードに戻る
    pub fn cancel_editing(&mut self) {
        self.input_mode = InputMode::Normal;
        self.input_buffer.clear();
        self.input_cursor = 0;
        self.needs_redraw = true;
    }

    /// 詳細ポップアップの表示/非表示をトグルする
    pub fn toggle_detail(&mut self) {
        if self.list_state.selected().is_none() {
            return;
        }
        if !self.todos.is_empty() {
            self.drag = None;
            self.show_detail = !self.show_detail;
            self.detail_scroll = 0;
            self.needs_redraw = true;
        }
    }

    pub fn move_task_up(&mut self) {
        let previous = self.todos[..self.selected]
            .iter()
            .rposition(|todo| !self.pending_only || !todo.completed);
        if let Some(index) = previous {
            self.deleted_todo = None;
            self.todos.swap(self.selected, index);
            self.selected = index;
            self.normalize_selection();
            self.save("Task moved");
            self.needs_redraw = true;
        }
    }

    pub fn move_task_down(&mut self) {
        let start = (self.selected + 1).min(self.todos.len());
        let next = self.todos[start..]
            .iter()
            .position(|todo| !self.pending_only || !todo.completed)
            .map(|i| start + i);
        if let Some(index) = next {
            self.deleted_todo = None;
            self.todos.swap(self.selected, index);
            self.selected = index;
            self.normalize_selection();
            self.save("Task moved");
            self.needs_redraw = true;
        }
    }

    /// Rotate visible slots, leaving hidden completed tasks in place.
    pub fn move_task_to(&mut self, origin: usize, target: usize) {
        let slots: Vec<_> = self.visible_indices().collect();
        let (Some(from), Some(to)) = (
            slots.iter().position(|&i| i == origin),
            slots.iter().position(|&i| i == target),
        ) else {
            return;
        };
        if from == to {
            return;
        }
        self.deleted_todo = None;
        if from < to {
            for row in from..to {
                self.todos.swap(slots[row], slots[row + 1]);
            }
        } else {
            for row in (to..from).rev() {
                self.todos.swap(slots[row], slots[row + 1]);
            }
        }
        self.selected = target;
        self.normalize_selection();
        self.save("Task moved");
        self.needs_redraw = true;
    }

    /// マウスY座標からタスクインデックスに変換する
    pub fn hit_test(&self, row: u16) -> Option<usize> {
        // list_areaのボーダー（上1行）を考慮
        let content_start = self.list_area.y + 1;
        let content_end = self.list_area.y + self.list_area.height.saturating_sub(1);
        if row < content_start || row >= content_end {
            return None;
        }
        let offset = self.list_state.offset();
        let index = offset + (row - content_start) as usize;
        if self.pending_only {
            self.visible_indices().nth(index)
        } else {
            (index < self.todos.len()).then_some(index)
        }
    }

    /// アプリケーションの終了フラグを立てる
    pub fn quit(&mut self) {
        self.should_quit = true;
        self.needs_redraw = true;
    }

    /// ストレージからタスクを再読み込みして表示を更新する
    pub fn reload(&mut self) {
        self.status_message = None;
        match storage::load_todos() {
            Ok((todos, mtime)) => {
                self.save_error = None;
                self.load_failed = false;
                self.conflict_detected = false;
                self.deleted_todo = None;
                self.drag = None;
                let old_len = self.todos.len();
                self.status_message = Some("Tasks reloaded");
                self.todos = todos;
                self.last_modified = mtime;

                if self.selected >= self.todos.len() && !self.todos.is_empty() {
                    self.selected = self.todos.len() - 1;
                } else if self.todos.is_empty() {
                    self.selected = 0;
                }

                if self.todos.len() > old_len {
                    self.selected = self.todos.len() - 1;
                }

                if self.todos.is_empty() {
                    self.list_state.select(None);
                } else {
                    self.normalize_selection();
                }
                self.needs_redraw = true;
            }
            Err(error) => {
                self.save_error = Some(format!("Load failed: {}", error));
                self.needs_redraw = true;
            }
        }
    }

    #[cfg(feature = "watch")]
    pub fn reload_if_safe(&mut self) -> bool {
        if self.input_mode != InputMode::Normal
            || self.conflict_detected
            || (self.save_error.is_some() && !self.load_failed)
            || self.drag.is_some()
        {
            return false;
        }
        match storage::get_modified_time() {
            Ok(current) if current != self.last_modified => self.reload(),
            Err(error) => {
                self.save_error = Some(format!("Reload failed: {}", error));
                self.needs_redraw = true;
            }
            _ => {}
        }
        true
    }

    fn save(&mut self, success_message: &'static str) {
        self.status_message = None;
        if self.load_failed {
            self.todos.clear();
            self.normalize_selection();
            self.save_error = Some("Not saved: the task file could not be read".into());
            self.needs_redraw = true;
            return;
        }
        match storage::save_todos_if_unchanged(&self.todos, &self.last_modified) {
            Ok(mtime) => {
                self.last_modified = mtime;
                self.save_error = None;
                self.status_message = Some(success_message);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                self.conflict_detected = true;
                self.needs_redraw = true;
            }
            Err(error) => {
                self.save_error = Some(format!("Save failed: {}", error));
                self.needs_redraw = true;
            }
        }
    }

    /// ローカル変更を優先して競合を解決する
    pub fn resolve_conflict_keep_local(&mut self) {
        self.status_message = None;
        // ローカル変更を優先して強制保存
        match storage::save_todos(&self.todos) {
            Ok(mtime) => {
                self.last_modified = mtime;
                self.save_error = None;
                self.conflict_detected = false;
                self.status_message = Some("Tasks saved");
            }
            Err(error) => self.save_error = Some(format!("Save failed: {}", error)),
        }
        self.needs_redraw = true;
    }

    /// ファイルから再読み込みして競合を解決する
    pub fn resolve_conflict_reload(&mut self) {
        // ファイルから再読み込み（ローカル変更を破棄）
        self.reload();
        self.needs_redraw = true;
    }
}

#[cfg(test)]
pub(crate) fn isolate_test_storage() {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    struct TestDirectory(PathBuf);
    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    thread_local! {
        static DIRECTORY: TestDirectory = TestDirectory(std::env::temp_dir().join(format!(
            "quicktodo-app-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
        )));
    }
    DIRECTORY.with(|directory| storage::set_test_storage_path(Some(directory.0.join("todos.md"))));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_app_with(todos: Vec<Todo>, selected: usize) -> App {
        isolate_test_storage();
        let mut list_state = ListState::default();
        let selected = if todos.is_empty() {
            list_state.select(None);
            0
        } else {
            let bounded = selected.min(todos.len() - 1);
            list_state.select(Some(bounded));
            bounded
        };

        App {
            todos,
            selected,
            pending_only: false,
            list_state,
            input_mode: InputMode::Normal,
            input_buffer: String::new(),
            input_cursor: 0,
            should_quit: false,
            last_modified: None,
            conflict_detected: false,
            show_detail: false,
            detail_scroll: 0,
            show_help: false,
            help_scroll: 0,
            save_error: None,
            load_failed: false,
            deleted_todo: None,
            status_message: None,
            needs_redraw: false,
            drag: None,
            list_area: Rect::default(),
        }
    }

    #[test]
    fn undo_across_filters_restores_data_without_selecting_hidden_tasks() {
        let mut app = make_app_with(
            vec![Todo::test_full("done", true, true), Todo::test("pending")],
            0,
        );
        app.delete_selected();
        app.toggle_filter();
        app.undo_delete();
        assert_eq!((app.selected, app.list_state.selected()), (1, Some(0)));
        assert!(app.todos[0].completed && app.todos[0].important);
        app.delete_selected();
        assert_eq!(app.list_state.selected(), None);
        app.undo_delete();
        assert_eq!((app.selected, app.list_state.selected()), (1, Some(0)));
        let (saved, _) = storage::load_todos().unwrap();
        assert_eq!(saved.len(), 2);
        assert_eq!(saved[1].text, "pending");
    }

    #[test]
    fn pending_navigation_completion_and_empty_actions() {
        let mut app = make_app_with(
            vec![
                Todo::test_full("hidden", true, false),
                Todo::test("a"),
                Todo::test_full("hidden2", true, false),
                Todo::test("b"),
            ],
            0,
        );
        app.toggle_filter();
        assert_eq!((app.selected, app.list_state.selected()), (1, Some(0)));
        app.move_down();
        assert_eq!((app.selected, app.list_state.selected()), (3, Some(1)));
        app.toggle_selected();
        assert_eq!((app.selected, app.list_state.selected()), (1, Some(0)));
        app.toggle_selected();
        assert_eq!(app.list_state.selected(), None);
        app.delete_selected();
        app.toggle_selected();
        app.toggle_selected_important();
        app.start_editing();
        app.toggle_detail();
        assert_eq!(app.todos.len(), 4);
        assert!(app.todos.iter().all(|t| t.completed && !t.important));
        assert_eq!(app.input_mode, InputMode::Normal);
        assert!(!app.show_detail);
        app.start_adding();
        app.input_char('c');
        app.confirm_adding();
        assert_eq!((app.selected, app.list_state.selected()), (4, Some(0)));
    }

    #[test]
    fn pending_reordering_keeps_hidden_slots_and_maps_hit_testing() {
        let mut app = make_app_with(
            vec![
                Todo::test("a"),
                Todo::test_full("hidden", true, true),
                Todo::test("b"),
                Todo::test("c"),
            ],
            0,
        );
        app.toggle_filter();
        app.move_task_down();
        assert_eq!(
            app.todos
                .iter()
                .map(|t| t.text.as_str())
                .collect::<Vec<_>>(),
            ["b", "hidden", "a", "c"]
        );
        assert_eq!((app.selected, app.list_state.selected()), (2, Some(1)));
        app.move_task_up();
        app.move_task_to(0, 3);
        assert_eq!(
            app.todos
                .iter()
                .map(|t| t.text.as_str())
                .collect::<Vec<_>>(),
            ["b", "hidden", "c", "a"]
        );
        app.move_task_to(3, 0);
        assert_eq!(
            app.todos
                .iter()
                .map(|t| t.text.as_str())
                .collect::<Vec<_>>(),
            ["a", "hidden", "b", "c"]
        );
        app.list_area = Rect::new(0, 0, 40, 4);
        *app.list_state.offset_mut() = 1;
        assert_eq!(app.hit_test(1), Some(2));
        assert_eq!(app.hit_test(2), Some(3));
        app.drag = Some(DragState {
            origin: 0,
            current: 3,
        });
        app.toggle_filter();
        assert!(app.drag.is_none());
        assert_eq!(app.list_state.offset(), 0);
        assert!(app.todos[1].completed && app.todos[1].important);
    }

    #[test]
    fn pending_edit_delete_and_reload_keep_selection_visible() {
        let mut app = make_app_with(
            vec![
                Todo::test("a"),
                Todo::test_full("hidden", true, false),
                Todo::test("b"),
            ],
            0,
        );
        app.toggle_filter();
        app.move_down();
        app.start_editing();
        app.input_home();
        app.input_char('B');
        app.confirm_editing();
        assert_eq!(app.todos[2].text, "Bb");
        app.toggle_selected_important();
        assert!(app.todos[2].important);
        app.delete_selected();
        assert_eq!((app.selected, app.list_state.selected()), (0, Some(0)));
        app.reload();
        assert_eq!((app.selected, app.list_state.selected()), (0, Some(0)));
        assert_eq!(app.todos[1].text, "hidden");
    }

    #[test]
    fn operation_feedback_follows_successful_storage_changes() {
        let mut app = make_app_with(vec![], 0);
        app.start_adding();
        app.input_char('a');
        app.confirm_adding();
        assert_eq!(app.status_message, Some("Task added"));
        app.toggle_selected();
        assert_eq!(app.status_message, Some("Task completed"));
        assert!(storage::load_todos().unwrap().0[0].completed);
        app.delete_selected();
        assert_eq!(app.status_message, Some("Task deleted. u: undo"));
        app.undo_delete();
        assert_eq!(app.status_message, Some("Task restored"));
    }

    #[test]
    fn failed_save_and_conflict_never_report_success() {
        let mut app = make_app_with(vec![Todo::test("local")], 0);
        app.status_message = Some("Old success");
        storage::save_todos(&[Todo::test("external")]).unwrap();
        app.delete_selected();
        assert!(app.conflict_detected);
        assert!(app.status_message.is_none());
        app.resolve_conflict_keep_local();
        assert_eq!(app.status_message, Some("Tasks saved"));
        let path = storage::get_storage_path().unwrap();
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir_all(&path).unwrap();
        app.conflict_detected = true;
        app.resolve_conflict_keep_local();
        assert!(app.save_error.is_some());
        assert!(app.status_message.is_none());
    }

    #[test]
    fn undo_restores_latest_deletion_with_flags_and_position_only_once() {
        let mut app = make_app_with(
            vec![
                Todo::test("same"),
                Todo::test_full("same", true, true),
                Todo::test("last"),
            ],
            1,
        );
        app.delete_selected();
        app.undo_delete();
        assert_eq!(app.todos.len(), 3);
        assert!(app.todos[1].completed && app.todos[1].important);
        assert_eq!(app.selected, 1);
        let saved = storage::load_todos().unwrap().0;
        assert_eq!(saved.len(), 3);
        assert!(saved[1].completed && saved[1].important);
        app.undo_delete();
        assert_eq!(app.todos.len(), 3);
        app.delete_selected();
        app.delete_selected();
        app.undo_delete();
        assert_eq!(
            app.todos
                .iter()
                .map(|todo| todo.text.as_str())
                .collect::<Vec<_>>(),
            ["same", "last"]
        );
    }

    #[test]
    fn undo_of_last_item_selects_restored_task() {
        let mut app = make_app_with(vec![Todo::test("only")], 0);
        app.delete_selected();
        assert_eq!(app.list_state.selected(), None);
        app.undo_delete();
        assert_eq!(app.list_state.selected(), Some(0));
        assert_eq!(app.todos[0].text, "only");
    }

    #[test]
    fn undo_survives_navigation_and_noop_edit_but_not_data_changes() {
        let mut app = make_app_with(vec![Todo::test("a"), Todo::test("b")], 0);
        app.delete_selected();
        app.move_down();
        app.start_editing();
        app.confirm_editing();
        assert!(app.deleted_todo.is_some());
        app.start_adding();
        app.cancel_adding();
        assert!(app.deleted_todo.is_some());
        app.toggle_selected();
        assert!(app.deleted_todo.is_none());
        app.undo_delete();
        assert_eq!(app.todos.len(), 1);
    }

    #[test]
    fn undo_is_consumed_even_when_delete_and_restore_cannot_save() {
        let mut app = make_app_with(vec![Todo::test("local")], 0);
        let path = storage::get_storage_path().unwrap();
        std::fs::create_dir_all(&path).unwrap();
        app.delete_selected();
        assert!(app.deleted_todo.is_some());
        app.undo_delete();
        assert_eq!(app.todos.len(), 1);
        assert!(app.save_error.is_some() || app.conflict_detected);
        app.undo_delete();
        assert_eq!(app.todos.len(), 1);
    }

    #[test]
    fn reload_discards_undo_only_after_success() {
        let mut app = make_app_with(vec![Todo::test("local")], 0);
        app.delete_selected();
        let path = storage::get_storage_path().unwrap();
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir_all(&path).unwrap();
        app.reload();
        assert!(app.deleted_todo.is_some());
        std::fs::remove_dir(&path).unwrap();
        storage::save_todos(&[Todo::test("external")]).unwrap();
        app.reload();
        assert!(app.deleted_todo.is_none());
        app.undo_delete();
        assert_eq!(app.todos.len(), 1);
        assert_eq!(app.todos[0].text, "external");
    }

    #[test]
    fn move_down_stops_at_last_item() {
        let mut app = make_app_with(vec![Todo::test("a"), Todo::test("b")], 0);
        app.move_down();
        app.move_down();
        assert_eq!(app.selected, 1);
        assert_eq!(app.list_state.selected(), Some(1));
    }

    #[test]
    fn move_up_stops_at_first_item() {
        let mut app = make_app_with(vec![Todo::test("a"), Todo::test("b")], 1);
        app.move_up();
        app.move_up();
        assert_eq!(app.selected, 0);
        assert_eq!(app.list_state.selected(), Some(0));
    }

    #[test]
    fn adding_mode_start_and_cancel_resets_buffer() {
        let mut app = make_app_with(vec![], 0);
        app.input_buffer = "stale".to_string();
        app.start_adding();
        assert_eq!(app.input_mode, InputMode::Adding);
        assert_eq!(app.input_buffer, "");

        app.input_char('x');
        app.cancel_adding();
        assert_eq!(app.input_mode, InputMode::Normal);
        assert_eq!(app.input_buffer, "");
    }

    #[test]
    fn japanese_text_can_be_edited_in_the_middle() {
        let mut app = make_app_with(vec![Todo::test("日本語")], 0);
        app.start_editing();
        assert_eq!(app.input_cursor, 9);
        app.input_left();
        app.input_backspace();
        app.input_char('英');
        assert_eq!(app.input_buffer, "日英語");
        assert_eq!(app.input_cursor, 6);
        app.input_delete();
        assert_eq!(app.input_buffer, "日英");
        app.confirm_editing();
        assert_eq!(app.todos[0].text, "日英");
        assert_eq!(app.input_cursor, 0);
    }

    #[test]
    fn cursor_navigation_and_deletion_stop_at_boundaries() {
        let mut app = make_app_with(vec![Todo::test("a日𠮷")], 0);
        app.start_editing();
        app.input_home();
        app.needs_redraw = false;
        app.input_home();
        app.input_left();
        app.input_backspace();
        assert!(!app.needs_redraw);
        for expected in [1, 4, 8, 8] {
            app.input_right();
            assert_eq!(app.input_cursor, expected);
        }
        app.needs_redraw = false;
        app.input_delete();
        app.input_end();
        assert!(!app.needs_redraw);
        for expected in [4, 1, 0, 0] {
            app.input_left();
            assert_eq!(app.input_cursor, expected);
        }
        app.input_char('先');
        assert_eq!(app.input_buffer, "先a日𠮷");
        app.cancel_editing();
        assert_eq!(app.input_cursor, 0);
    }

    #[test]
    fn middle_insertion_preserves_limit_and_control_filtering() {
        let mut app = make_app_with(
            vec![Todo::test(&"日".repeat(crate::todo::MAX_TEXT_LENGTH))],
            0,
        );
        app.start_editing();
        app.input_home();
        app.input_char('本');
        assert_eq!(app.input_cursor, 0);
        assert_eq!(
            app.input_buffer.chars().count(),
            crate::todo::MAX_TEXT_LENGTH
        );
        app.input_delete();
        for ch in "本\n\t".chars() {
            app.input_char(ch);
        }
        assert!(app.input_buffer.starts_with("本日"));
        assert_eq!(app.input_cursor, 3);
        assert_eq!(
            app.input_buffer.chars().count(),
            crate::todo::MAX_TEXT_LENGTH
        );
    }

    #[test]
    fn input_char_and_backspace_update_buffer() {
        let mut app = make_app_with(vec![], 0);
        app.input_char('a');
        app.input_char('b');
        app.input_backspace();
        assert_eq!(app.input_buffer, "a");
    }

    #[test]
    fn confirm_adding_blank_input_does_not_create_task() {
        let mut app = make_app_with(vec![], 0);
        app.input_mode = InputMode::Adding;
        app.input_buffer = "   ".to_string();
        app.confirm_adding();
        assert!(app.todos.is_empty());
        assert_eq!(app.input_mode, InputMode::Normal);
        assert_eq!(app.input_buffer, "");
    }

    #[test]
    fn delete_selected_on_empty_list_is_noop() {
        let mut app = make_app_with(vec![], 0);
        app.delete_selected();
        assert!(app.todos.is_empty());
        assert_eq!(app.list_state.selected(), None);
    }

    #[test]
    fn quit_sets_flag() {
        let mut app = make_app_with(vec![], 0);
        app.quit();
        assert!(app.should_quit);
    }

    #[test]
    fn resolve_conflict_reload_clears_flag() {
        let mut app = make_app_with(vec![Todo::test("a")], 0);
        app.conflict_detected = true;
        app.resolve_conflict_reload();
        assert!(!app.conflict_detected);
    }

    #[test]
    fn input_char_limits_by_char_count_not_bytes() {
        let mut app = make_app_with(vec![], 0);
        // 日本語文字（3バイト/文字）をMAX_TEXT_LENGTH個まで入力可能であること
        for _ in 0..crate::todo::MAX_TEXT_LENGTH {
            app.input_char('あ');
        }
        assert_eq!(
            app.input_buffer.chars().count(),
            crate::todo::MAX_TEXT_LENGTH
        );
        // MAX_TEXT_LENGTH+1文字目は拒否される
        app.input_char('い');
        assert_eq!(
            app.input_buffer.chars().count(),
            crate::todo::MAX_TEXT_LENGTH
        );
    }

    #[test]
    fn start_editing_copies_task_text_to_buffer() {
        let mut app = make_app_with(vec![Todo::test("hello"), Todo::test("world")], 1);
        app.start_editing();
        assert_eq!(app.input_mode, InputMode::Editing);
        assert_eq!(app.input_buffer, "world");
        assert!(app.needs_redraw);
    }

    #[test]
    fn start_editing_on_empty_list_is_noop() {
        let mut app = make_app_with(vec![], 0);
        app.start_editing();
        assert_eq!(app.input_mode, InputMode::Normal);
        assert_eq!(app.input_buffer, "");
        assert!(!app.needs_redraw);
    }

    #[test]
    fn confirm_editing_updates_task_text() {
        let mut app = make_app_with(vec![Todo::test("old text")], 0);
        app.input_mode = InputMode::Editing;
        app.input_buffer = "new text".to_string();
        app.confirm_editing();
        assert_eq!(app.todos[0].text, "new text");
        assert_eq!(app.input_mode, InputMode::Normal);
        assert_eq!(app.input_buffer, "");
        assert!(app.needs_redraw);
    }

    #[test]
    fn confirm_editing_blank_input_does_not_update() {
        let mut app = make_app_with(vec![Todo::test("original")], 0);
        app.input_mode = InputMode::Editing;
        app.input_buffer = "   ".to_string();
        app.confirm_editing();
        assert_eq!(app.todos[0].text, "original");
        assert_eq!(app.input_mode, InputMode::Normal);
        assert_eq!(app.input_buffer, "");
    }

    #[test]
    fn cancel_editing_preserves_original_text() {
        let mut app = make_app_with(vec![Todo::test("keep me")], 0);
        app.input_mode = InputMode::Editing;
        app.input_buffer = "changed".to_string();
        app.cancel_editing();
        assert_eq!(app.todos[0].text, "keep me");
        assert_eq!(app.input_mode, InputMode::Normal);
        assert_eq!(app.input_buffer, "");
        assert!(app.needs_redraw);
    }

    #[test]
    fn move_task_up_swaps_with_previous() {
        let mut app = make_app_with(vec![Todo::test("a"), Todo::test("b"), Todo::test("c")], 1);
        app.move_task_up();
        assert_eq!(app.todos[0].text, "b");
        assert_eq!(app.todos[1].text, "a");
        assert_eq!(app.selected, 0);
        assert!(app.needs_redraw);
    }

    #[test]
    fn move_task_up_at_top_is_noop() {
        let mut app = make_app_with(vec![Todo::test("a"), Todo::test("b")], 0);
        app.move_task_up();
        assert_eq!(app.todos[0].text, "a");
        assert_eq!(app.selected, 0);
        assert!(!app.needs_redraw);
    }

    #[test]
    fn move_task_down_swaps_with_next() {
        let mut app = make_app_with(vec![Todo::test("a"), Todo::test("b"), Todo::test("c")], 1);
        app.move_task_down();
        assert_eq!(app.todos[1].text, "c");
        assert_eq!(app.todos[2].text, "b");
        assert_eq!(app.selected, 2);
        assert!(app.needs_redraw);
    }

    #[test]
    fn move_task_down_at_bottom_is_noop() {
        let mut app = make_app_with(vec![Todo::test("a"), Todo::test("b")], 1);
        app.move_task_down();
        assert_eq!(app.todos[1].text, "b");
        assert_eq!(app.selected, 1);
        assert!(!app.needs_redraw);
    }

    #[test]
    fn move_task_to_reorders_correctly() {
        let mut app = make_app_with(
            vec![
                Todo::test("a"),
                Todo::test("b"),
                Todo::test("c"),
                Todo::test("d"),
            ],
            0,
        );
        app.move_task_to(0, 2);
        assert_eq!(app.todos[0].text, "b");
        assert_eq!(app.todos[1].text, "c");
        assert_eq!(app.todos[2].text, "a");
        assert_eq!(app.selected, 2);
        assert!(app.needs_redraw);
    }

    #[test]
    fn move_task_to_same_position_is_noop() {
        let mut app = make_app_with(vec![Todo::test("a"), Todo::test("b")], 0);
        app.move_task_to(0, 0);
        assert_eq!(app.todos[0].text, "a");
        assert!(!app.needs_redraw);
    }

    #[test]
    fn move_task_to_out_of_range_is_noop() {
        let mut app = make_app_with(vec![Todo::test("a"), Todo::test("b")], 0);
        app.move_task_to(0, 5);
        assert_eq!(app.todos[0].text, "a");
        assert!(!app.needs_redraw);
    }

    #[test]
    fn hit_test_returns_index_inside_list() {
        let mut app = make_app_with(vec![Todo::test("a"), Todo::test("b"), Todo::test("c")], 0);
        // list_area with border: y=2, height=5 -> content rows at y=3,4,5 (border at 2 and 6)
        app.list_area = Rect::new(0, 2, 40, 5);
        assert_eq!(app.hit_test(3), Some(0));
        assert_eq!(app.hit_test(4), Some(1));
        assert_eq!(app.hit_test(5), Some(2));
    }

    #[test]
    fn hit_test_returns_none_outside_list() {
        let mut app = make_app_with(vec![Todo::test("a"), Todo::test("b")], 0);
        app.list_area = Rect::new(0, 2, 40, 5);
        // border row
        assert_eq!(app.hit_test(2), None);
        // bottom border
        assert_eq!(app.hit_test(6), None);
        // beyond todos
        assert_eq!(app.hit_test(5), None);
    }

    #[test]
    fn needs_redraw_set_on_state_changes() {
        let mut app = make_app_with(vec![Todo::test("a"), Todo::test("b")], 0);
        assert!(!app.needs_redraw);

        app.move_down();
        assert!(app.needs_redraw);
        app.needs_redraw = false;

        app.move_up();
        assert!(app.needs_redraw);
        app.needs_redraw = false;

        app.start_adding();
        assert!(app.needs_redraw);
        app.needs_redraw = false;

        app.input_char('x');
        assert!(app.needs_redraw);
        app.needs_redraw = false;

        app.input_backspace();
        assert!(app.needs_redraw);
        app.needs_redraw = false;

        app.cancel_adding();
        assert!(app.needs_redraw);
        app.needs_redraw = false;

        app.toggle_detail();
        assert!(app.needs_redraw);
        app.needs_redraw = false;

        app.start_editing();
        assert!(app.needs_redraw);
        app.needs_redraw = false;

        app.cancel_editing();
        assert!(app.needs_redraw);
        app.needs_redraw = false;

        app.start_editing();
        app.needs_redraw = false;
        app.confirm_editing();
        assert!(app.needs_redraw);
        app.needs_redraw = false;

        app.quit();
        assert!(app.needs_redraw);
    }
    #[test]
    fn input_rejects_control_characters() {
        let mut app = make_app_with(vec![], 0);
        for ch in "a\n\r\t\u{1b}日".chars() {
            app.input_char(ch);
        }
        assert_eq!(app.input_buffer, "a日");
    }

    #[test]
    fn unreadable_file_is_never_overwritten() {
        isolate_test_storage();
        let path = storage::get_storage_path().unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let unreadable = b"- [ ] keep me \xff\n";
        std::fs::write(&path, unreadable).unwrap();

        let mut app = App::new();
        app.start_adding();
        app.input_char('x');
        app.confirm_adding();

        assert!(!app.conflict_detected);
        assert!(app.save_error.as_deref().unwrap().starts_with("Not saved"));
        assert_eq!(std::fs::read(&path).unwrap(), unreadable);

        std::fs::write(&path, "- [ ] keep me\n").unwrap();
        app.reload();
        assert_eq!(app.todos[0].text, "keep me");
        app.toggle_selected();
        assert!(app.save_error.is_none());
    }

    #[test]
    fn failed_conflict_resolution_keeps_local_state_and_error() {
        let mut app = make_app_with(vec![Todo::test("local")], 0);
        let path = storage::get_storage_path().unwrap();
        std::fs::create_dir_all(&path).unwrap();
        app.conflict_detected = true;
        app.resolve_conflict_keep_local();
        assert!(app.conflict_detected);
        assert!(app.save_error.is_some());
        app.resolve_conflict_reload();
        assert!(app.conflict_detected);
        assert_eq!(app.todos[0].text, "local");
    }

    #[cfg(feature = "watch")]
    #[test]
    fn watcher_defers_reload_during_editing_and_conflicts() {
        let mut app = make_app_with(vec![Todo::test("local")], 0);
        storage::save_todos(&[Todo::test("external")]).unwrap();
        app.start_editing();
        assert!(!app.reload_if_safe());
        assert_eq!(app.todos[0].text, "local");
        app.cancel_editing();
        app.conflict_detected = true;
        assert!(!app.reload_if_safe());
        assert_eq!(app.todos[0].text, "local");
        app.conflict_detected = false;
        assert!(app.reload_if_safe());
        assert_eq!(app.todos[0].text, "external");
    }
    #[test]
    fn editing_overlong_external_text_keeps_buffer_for_correction() {
        let mut app = make_app_with(vec![Todo::test("original")], 0);
        app.start_editing();
        app.input_buffer = "日".repeat(crate::todo::MAX_TEXT_LENGTH + 1);
        app.confirm_editing();
        assert_eq!(app.input_mode, InputMode::Editing);
        assert_eq!(app.todos[0].text, "original");
        assert!(app.save_error.is_some());
    }
}
