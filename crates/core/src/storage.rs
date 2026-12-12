use crate::task::{TaskInputKind, TaskPart};

mod file;
mod sqlite;

pub use file::FileStorage;

pub trait Storage {
    fn get_answer_for_task(
        &self,
        year: u16,
        day: u8,
        part: TaskPart,
        input_kind: TaskInputKind,
    ) -> Option<String>;
    fn get_input_for_task(
        &self,
        year: u16,
        day: u8,
        part: TaskPart,
        kind: TaskInputKind,
    ) -> Option<String>;
}
