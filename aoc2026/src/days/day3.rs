use std::collections::HashSet;

use aoc::{DayResult, DaySolver};

const GRID_SIZE: usize = 141;

pub struct Day;

impl DaySolver for Day {
	fn one(&self, input: &str) -> DayResult {
		let mut points = HashSet::new();

		for (x, line) in input.lines().enumerate() {
			for (y, c) in line.chars().enumerate() {
				if c == '#' {
					points.insert((x, y));
				}
			}
		}

		let mut squares = 0;

		for &(x, y) in &points {
			for d in 1..=(GRID_SIZE - 1 - y.max(x)) {
				if points.contains(&(x, y + d))
					&& points.contains(&(x + d, y))
					&& points.contains(&(x + d, y + d)) {
					squares += 1;
				}
			}
		}

		DayResult::success(squares)
	}

	fn two(&self, input: &str) -> DayResult {
		let mut points = HashSet::new();

		for (x, line) in input.lines().enumerate() {
			for (y, c) in line.chars().enumerate() {
				if c == '#' {
					points.insert((x, y));
				}
			}
		}

		let mut squares = 0;

		for &(x, y) in &points {
			for dx in 0..=(GRID_SIZE - 1 - x) {
				for dy in 1..=(GRID_SIZE - 1 - y) {
					if dy > x { continue }

					if points.contains(&(x + dx, y + dy))
						&& points.contains(&(x + dx - dy, y + dx + dy))
						&& points.contains(&(x - dy, y + dx)) {
						squares += 1;
					}
				}
			}
		}

		DayResult::success(squares)
	}
}
