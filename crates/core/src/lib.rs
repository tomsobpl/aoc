mod solution;
mod storage;
mod task;

pub use inventory;
pub use solution::{Registry, Solution, SolutionEntry, SolutionMetaData, solutions_registry};
pub use storage::{FileStorage, Storage};
pub use task::{Task, TaskInputKind, TaskPart, TaskResult};
