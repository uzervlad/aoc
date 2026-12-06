use std::collections::{HashMap, HashSet, VecDeque};

use aoc::{DayResult, DaySolver};

pub struct Day;

type Coord = (i32, i32);
type Rotation = (i32, i32, i32, i32);

const ROTATIONS: [Rotation; 8] = [
	(1, 0, 0, 1),
	(1, 0, 0, -1),
	(-1, 0, 0, 1),
	(-1, 0, 0, -1),
	(0,  1, 1, 0),
	(0, -1, 1, 0),
	(0,  1, -1, 0),
	(0, -1, -1, 0),
];

fn subtract(a: Coord, b: Coord) -> Coord {
	(a.0 - b.0, a.1 - b.1)
}

fn rotate(
	(x, y): Coord,
	(a, b, c, d): Rotation
) -> Coord {
	(a * x + b * y, c * x + d * y)
}

fn transform(
	c: Coord,
	r: Rotation,
	t: Coord,
) -> Coord {
	let c = rotate(c, r);

	(c.0 + t.0, c.1 + t.1)
}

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

	fn two(&self, input: &str) -> DayResult {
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

		let n = corner_distances.get(&corners[0]).unwrap().iter().sum::<usize>() as i32 / 4;

		let corner_adj: usize = {
			let distances = corner_distances.get(&corners[0]).unwrap();
			if distances[1] > distances[2] {
				2
			} else {
				1
			}
		};

		let lamp_to_local = |l: u16| {
			let distances = corner_distances.get(&l).unwrap();
			let da = distances[0] as i32;
			let db = distances[corner_adj] as i32;
			(
				(da - db + n) / 2,
				(da + db - n) / 2,
			)
		};

		let local = [1, 2, 3].map(lamp_to_local);

		let expected = [
			(47, 30),
			(29, 59),
			(56, 35),
		];

		let delta_a = subtract(local[1], local[0]);
		let delta_b = subtract(local[2], local[0]);

		let expected_a = subtract(expected[1], expected[0]);
		let expected_b = subtract(expected[2], expected[0]);

		let rotation = *ROTATIONS
			.iter()
			.find(|&&m|
				rotate(delta_a, m) == expected_a
					&& rotate(delta_b, m) == expected_b
			)
			.unwrap();

		let rotated = rotate(local[0], rotation);

		let translation = (
			expected[0].0 - rotated.0,
			expected[0].1 - rotated.1
		);

		let (x, y) = transform(lamp_to_local(2026), rotation, translation);

		DayResult::success(format!("{x},{y}"))
	}
}
