mod entry;
mod registry;

pub use entry::SolutionEntry;
pub use registry::{Registry, solutions_registry};

pub trait SolutionMetaData {
    fn year(&self) -> u16;
    fn day(&self) -> u8;
}

pub trait Solution: SolutionMetaData + Send + Sync {
    fn compute_part_one(&self, input: String) -> String;
    fn compute_part_two(&self, input: String) -> String;
}
