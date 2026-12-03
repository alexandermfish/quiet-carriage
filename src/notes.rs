//! Temporary task data. No persistence or renderer dependencies.
#[derive(Debug)]
pub struct Todo {
    pub text: String,
    pub done: bool,
}
