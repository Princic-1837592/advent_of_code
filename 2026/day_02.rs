//! https://adventofcode.com/2026/day/2
//! https://adventofcode.com/2026/day/2/input

use std::{
	fs::read_to_string,
	ops::Sub,
	time::{Duration, Instant},
};

use utils::parsing::parse_chars;

type Parsed = Vec<Waypoint>;

#[derive(Debug, Copy, Clone, Hash, Eq, PartialEq)]
pub enum Waypoint {
	R,
	O,
	Y,
	G,
	B,
	V,
}

impl From<char> for Waypoint {
	fn from(value: char) -> Self {
		match value {
			'r' => Self::R,
			'o' => Self::O,
			'y' => Self::Y,
			'g' => Self::G,
			'b' => Self::B,
			_v => Self::V,
		}
	}
}

impl Sub for Waypoint {
	type Output = usize;

	fn sub(self, rhs: Self) -> Self::Output {
		if self as usize == rhs as usize {
			6
		} else {
			(rhs as usize + 6 - self as usize) % 6
		}
	}
}

fn parse(input: &str) -> Parsed {
	parse_chars(input)
}

pub mod part1 {
	use super::{Parsed, Waypoint};

	pub fn solve(waypoints: Parsed) -> usize {
		let mut current = Waypoint::R;
		let mut steps = 0;
		for wp in waypoints {
			steps += current - wp;
			current = wp;
		}
		steps
	}
}

pub mod part2 {
	use std::collections::HashMap;

	use super::{Parsed, Waypoint};

	pub fn solve(waypoints: Parsed) -> usize {
		let mut count = HashMap::new();
		for wp in waypoints {
			*count.entry(wp).or_insert(0) += 1;
		}
		let mut current = Waypoint::R;
		let mut steps = 0;
		if let Some(count) = count.get(&Waypoint::R) {
			steps += 6 * count;
		}
		for wp in [
			Waypoint::V,
			Waypoint::B,
			Waypoint::G,
			Waypoint::Y,
			Waypoint::O,
		] {
			if let Some(count) = count.get(&wp) {
				steps += current - wp + 6 * (count - 1);
				current = wp;
			}
		}
		steps
	}
}

pub fn main(test: bool, verbose: bool) -> Duration {
	let test_input = "groovyyoyo".to_owned();
	let puzzle_input = if test {
		test_input
	} else {
		read_to_string("../inputs/2026/day_02_input.txt").unwrap()
	};

	let mut total = Duration::default();

	let start = Instant::now();
	let parsed = parse(&puzzle_input);
	let elapsed = start.elapsed();
	if verbose {
		println!("Parsed in {:?}", elapsed);
		total += elapsed;
	}

	let start = Instant::now();
	let result = part1::solve(parsed.clone());
	let elapsed = start.elapsed();
	println!("{}", result);
	println!("First part in {:?}", elapsed);
	total += elapsed;

	let start = Instant::now();
	let result = part2::solve(parsed);
	let elapsed = start.elapsed();
	println!("{}", result);
	println!("Second part in {:?}", elapsed);
	total += elapsed;

	if verbose {
		println!("Total {:?}", total);
	}
	total
}
