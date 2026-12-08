use aoc::{DayResult, DaySolver};

pub struct Day;

fn parse_input(input: &str) -> (&str, usize, usize) {
	let mut lines = input.lines().filter_map(|l| l.split_once(": ")).map(|(_, s)| s);
	let seed = lines.next().unwrap();
	let start = lines.next().unwrap().parse().unwrap();
	let length = lines.next().unwrap().parse().unwrap();

	(seed, start, length)
}

fn char_at(seed: &str, mut index: usize) -> char {
	let length = seed.len();

	while index > length {
		let generated = index - length;

		let mut step = ((8 * generated + 1).isqrt() - 1) / 2;

		if step * (step + 1) / 2 < generated {
			step += 1;
		}

		let index_in_step = generated - step * (step - 1) / 2;

		index = 2 * step - index_in_step;
	}

	seed.chars().nth(index - 1).unwrap()
}

impl DaySolver for Day {
	fn one(&self, input: &str) -> DayResult {
		let (seed, start, length) = parse_input(input);

		let password: String = (0..length).map(|i| char_at(seed, start + i)).collect();

		DayResult::success(password)
	}

	fn two(&self, input: &str) -> DayResult {
		let (seed, start, length) = parse_input(input);

		let password: String = (0..length).map(|i| char_at(seed, 100000000000000 + start + i)).collect();

		DayResult::success(password)
	}
}
