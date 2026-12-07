use std::collections::{HashMap, VecDeque};

use aoc::{DayResult, DaySolver};

type Id = [u8; 6];

type Pos = (i32, i32);

#[derive(Clone)]
enum Location {
	Pos(Pos),
	Offset(Id, Pos),
	Between(Id, Id),
}

fn parse_id(input: &str) -> Id {
	let mut id = [0; 6];
	id[..input.len()].copy_from_slice(input.as_bytes());
	id
}

fn parse_location(line: &str) -> Option<(Id, Location)> {
	let (id, loc) = line.split_once(" is ")?;

	let id = parse_id(id);

	if let Some(loc) = loc.strip_prefix("at ") {
		let (x, y) = loc.split_once(',')?;
		Some((id, Location::Pos((x.parse().ok()?, y.parse().ok()?))))
	} else if let Some(loc) = loc.strip_prefix("between ") {
		let (a, b) = loc.split_once(" and ")?;
		Some((id, Location::Between(parse_id(a), parse_id(b))))
	} else {
		let (offset, from) = loc.split_once(" from ")?;
		let (x, y) = offset.split_once(',')?;
		Some((id, Location::Offset(parse_id(from), (x.parse().ok()?, y.parse().ok()?))))
	}
}

pub struct Day;

impl DaySolver for Day {
	fn one(&self, input: &str) -> DayResult {
		let mut locations: HashMap<Id, Location> = input.lines()
			.filter_map(parse_location)
			.collect();

		let shovel = parse_id("SHOVEL");

		let mut resolve_queue = VecDeque::from([parse_id("SHOVEL")]);

		while let Some(to_resolve) = resolve_queue.pop_front() {
			let location = locations.get(&to_resolve).unwrap().clone();

			match location {
				Location::Pos(_) => continue,
				Location::Offset(from, offset) => {
					match locations.get(&from).unwrap().clone() {
						Location::Pos(from_pos) => {
							let pos = (from_pos.0 + offset.0, from_pos.1 + offset.1);
							locations.insert(to_resolve, Location::Pos(pos));
						},
						_ => {
							resolve_queue.push_front(to_resolve);
							resolve_queue.push_front(from);
						}
					}
				},
				Location::Between(a, b) => {
					let a_loc = locations.get(&a).unwrap().clone();
					let b_loc = locations.get(&b).unwrap().clone();

					match (a_loc, b_loc) {
						(Location::Pos(a_pos), Location::Pos(b_pos)) => {
							let pos = ((a_pos.0 + b_pos.0) / 2, (a_pos.1 + b_pos.1) / 2);
							locations.insert(to_resolve, Location::Pos(pos));
						},
						(Location::Pos(_), _) => {
							resolve_queue.push_front(to_resolve);
							resolve_queue.push_front(b);
						},
						(_, Location::Pos(_)) => {
							resolve_queue.push_front(to_resolve);
							resolve_queue.push_front(a);
						},
						_ => {
							resolve_queue.push_front(to_resolve);
							resolve_queue.push_front(b);
							resolve_queue.push_front(a);
						}
					}
				}
			}
		}

		match locations.get(&shovel) {
			Some(Location::Pos((x, y))) => DayResult::success(format!("{x},{y}")),
			_ => DayResult::Error("SHOVEL not found".into())
		}
	}

	fn two(&self, _: &str) -> DayResult {
		DayResult::Todo
	}
}
