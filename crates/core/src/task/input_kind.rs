use std::fmt::{Display, Formatter};

pub enum TaskInputKind {
    Live,
    Test,
}

impl Display for TaskInputKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskInputKind::Live => f.write_str("live"),
            TaskInputKind::Test => f.write_str("test"),
        }
    }
}