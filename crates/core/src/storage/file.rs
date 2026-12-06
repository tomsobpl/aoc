use crate::storage::Storage;
use crate::task::{TaskInputKind, TaskPart};
use std::path::PathBuf;

pub struct FileStorage {
    path: PathBuf,
}

impl Storage for FileStorage {
    fn get_answer_for_task(&self, year: u16, day: u8, part: TaskPart) -> Option<String> {
        Some(self.read_answer_for_task(year, day, part))
    }

    fn get_input_for_task(
        &self,
        year: u16,
        day: u8,
        part: TaskPart,
        kind: TaskInputKind,
    ) -> Option<String> {
        Some(self.read_input_for_task(year, day, part, kind))
    }
}

impl FileStorage {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    fn read_answer_for_task(&self, year: u16, day: u8, part: TaskPart) -> String {
        let p = self
            .path
            .join(format!("{}-{}-{}-answer.txt", year, day, part));
        self.read_raw_data(p)
    }
    fn read_input_for_task(
        &self,
        year: u16,
        day: u8,
        part: TaskPart,
        kind: TaskInputKind,
    ) -> String {
        let p = self
            .path
            .join(format!("{}-{}-{}-{}-input.txt", year, day, part, kind));
        self.read_raw_data(p)
    }

    fn read_raw_data(&self, path: PathBuf) -> String {
        std::fs::read_to_string(path).unwrap()
    }
}
