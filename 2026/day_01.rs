//! https://adventofcode.com/2026/day/1
//! https://adventofcode.com/2026/day/1/input

use std::{
	fs::read_to_string,
	time::{Duration, Instant},
};

use utils::parsing::parse_lines;

type Parsed = Vec<usize>;

fn parse(input: &str) -> Parsed {
	parse_lines(input)
}

pub mod part1 {
	use std::collections::HashMap;

	use super::Parsed;

	pub fn solve(ids: Parsed) -> usize {
		let mut count = HashMap::new();
		for id in ids {
			*count.entry(id).or_insert(0) += 1;
		}
		let mut pairs: Vec<_> = count.into_iter().collect();
		pairs.sort_by_key(|(_, c)| *c);
		pairs[pairs.len() - 1].0 * pairs[pairs.len() - 2].0 * pairs[pairs.len() - 3].0
	}
}

pub mod part2 {
	use std::collections::HashMap;

	use super::Parsed;

	pub fn solve(ids: Parsed) -> usize {
		let mut count = HashMap::new();
		for id in ids {
			*count.entry(id).or_insert(0) += 1;
		}
		let mut pairs: Vec<_> = count.into_iter().collect();
		pairs.sort_by_key(|(_, c)| *c);
		pairs[0].0 * pairs[1].0 * pairs[2].0
	}
}

pub fn main(test: bool, verbose: bool) -> Duration {
	let test_input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"
	.to_owned();
	let puzzle_input = if test {
		test_input
	} else {
		read_to_string("../inputs/2026/day_01_input.txt").unwrap()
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
