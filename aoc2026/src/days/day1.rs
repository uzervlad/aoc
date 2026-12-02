use aoc::{DayResult, DaySolver};

pub struct Day;

impl DaySolver for Day {
  fn one(&self, input: &str) -> DayResult {
    let mut freq = [0u8; 1000];
    let result: u32 = input.lines()
      .filter_map(|line| line.parse::<usize>().ok())
      .fold(&mut freq, |acc, x| {
        acc[x] += 1;
        acc
      })
      .iter().enumerate()
      .filter(|&(_, &count)| matches!(count, 6..=7))
      .map(|(value, _)| value as u32)
      .product();
    DayResult::success(result)
  }

  fn two(&self, input: &str) -> DayResult {
    let mut freq = [0u8; 1000];
    let result: u32 = input.lines()
      .filter_map(|line| line.parse::<usize>().ok())
      .fold(&mut freq, |acc, x| {
        acc[x] += 1;
        acc
      })
      .iter().enumerate()
      .filter(|&(_, &count)| matches!(count, 1..=2))
      .map(|(value, _)| value as u32)
      .product();
    DayResult::success(result)
  }
}