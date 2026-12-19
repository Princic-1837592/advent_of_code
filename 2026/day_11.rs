//! https://adventofcode.com/2026/day/11
//! https://adventofcode.com/2026/day/11/input

use std::{
	fs::read_to_string,
	str::FromStr,
	time::{Duration, Instant},
};

use regex::Regex;
use utils::parsing::parse_lines;

type Parsed = Vec<Instruction>;

#[derive(Copy, Clone, Debug)]
pub struct Instruction {
	pub instruction: InstructionType,
	pub condition: Option<ConditionType>,
}

impl FromStr for Instruction {
	type Err = ();

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let regex =
			Regex::new(r"^acc = (acc (\+) (-?\d+)|(-?\d+) (-) acc)( if acc ([<>]) (-?\d+))?$")
				.unwrap();
		let captures = regex.captures(s).unwrap();
		let mut result = Instruction {
			instruction: InstructionType::Add(0),
			condition: None,
		};
		match (
			captures.get(2),
			captures.get(3),
			captures.get(4),
			captures.get(5),
		) {
			(Some(_), Some(value), None, None) => {
				result.instruction = InstructionType::Add(value.as_str().parse().unwrap())
			}
			(None, None, Some(value), Some(_)) => {
				result.instruction = InstructionType::Sub(value.as_str().parse().unwrap())
			}
			_ => return Err(()),
		}
		if let (Some(cond), Some(value)) = (captures.get(7), captures.get(8)) {
			result.condition = Some(if cond.as_str() == "<" {
				ConditionType::Lt(value.as_str().parse().unwrap())
			} else {
				ConditionType::Ge(value.as_str().parse().unwrap())
			})
		}
		Ok(result)
	}
}

#[derive(Copy, Clone, Debug)]
pub enum InstructionType {
	Add(isize),
	Sub(isize),
}

#[derive(Copy, Clone, Debug)]
pub enum ConditionType {
	Ge(isize),
	Lt(isize),
}

impl ConditionType {
	pub fn passes(self, acc: isize) -> bool {
		match self {
			ConditionType::Ge(value) => acc > value,
			ConditionType::Lt(value) => acc < value,
		}
	}
}

fn parse(input: &str) -> Parsed {
	parse_lines(input)
}

pub mod part1 {
	use super::{Instruction, InstructionType, Parsed};

	pub fn solve(instructions: Parsed) -> isize {
		let mut acc = 2026;
		for Instruction {
			instruction,
			condition,
		} in instructions
		{
			match instruction {
				InstructionType::Add(value) if condition.map(|c| c.passes(acc)).unwrap_or(true) => {
					acc += value
				}
				InstructionType::Sub(value) if condition.map(|c| c.passes(acc)).unwrap_or(true) => {
					acc = value - acc
				}
				_ => {}
			}
		}
		acc
	}
}

pub mod part2 {
	use super::Parsed;

	pub fn solve(_parsed: Parsed) -> usize {
		0
	}
}

pub fn main(test: bool, verbose: bool) -> Duration {
	let test_input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"
	.to_owned();
	let puzzle_input = if test {
		test_input
	} else {
		read_to_string("../inputs/2026/day_11_input.txt").unwrap()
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
