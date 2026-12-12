use crate::storage::Storage;
use crate::task::{TaskInputKind, TaskPart};
use std::path::PathBuf;

pub struct FileStorage {
    path: PathBuf,
}

impl Storage for FileStorage {
    fn get_answer_for_task(
        &self,
        year: u16,
        day: u8,
        part: TaskPart,
        input_kind: TaskInputKind,
    ) -> Option<String> {
        self.read_answer_for_task(year, day, part, input_kind)
    }

    fn get_input_for_task(
        &self,
        year: u16,
        day: u8,
        part: TaskPart,
        kind: TaskInputKind,
    ) -> Option<String> {
        self.read_input_for_task(year, day, part, kind)
    }
}

impl FileStorage {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    fn read_answer_for_task(
        &self,
        year: u16,
        day: u8,
        part: TaskPart,
        input_kind: TaskInputKind,
    ) -> Option<String> {
        let p = self.path.join(format!(
            "{}-{}-{}-{}-answer.txt",
            year, day, part, input_kind
        ));
        self.read_raw_data(p)
    }
    fn read_input_for_task(
        &self,
        year: u16,
        day: u8,
        part: TaskPart,
        kind: TaskInputKind,
    ) -> Option<String> {
        let p = self
            .path
            .join(format!("{}-{}-{}-{}-input.txt", year, day, part, kind));
        self.read_raw_data(p)
    }

    fn read_raw_data(&self, path: PathBuf) -> Option<String> {
        if !path.exists() {
            return None;
        }

        Some(std::fs::read_to_string(path).unwrap())
    }
}
