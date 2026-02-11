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
    pub input_mode: InputMode,
    pub input_buffer: String,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        let todos = storage::load_todos().unwrap_or_default();
        Self {
            todos,
            selected: 0,
            input_mode: InputMode::Normal,
            input_buffer: String::new(),
            should_quit: false,
        }
    }

    pub fn move_up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if !self.todos.is_empty() && self.selected < self.todos.len() - 1 {
            self.selected += 1;
        }
    }

    pub fn toggle_selected(&mut self) {
        if let Some(todo) = self.todos.get_mut(self.selected) {
            todo.toggle();
            self.save();
        }
    }

    pub fn delete_selected(&mut self) {
        if !self.todos.is_empty() {
            self.todos.remove(self.selected);
            if self.selected >= self.todos.len() && self.selected > 0 {
                self.selected -= 1;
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
        if let Ok(todos) = storage::load_todos() {
            let old_len = self.todos.len();
            self.todos = todos;

            if self.selected >= self.todos.len() && !self.todos.is_empty() {
                self.selected = self.todos.len() - 1;
            } else if self.todos.is_empty() {
                self.selected = 0;
            }

            if self.todos.len() > old_len {
                self.selected = self.todos.len() - 1;
            }
        }
    }

    fn save(&self) {
        let _ = storage::save_todos(&self.todos);
    }
}
