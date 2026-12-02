use aoc::{DayResult, DaySolver};

pub struct Day;

impl DaySolver for Day {
  fn one(&self, input: &str) -> DayResult {
    let mut cur = 0;
    let mut steps = 0;
    for ch in input.bytes() {
      let next = match ch {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
      };
      let steps_taken = match (next + 6 - cur) % 6 {
        0 => 6,
        n => n,
      };
      steps += steps_taken;
      cur = next;
    }
    DayResult::success(steps)
  }

  fn two(&self, input: &str) -> DayResult {
    DayResult::success(input.len() * 6 - 5)
  }
}