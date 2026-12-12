use aoc_core::Solution;
use aoc_macros::solution;
use std::collections::HashMap;

#[solution(year = 2026, day = 1)]
pub struct Day01;

impl Day01 {
    fn get_aggregated_ids(&self, input: String) -> Vec<(usize, usize)> {
        let ints = &input
            .lines()
            .map(|l| l.parse::<usize>().unwrap())
            .collect::<Vec<_>>();

        let mut counts: HashMap<usize, usize> = HashMap::new();

        for i in ints {
            *counts.entry(*i).or_default() += 1;
        }

        HashMap::into_iter(counts).collect()
    }
}

//Trait SolutionMetaData is auto implemented inside macro
//noinspection RsSuperTraitIsNotImplemented
impl Solution for Day01 {
    fn compute_part_one(&self, input: String) -> String {
        let mut ids = self.get_aggregated_ids(input);
        ids.sort_by(|a, b| b.1.cmp(&a.1));

        ids.iter()
            .take(3)
            .map(|(i, _)| i)
            .product::<usize>()
            .to_string()
    }

    fn compute_part_two(&self, input: String) -> String {
        let mut ids = self.get_aggregated_ids(input);
        ids.sort_by(|a, b| a.1.cmp(&b.1));

        ids.iter()
            .take(3)
            .map(|(i, _)| i)
            .product::<usize>()
            .to_string()
    }
}
