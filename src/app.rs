use std::time::SystemTime;

use ratatui::widgets::ListState;

use crate::storage;
use crate::todo::Todo;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Adding,
}

pub struct App {
    pub todos: Vec<Todo>,
    pub selected: usize,
    pub list_state: ListState,
    pub input_mode: InputMode,
    pub input_buffer: String,
    pub should_quit: bool,
    pub last_modified: Option<SystemTime>,
    pub conflict_detected: bool,
}

impl App {
    pub fn new() -> Self {
        let (todos, mtime) = storage::load_todos_with_timestamp().unwrap_or_default();
        let mut list_state = ListState::default();
        if !todos.is_empty() {
            list_state.select(Some(0));
        }
        Self {
            todos,
            selected: 0,
            list_state,
            input_mode: InputMode::Normal,
            input_buffer: String::new(),
            should_quit: false,
            last_modified: mtime,
            conflict_detected: false,
        }
    }

    pub fn move_up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
            self.list_state.select(Some(self.selected));
        }
    }

    pub fn move_down(&mut self) {
        if !self.todos.is_empty() && self.selected < self.todos.len() - 1 {
            self.selected += 1;
            self.list_state.select(Some(self.selected));
        }
    }

    pub fn toggle_selected(&mut self) {
        if let Some(todo) = self.todos.get_mut(self.selected) {
            todo.toggle();
            self.save();
        }
    }

    pub fn toggle_selected_important(&mut self) {
        if let Some(todo) = self.todos.get_mut(self.selected) {
            todo.toggle_important();
            self.save();
        }
    }

    pub fn delete_selected(&mut self) {
        if !self.todos.is_empty() {
            self.todos.remove(self.selected);
            if self.selected >= self.todos.len() && self.selected > 0 {
                self.selected -= 1;
            }
            if self.todos.is_empty() {
                self.list_state.select(None);
            } else {
                self.list_state.select(Some(self.selected));
            }
            self.save();
        }
    }

    pub fn start_adding(&mut self) {
        self.input_mode = InputMode::Adding;
        self.input_buffer.clear();
    }

    pub fn cancel_adding(&mut self) {
        self.input_mode = InputMode::Normal;
        self.input_buffer.clear();
    }

    pub fn confirm_adding(&mut self) {
        let text = self.input_buffer.trim().to_string();
        if !text.is_empty() {
            self.todos.push(Todo::new(text));
            self.selected = self.todos.len() - 1;
            self.list_state.select(Some(self.selected));
            self.save();
        }
        self.input_mode = InputMode::Normal;
        self.input_buffer.clear();
    }

    pub fn input_char(&mut self, c: char) {
        self.input_buffer.push(c);
    }

    pub fn input_backspace(&mut self) {
        self.input_buffer.pop();
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn reload(&mut self) {
        if let Ok((todos, mtime)) = storage::load_todos_with_timestamp() {
            let old_len = self.todos.len();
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
                self.list_state.select(Some(self.selected));
            }
        }
    }

    fn save(&mut self) {
        // 競合チェック: ファイルが外部から変更されているか確認
        if let Ok(Some(current)) = storage::get_modified_time() {
            if let Some(last) = self.last_modified {
                if current > last {
                    // 競合検出: 保存せずにフラグを立てる
                    self.conflict_detected = true;
                    return;
                }
            }
        }

        if let Ok(mtime) = storage::save_todos_with_timestamp(&self.todos) {
            self.last_modified = mtime;
        }
    }

    pub fn resolve_conflict_keep_local(&mut self) {
        // ローカル変更を優先して強制保存
        if let Ok(mtime) = storage::save_todos_with_timestamp(&self.todos) {
            self.last_modified = mtime;
        }
        self.conflict_detected = false;
    }

    pub fn resolve_conflict_reload(&mut self) {
        // ファイルから再読み込み（ローカル変更を破棄）
        self.reload();
        self.conflict_detected = false;
    }
}
