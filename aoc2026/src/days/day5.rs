use aoc::{DayResult, DaySolver};

pub struct Day;

#[derive(Clone, Copy)]
enum Button {
	Input(u32),
	Mul(u32),
	Div(u32),
	Swap(u32, u32),
	Octal,
	Backspace,
}

impl Button {
	fn press(&self, mut v: u32) -> u32 {
		match self {
			Button::Input(d) => {
				v = v * 10 + d;
			},
			Button::Mul(m) => {
				v *= m;
			},
			Button::Div(d) => {
				v /= d;
			},
			Button::Swap(a, b) => {
				let mut new = 0;
				let mut mult = 1;
				let mut temp = v;

				loop {
					let d = temp % 10;
					let nd = if d == *a { *b } else { d };
					new += nd * mult;
					mult *= 10;
					temp /= 10;

					if temp == 0 { break }
				}

				v = new;
			},
			Button::Octal => {
				let mut octal = 0;
				let mut mult = 1;
				let mut temp = v;

				while temp > 0 {
					octal += (temp % 8) * mult;
					temp /= 8;
					mult *= 10;
				}

				v = octal;
			},
			Button::Backspace => {
				v /= 10;
			},
		}

		v
	}
}

fn parse_button(s: &str) -> Button {
	let s = s.trim_start_matches('[').trim_end_matches(']');

	if let Some(s) = s.strip_prefix('*') {
		Button::Mul(s.parse().unwrap())
	} else if let Some(s) = s.strip_prefix('/') {
		Button::Div(s.parse().unwrap())
	} else if let Some((a, b)) = s.split_once("->") {
		let a = a.parse().unwrap();
		let b = b.parse().unwrap();
		Button::Swap(a, b)
	} else if s == "oct" {
		Button::Octal
	} else if s == "bksp" {
		Button::Backspace
	} else {
		Button::Input(s.parse().unwrap())
	}
}

impl DaySolver for Day {
	fn one(&self, input: &str) -> DayResult {
		let buttons = input.trim().split_whitespace().map(parse_button).collect::<Vec<_>>();

		let mut nums = [false; 10000];
		let mut sum = 0u32;

		for len in 1..=3 {
			let combinations = buttons.len().pow(len);
			for mut i in 0..combinations {
				let mut sequence = vec![];

				for _ in 0..len {
					sequence.push(buttons[i % buttons.len()]);
					i /= buttons.len();
				}

				let mut value = 0;

				for button in sequence {
					value = button.press(value);
				}

				if !nums[value as usize] {
					nums[value as usize] = true;
					sum += value;
				}
			}
		}

		DayResult::success(sum)
	}

	fn two(&self, input: &str) -> DayResult {
		let buttons = input.trim().split_whitespace().map(parse_button).collect::<Vec<_>>();

		let mut nums = [false; 10000];

		let mut starts = vec![0u32];
		let mut sum = 0u32;

		while let Some(value) = starts.pop() {
			for b in &buttons {
				let result = b.press(value);
				if result > 9999 { continue }
				if !nums[result as usize] {
					nums[result as usize] = true;
					sum += result;
					starts.push(result);
				}
			}
		}

		DayResult::success(sum)
	}
}
