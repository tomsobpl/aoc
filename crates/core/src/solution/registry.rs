use std::collections::HashMap;
use std::sync::LazyLock;
use crate::Solution;
use crate::solution::entry::SolutionEntry;

static REGISTRY: LazyLock<Registry> = LazyLock::new(build_registry);

pub fn solutions_registry() -> &'static Registry {
    &REGISTRY
}

pub struct Registry {
    solutions: HashMap<(u16, u8), Box<dyn Solution>>,
}

impl Registry {
    pub fn new() -> Self {
        Self { solutions: HashMap::new() }
    }

    pub fn add(&mut self, year: u16, day: u8, solution: Box<dyn Solution>) -> Option<Box<dyn Solution>> {
        self.solutions.insert((year, day), solution)
    }

    pub fn get(&self, year: u16, day: u8) -> Option<&dyn Solution> {
        self.solutions.get(&(year, day)).map(|s| s.as_ref())
    }
}

pub fn build_registry() -> Registry {
    let mut r = Registry::new();

    for e in inventory::iter::<SolutionEntry> {
        let prev = r.add(e.year, e.day, (e.make)());
        assert!(prev.is_none(), "duplicate solution for {} day {}", e.year, e.day);
    }

    r
}
