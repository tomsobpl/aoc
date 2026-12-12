use std::fmt::{Display, Formatter};

pub enum TaskResultStatus {
    Failed,
    Success,
}

impl Display for TaskResultStatus {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskResultStatus::Failed => f.write_str("failed"),
            TaskResultStatus::Success => f.write_str("success"),
        }
    }
}