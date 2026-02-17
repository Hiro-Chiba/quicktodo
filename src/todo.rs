pub const MAX_TEXT_LENGTH: usize = 1000;
pub const MAX_TODOS: usize = 10_000;

#[derive(Clone, Debug)]
pub struct Todo {
    pub text: String,
    pub completed: bool,
    pub important: bool,
}

impl Todo {
    pub fn new(text: String) -> Self {
        Self {
            text,
            completed: false,
            important: false,
        }
    }

    pub fn toggle(&mut self) {
        self.completed = !self.completed;
    }

    pub fn toggle_important(&mut self) {
        self.important = !self.important;
    }
}

#[cfg(test)]
impl Todo {
    pub fn test(text: &str) -> Self {
        Self {
            text: text.to_string(),
            completed: false,
            important: false,
        }
    }
    pub fn test_full(text: &str, completed: bool, important: bool) -> Self {
        Self {
            text: text.to_string(),
            completed,
            important,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_initializes_as_incomplete_and_not_important() {
        let todo = Todo::new("sample".to_string());
        assert_eq!(todo.text, "sample");
        assert!(!todo.completed);
        assert!(!todo.important);
    }

    #[test]
    fn toggle_methods_flip_flags() {
        let mut todo = Todo::new("sample".to_string());
        todo.toggle();
        assert!(todo.completed);
        todo.toggle_important();
        assert!(todo.important);
        todo.toggle();
        assert!(!todo.completed);
        todo.toggle_important();
        assert!(!todo.important);
    }
}
