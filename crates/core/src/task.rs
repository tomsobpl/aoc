use crate::Storage;
use crate::solution::Solution;
use std::time::Instant;

mod input_kind;
mod part;
mod result;
mod result_status;

use crate::task::result_status::TaskResultStatus;
pub use input_kind::TaskInputKind;
pub use part::TaskPart;
pub use result::TaskResult;

pub struct Task<'a> {
    solution: &'a dyn Solution,
    storage: &'a dyn Storage,
}

impl<'a> Task<'a> {
    fn computation_matrix(&self) -> Vec<(TaskPart, TaskInputKind)> {
        Vec::from([
            (TaskPart::One, TaskInputKind::Test),
            (TaskPart::One, TaskInputKind::Live),
            (TaskPart::Two, TaskInputKind::Test),
            (TaskPart::Two, TaskInputKind::Live),
        ])
    }

    fn compute_task(&self, part: TaskPart, input_kind: TaskInputKind) -> TaskResult {
        let known_answer = self.storage.get_answer_for_task(
            self.solution.year(),
            self.solution.day(),
            part,
            input_kind,
        );

        let task_input = self.storage.get_input_for_task(
            self.solution.year(),
            self.solution.day(),
            part,
            input_kind,
        );

        if task_input.is_none() {
            return self.get_failed_result(part, input_kind);
        };

        let mut computation_status = TaskResultStatus::Success;

        let computation_start = Instant::now();
        let computation_result = Some(match part {
            TaskPart::One => self.solution.compute_part_one(task_input.unwrap()),
            TaskPart::Two => self.solution.compute_part_two(task_input.unwrap()),
        });
        let computation_duration = Some(computation_start.elapsed());

        if known_answer.is_some() {
            computation_status = match known_answer == computation_result {
                true => TaskResultStatus::Success,
                false => TaskResultStatus::Failed,
            };
        }

        TaskResult {
            year: self.solution.year(),
            day: self.solution.day(),
            part,
            input_kind,
            computation_duration,
            computation_status,
            computation_result,
        }
    }

    fn get_failed_result(&self, part: TaskPart, input_kind: TaskInputKind) -> TaskResult {
        TaskResult {
            year: self.solution.year(),
            day: self.solution.day(),
            part,
            input_kind,
            computation_duration: None,
            computation_status: TaskResultStatus::Failed,
            computation_result: None,
        }
    }

    pub fn new(solution: &'a dyn Solution, storage: &'a impl Storage) -> Self {
        Task { solution, storage }
    }

    pub fn solve(&self) -> Vec<TaskResult> {
        let mut results = Vec::<TaskResult>::new();

        for (part, kind) in self.computation_matrix() {
            let result = self.compute_task(part, kind);
            results.push(result);
        }

        results
    }
}
