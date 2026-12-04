use std::collections::HashSet;

use aoc::{DayResult, DaySolver};

pub struct Day;

impl DaySolver for Day {
	fn one(&self, input: &str) -> DayResult {
		let mut instructions = 0usize;

		for line in input.lines().map(str::as_bytes) {
			let mut unique_colors = HashSet::new();
			let mut colors = vec![];
			for (i, &b) in line.iter().enumerate() {
				match b {
					b'r' | b'o' | b'y' | b'g' | b'b' | b'v' => {
						unique_colors.insert(b);
						colors.push((b, i));
					},
					_ => {}
				}
			}

			'period:
			for i in unique_colors.len().max(1)..=input.len() {
				let mut period = vec![0; i];
				for &(c, j) in &colors {
					if period[j % i] != 0 && period[j % i] != c {
						continue 'period;
					}
					period[j % i] = c;
				}

				instructions += i;
				break;
			}
		}

		DayResult::success(instructions)
	}

	fn two(&self, input: &str) -> DayResult {
		let mut idx = 0;
		let mut unique_colors = HashSet::new();
		let mut colors = vec![];

		for &b in input.as_bytes() {
			match b {
				b'r' | b'o' | b'y' | b'g' | b'b' | b'v' => {
					unique_colors.insert(b);
					colors.push((b, idx));
					idx += 1;
				},
				b'?' => idx += 1,
				_ => {}
			}
		}

		'period:
		for i in unique_colors.len().max(1)..=input.len() {
			let mut period = vec![0; i];
			for &(c, j) in &colors {
				if period[j % i] != 0 && period[j % i] != c {
					continue 'period;
				}
				period[j % i] = c;
			}

			return DayResult::success(i);
		}

		DayResult::Error("no period found?".into())
	}
}
