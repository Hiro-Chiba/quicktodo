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
