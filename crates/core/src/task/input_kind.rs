use std::fmt::{Display, Formatter};

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum TaskInputKind {
    Live,
    Test,
}

impl TaskInputKind {
    pub fn is_test(self) -> bool {
        self == TaskInputKind::Test
    }
}

impl Display for TaskInputKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskInputKind::Live => f.write_str("live"),
            TaskInputKind::Test => f.write_str("test"),
        }
    }
}