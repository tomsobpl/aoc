use crate::Storage;
use crate::solution::Solution;

mod input_kind;
mod part;
mod result;

pub use input_kind::TaskInputKind;
pub use part::TaskPart;
use crate::task::result::TaskResult;

pub struct Task<'a> {
    solution: &'a dyn Solution,
    storage: &'a dyn Storage,
}

impl<'a> Task<'a> {
    pub fn new(solution: &'a dyn Solution, storage: &'a impl Storage) -> Self {
        Task { solution, storage }
    }

    pub fn solve(&self) -> Vec<TaskResult> {
        let mut results = Vec::new();

        self.solution.compute_part_one("xxx".to_string());
        self.solution.compute_part_two("xxx".to_string());

        results
    }
}
