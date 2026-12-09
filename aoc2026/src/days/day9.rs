use aoc::{DayResult, DaySolver};

pub struct Day;

// packs |-F7LJ
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TraceState(u8);

impl TraceState {
	// unknown state
	fn all() -> Self { Self(0b111111) }

	// directions
	fn up() -> Self { Self(0b100011) }
	fn down() -> Self { Self(0b101100) }
	fn left() -> Self { Self(0b010101) }
	fn right() -> Self { Self(0b011010) }

	fn flip_direction(self) -> Self {
		Self(
			(self.0 & 0b110000)
			| ((self.0 ^ 0b001111) & 0b001111)
		)
	}

	// collapsed state
	fn v() -> Self { Self(0b100000) }
	fn h() -> Self { Self(0b010000) }
	fn dr() -> Self { Self(0b001000) }
	fn dl() -> Self { Self(0b000100) }
	fn ur() -> Self { Self(0b000010) }
	fn ul() -> Self { Self(0b000001) }

	fn is_collapsed(self) -> bool { self.0.count_ones() == 1 }

	fn intersection(self, other: TraceState) -> Self { Self(self.0 & other.0) }
	fn difference(self, other: TraceState) -> Self { Self(self.0 & !other.0)}
	fn is_empty(self) -> bool { self.0 == 0 }

	fn cost(self) -> u64 {
		match self.0 {
			0b100000 => 2,
			0b010000 => 3,
			0b001000 => 5,
			0b000100 => 7,
			0b000010 => 11,
			0b000001 => 13,
			_ => 0,
		}
	}
}

impl std::fmt::Display for TraceState {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{:06b}", self.0)
	}
}

#[derive(Debug, Clone, Copy)]
enum CellState {
	Obstruction,
	Damaged(TraceState),
	Trace(TraceState),
}

impl std::fmt::Display for CellState {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", match self {
			Self::Obstruction => '#',
			Self::Damaged(_) => '.',
			Self::Trace(t) => match t.0 {
				0b100000 => '|',
				0b010000 => '-',
				0b001000 => 'F',
				0b000100 => '7',
				0b000010 => 'L',
				0b000001 => 'J',
				_ => unreachable!("unrecognized trace {}", t),
			}
		})
	}
}

macro_rules! collapse {
	($grid:ident, $x:expr, $y:expr, $states:expr, $s:tt) => {
		if let Some(CellState::Damaged($s)) = $grid.get_mut($x, $y) {
			*$s = $states
		}
	};
	($grid:ident, $x:expr, $y:expr, $states:expr) => {
		collapse!($grid, $x, $y, $states, asdf);
	}
}

impl DaySolver for Day {
	fn one(&self, input: &str) -> DayResult {
		let mut grid = aoc::grid::Grid::from(input)
			.map(|ch| match ch {
				b'#' => CellState::Obstruction,
				b'.' => CellState::Damaged(TraceState::all()),
				b'|' => CellState::Trace(TraceState::v()),
				b'-' => CellState::Trace(TraceState::h()),
				b'F' => CellState::Trace(TraceState::dr()),
				b'7' => CellState::Trace(TraceState::dl()),
				b'L' => CellState::Trace(TraceState::ur()),
				b'J' => CellState::Trace(TraceState::ul()),
				_ => unreachable!()
			});

		collapse!(grid, 0, 0, TraceState::dr());
		collapse!(grid, grid.size - 1, 0, TraceState::dl());
		collapse!(grid, 0, grid.size - 1, TraceState::ur());
		collapse!(grid, grid.size - 1, grid.size - 1, TraceState::ul());

		for i in 1..(grid.size - 1) {
			collapse!(grid, i, 0, s.difference(TraceState::up()), s);
			collapse!(grid, i, grid.size - 1, s.difference(TraceState::down()), s);
			collapse!(grid, 0, i, s.difference(TraceState::left()), s);
			collapse!(grid, grid.size - 1, i, s.difference(TraceState::right()), s);
		}

		loop {
			let mut total_collapsed = 0usize;
			let mut total_shrunk = 0usize;

			for y in 0..grid.size {
				for x in 0..grid.size {
					let Some(CellState::Damaged(mut states)) = grid.get(x, y).copied() else {
						continue
					};

					let states_before = states;

					for (neighbor, direction) in [
						(grid.get(x, y - 1), TraceState::up()),
						(grid.get(x + 1, y), TraceState::right()),
						(grid.get(x, y + 1), TraceState::down()),
						(grid.get(x - 1, y), TraceState::left()),
					] {
						match neighbor {
							Some(CellState::Trace(s)) => {
								if !s.intersection(direction.flip_direction()).is_empty() {
									states = states.intersection(direction);
								} else {
									states = states.difference(direction);
								}
							},
							Some(CellState::Obstruction) => {
								states = states.difference(direction);
							},
							_ => {}
						}
					}

					if states.is_empty() {
						return DayResult::Error(format!("cell ({x},{y}) collapsed into an impossible state"));
					}

					if states.intersection(states_before) != states { total_shrunk += 1 }

					if states.is_collapsed() {
						*grid.get_mut(x, y).unwrap() = CellState::Trace(states);
						total_collapsed += 1;
					} else {
						*grid.get_mut(x, y).unwrap() = CellState::Damaged(states);
					}
				}
			}

			if total_shrunk == 0 && total_collapsed == 0 {
				break;
			}
		}

		let mut micros = 0u64;

		for x in 0..grid.size {
			for y in 0..grid.size {
				if let Some(CellState::Trace(trace)) = grid.get(x, y) {
					micros += trace.cost() * (1 + y + x * 1000) as u64;
				}
			}
		}

		DayResult::success(micros)
	}

	fn two(&self, _: &str) -> DayResult {
		DayResult::Todo
	}
}
