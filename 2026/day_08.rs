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

pub mod part1 {
	use super::Parsed;

	pub fn solve((seed, start, pass_len): Parsed) -> String {
		let mut step = 1;
		let mut password = seed;
		while password.len() < start + pass_len {
			for c in (step - 1..step - 1 + step).rev() {
				password.push(password[c]);
			}
			step += 1;
		}
		password[start - 1..start - 1 + pass_len].iter().collect()
	}
}

pub mod part2 {
	use super::Parsed;

	#[allow(unused)]
	fn resolve_char(seed: &Vec<char>, pos: usize) -> char {
		let mut f = seed.len();
		let mut n = 1;
		while f < pos {
			f += n;
			n += 1;
		}
		let nth_step = n - 1;
		let chars_needed = 2 * nth_step - 1;
		let nth_step_offset = f - nth_step + 1;
		let password_offset = pos - nth_step_offset + 1;
		let original_password_offset = chars_needed - password_offset + 1;
		if original_password_offset <= seed.len() {
			seed[original_password_offset - 1]
		} else {
			resolve_char(seed, original_password_offset)
		}
	}

	pub fn solve((seed, start, pass_len): Parsed) -> String {
		let start = start + 100000000000000;
		// return (start..start + pass_len)
		// 	.map(|i| resolve_char(&seed, i))
		// 	.collect();
		let mut f = seed.len();
		let mut n = 1;
		while f < start + pass_len - 1 {
			f += n;
			n += 1;
		}
		let nth_step = n - 1;
		let chars_needed = 2 * nth_step - 1;
		let mut password = seed;
		let mut step = 1;
		while password.len() < chars_needed {
			for c in (step - 1..step - 1 + step).rev() {
				password.push(password[c]);
			}
			step += 1;
		}
		let nth_step_offset = f - nth_step + 1;
		let password_offset = start - nth_step_offset + 1;
		let mut original_password_actual_offset = chars_needed - password_offset;
		let mut result = String::with_capacity(pass_len);
		for _ in 0..pass_len {
			result.push(password[original_password_actual_offset]);
			original_password_actual_offset -= 1;
		}
		result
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
