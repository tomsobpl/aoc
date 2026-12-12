use std::time::Duration;
use crate::{TaskInputKind, TaskPart};
use crate::task::result_status::TaskResultStatus;

pub struct TaskResult {
    pub year: u16,
    pub day: u8,
    pub part: TaskPart,
    pub input_kind: TaskInputKind,
    pub computation_duration: Option<Duration>,
    pub computation_status: TaskResultStatus,
    pub computation_result: Option<String>,
}
