use std::collections::HashMap;

use aoc::{DayResult, DaySolver};

pub struct Day;

impl DaySolver for Day {
  fn one(&self, input: &str) -> DayResult {
    let mut counts: HashMap<u16, usize> = HashMap::new();
    for line in input.lines() {
      let i = line.parse().unwrap();
      *counts.entry(i).or_insert(0) += 1;
    }
    let result: u32 = counts.iter()
      .filter(|&(_, &count)| count >= 6)
      .map(|(value, _)| *value as u32)
      .product();
    DayResult::success(result)
  }

  fn two(&self, input: &str) -> DayResult {
    let mut counts: HashMap<u16, usize> = HashMap::new();
    for line in input.lines() {
      let i = line.parse().unwrap();
      *counts.entry(i).or_insert(0) += 1;
    }
    let result: u32 = counts.iter()
      .filter(|&(_, &count)| count <= 2)
      .map(|(value, _)| *value as u32)
      .product();
    DayResult::success(result)
  }
}