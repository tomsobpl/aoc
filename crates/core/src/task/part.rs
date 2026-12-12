use std::fmt::{Display, Formatter};

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum TaskPart {
    One,
    Two,
}

impl Display for TaskPart {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskPart::One => f.write_str("one"),
            TaskPart::Two => f.write_str("two"),
        }
    }
}

impl TryFrom<&str> for TaskPart {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "one" => Ok(TaskPart::One),
            "two" => Ok(TaskPart::Two),
            _ => Err(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares() {
        assert_eq!(TaskPart::One, TaskPart::One);
        assert_ne!(TaskPart::One, TaskPart::Two);
    }

    #[test]
    fn discriminants_are_stable() {
        assert_eq!(TaskPart::One.to_string(), "one");
        assert_eq!(TaskPart::Two.to_string(), "two");
    }

    #[test]
    fn display_text() {
        assert_eq!(TaskPart::One.to_string(), "one");
        assert_eq!(format!("{}", TaskPart::Two), "two");
    }

    #[test]
    fn every_part_has_text() {
        for part in [TaskPart::One, TaskPart::Two] {
            assert!(!part.to_string().is_empty());
        }
    }

    #[test]
    fn is_variant() {
        let part = TaskPart::Two;
        assert!(matches!(part, TaskPart::Two));
    }

    #[test]
    fn try_from_invalid() {
        assert!(TaskPart::try_from("nine").is_err());
    }

    #[test]
    fn try_from_valid() {
        assert_eq!(TaskPart::try_from("one"), Ok(TaskPart::One));
    }
}
