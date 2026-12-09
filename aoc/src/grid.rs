use std::slice::Iter;

pub struct GridIterator<'a> {
	bytes: Iter<'a, u8>,
	x: i32,
	y: i32,
	size: i32,
}

impl<'a> GridIterator<'a> {
	pub fn new(bytes: &'a [u8]) -> Self {
		GridIterator {
			bytes: bytes.iter(),
			x: 0,
			y: 0,
			size: 0,
		}
	}

	pub fn size(&self) -> i32 {
		self.size
	}
}

type GridItem = (i32, i32, u8);

impl Iterator for &mut GridIterator<'_> {
	type Item = GridItem;

	fn next(&mut self) -> Option<Self::Item> {
		let Some(byte) = self.bytes.next() else {
			return None;
		};

		match byte {
			b'\n' => {
				self.size = self.size.max(self.x + 1);
				self.y += 1;
				self.x = 0;
				self.next()
			}
			b'\r' => self.next(),
			ch => {
				self.x += 1;
				Some((self.x - 1, self.y, *ch))
			}
		}
	}
}

#[derive(Debug)]
pub struct Grid<T: std::fmt::Debug> {
	grid: Vec<T>,
	pub size: i32,
}

impl<T: std::fmt::Debug> Grid<T> {
	pub fn get(&self, x: i32, y: i32) -> Option<&T> {
		if x < 0 || y < 0 || x >= self.size || y >= self.size {
			None
		} else {
			self.grid.get((y * self.size + x) as usize)
		}
	}

	pub fn get_mut(&mut self, x: i32, y: i32) -> Option<&mut T> {
		if x < 0 || y < 0 || x >= self.size || y >= self.size {
			None
		} else {
			self.grid.get_mut((y * self.size + x) as usize)
		}
	}

	fn push(&mut self, item: T) {
		self.grid.push(item);
	}
}

impl<T: std::fmt::Debug + std::fmt::Display> std::fmt::Display for Grid<T> {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for y in 0..self.size {
			for x in 0..self.size {
				write!(f, "{}", self.grid[(y * self.size + x) as usize])?
			}
			writeln!(f)?;
		}
		Ok(())
	}
}

impl<U: std::fmt::Debug> Grid<U> {
	pub fn map<T: std::fmt::Debug, F: FnMut(U) -> T>(self, f: F) -> Grid<T> {
		Grid {
			grid: self.grid.into_iter().map(f).collect(),
			size: self.size
		}
	}
} 

impl From<&str> for Grid<u8> {
	fn from(value: &str) -> Self {
		GridIterator::new(value.as_bytes()).collect()
	}
}

impl FromIterator<GridItem> for Grid<u8> {
	fn from_iter<I: IntoIterator<Item = GridItem>>(iter: I) -> Self {
		let mut grid = Grid {
			grid: Vec::new(),
			size: 0,
		};
		for (x, _, ch) in iter {
			grid.push(ch);
			grid.size = grid.size.max(x + 1);
		}
		grid
	}
}
