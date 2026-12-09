//! https://adventofcode.com/2026/day/8
//! https://adventofcode.com/2026/day/8/input

use std::{
	fs::read_to_string,
	time::{Duration, Instant},
};

type Parsed = (Vec<char>, usize, usize);

fn parse(input: &str) -> Parsed {
	let mut lines = input.lines();
	(
		lines
			.next()
			.unwrap()
			.split_whitespace()
			.nth(1)
			.unwrap()
			.chars()
			.collect(),
		lines
			.next()
			.unwrap()
			.split_whitespace()
			.nth(2)
			.unwrap()
			.parse()
			.unwrap(),
		lines
			.next()
			.unwrap()
			.split_whitespace()
			.nth(2)
			.unwrap()
			.parse()
			.unwrap(),
	)
}

fn resolve_char(seed: &Vec<char>, pos: usize) -> char {
	let nth_step = ((((1 + 8 * (pos - seed.len())) as f32).sqrt() - 1.0) / 2.0).ceil() as usize;
	let chars_needed = 2 * nth_step - 1;
	let nth_step_offset = (nth_step * (nth_step - 1)) / 2 + seed.len() + 1;
	let password_offset = pos - nth_step_offset + 1;
	let original_password_offset = chars_needed - password_offset + 1;
	if original_password_offset <= seed.len() {
		seed[original_password_offset - 1]
	} else {
		resolve_char(seed, original_password_offset)
	}
}

pub mod part1 {
	use super::{resolve_char, Parsed};

	pub fn solve((seed, start, pass_len): Parsed) -> String {
		(start..start + pass_len)
			.map(|i| resolve_char(&seed, i))
			.collect()
	}
}

pub mod part2 {
	use super::{resolve_char, Parsed};

	pub fn solve((seed, start, pass_len): Parsed) -> String {
		let start = start + 100000000000000;
		(start..start + pass_len)
			.map(|i| resolve_char(&seed, i))
			.collect()
	}
}

pub fn main(test: bool, verbose: bool) -> Duration {
	let test_input = "Seed: abcde
Password start: 60
Password length: 8
"
	.to_owned();
	let puzzle_input = if test {
		test_input
	} else {
		read_to_string("../inputs/2026/day_08_input.txt").unwrap()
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
