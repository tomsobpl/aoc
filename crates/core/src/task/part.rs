use std::fmt::{Display, Formatter};

#[derive(Debug, PartialEq)]
#[repr(u8)]
pub enum TaskPart {
    One = 1,
    Two = 2,
}

impl Display for TaskPart {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskPart::One => f.write_str("1"),
            TaskPart::Two => f.write_str("2"),
        }
    }
}

impl TryFrom<u8> for TaskPart {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(TaskPart::One),
            2 => Ok(TaskPart::Two),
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
        assert_eq!(TaskPart::One as u8, 1);
        assert_eq!(TaskPart::Two as u8, 2);
    }

    #[test]
    fn display_text() {
        assert_eq!(TaskPart::One.to_string(), "1");
        assert_eq!(format!("{}", TaskPart::Two), "2");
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
        assert!(TaskPart::try_from(9).is_err());
    }

    #[test]
    fn try_from_valid() {
        assert_eq!(TaskPart::try_from(1), Ok(TaskPart::One));
    }
}
