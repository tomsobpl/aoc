use crate::Solution;

pub struct SolutionEntry {
    pub year: u16,
    pub day: u8,
    pub make: fn() -> Box<dyn Solution>,
}

inventory::collect!(SolutionEntry);
