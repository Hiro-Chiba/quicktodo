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
