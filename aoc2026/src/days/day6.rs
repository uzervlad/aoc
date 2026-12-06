use std::collections::{HashMap, HashSet, VecDeque};

use aoc::{DayResult, DaySolver};

pub struct Day;

impl DaySolver for Day {
	fn one(&self, input: &str) -> DayResult {
		let mut wires: HashMap<u16, HashSet<u16>> = HashMap::new();

		for line in input.lines() {
			let (from, to) = line.split_once('-').unwrap();
			let from = from.parse().unwrap();
			let to: HashSet<u16> = to.split(',').map(str::parse).map(Result::unwrap).collect();
			for &i in &to {
				wires.entry(i)
					.or_default()
					.insert(from);
			}
			wires.entry(from)
				.or_default()
				.extend(to);
		}

		let corners: Vec<u16> = wires.iter()
			.filter(|(_, wires)| wires.len() == 2)
			.map(|(id, _)| *id)
			.collect();

		assert_eq!(corners.len(), 4);

		let mut corner_distances: HashMap<u16, [usize; 4]> = HashMap::new();

		for (idx, &corner) in corners.iter().enumerate() {
			let mut visited = HashSet::new();
			visited.insert(corner);

			let mut queue: VecDeque<_> = VecDeque::from([(corner, 0usize)]);

			while let Some((lamp, dist)) = queue.pop_front() {
				corner_distances.entry(lamp).or_default()[idx] += dist;

				for connected in wires.get(&lamp).unwrap().iter() {
					if visited.insert(*connected) {
						queue.push_back((*connected, dist + 1));
					}
				}
			}
		}

		let equidistant_lamp = *corner_distances.iter()
			.find(|(_, ds)| ds[0] == ds[1] && ds[1] == ds[2] && ds[2] == ds[3])
			.unwrap().0;

		DayResult::success(equidistant_lamp)
	}

	fn two(&self, _: &str) -> DayResult {
		DayResult::Todo
	}
}
