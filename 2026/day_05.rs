//! https://adventofcode.com/2026/day/5
//! https://adventofcode.com/2026/day/5/input

use std::{
	fs::read_to_string,
	str::FromStr,
	time::{Duration, Instant},
};

type Parsed = Vec<Button>;

#[derive(Debug, Copy, Clone)]
pub enum Button {
	Append(usize),
	Multiply(usize),
	Divide(usize),
	Replace(usize, usize),
	Oct,
	Backspace,
}

impl FromStr for Button {
	type Err = ();

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let chars: Vec<_> = s.chars().collect();
		match (chars[1], chars[2]) {
			('*', n) => Ok(Self::Multiply(n as usize - '0' as usize)),
			('/', n) => Ok(Self::Divide(n as usize - '0' as usize)),
			('o', _) => Ok(Self::Oct),
			('b', _) => Ok(Self::Backspace),
			(n, ']') => Ok(Self::Append(n as usize - '0' as usize)),
			(n, '-') => Ok(Self::Replace(
				n as usize - '0' as usize,
				chars[4] as usize - '0' as usize,
			)),
			_ => Err(()),
		}
	}
}

fn parse(input: &str) -> Parsed {
	input
		.split_whitespace()
		.map(|s| s.parse().unwrap())
		.collect()
}

fn apply(display: usize, button: &&Button) -> usize {
	match **button {
		Button::Append(digit) => display * 10 + digit,
		Button::Multiply(digit) => display * digit,
		Button::Divide(digit) => display / digit,
		Button::Replace(old, new) => display
			.to_string()
			.replace((old as u8 + b'0') as char, &new.to_string())
			.parse()
			.unwrap(),
		Button::Oct => {
			let mut oct = 0;
			let mut n = display;
			let mut shift = 1;
			while n > 0 {
				oct += (n % 8) * shift;
				shift *= 10;
				n /= 8;
			}
			oct
		}
		Button::Backspace => display / 10,
	}
}

pub mod part1 {
	use std::collections::HashSet;

	use super::{apply, Parsed};

	pub fn solve(buttons: Parsed) -> usize {
		let mut numbers = HashSet::new();
		for b1 in &buttons {
			numbers.insert(apply(0, &b1));
			for b2 in &buttons {
				numbers.insert([b1, b2].iter().fold(0, apply));
				for b3 in &buttons {
					numbers.insert([b1, b2, b3].iter().fold(0, apply));
				}
			}
		}
		numbers.iter().sum()
	}
}

pub mod part2 {
	use std::collections::{HashSet, VecDeque};

	use super::{apply, Parsed};

	/*#[derive(Debug, Clone)]
	enum ApplyResult {
		One(usize),
		Many(Vec<usize>),
	}

	fn undo(display: usize, button: &Button) -> ApplyResult {
		match *button {
			Button::Append(n) => {
				if display % 10 == n {
					ApplyResult::One(display / 10)
				} else {
					ApplyResult::Many(vec![])
				}
			}
			Button::Multiply(digit) => {
				if display.is_multiple_of(digit) {
					ApplyResult::One(display / digit)
				} else {
					ApplyResult::Many(vec![])
				}
			}
			Button::Divide(digit) => {
				ApplyResult::Many((0..digit).map(|r| display * digit + r).collect())
			}
			Button::Replace(new, old) => {
				if display.to_string().contains((new as u8 + b'0') as char)
					|| !display.to_string().contains((old as u8 + b'0') as char)
				{
					ApplyResult::Many(vec![])
				} else {
					return ApplyResult::One(
						display
							.to_string()
							.replace((old as u8 + b'0') as char, &new.to_string())
							.parse()
							.unwrap(),
					);
					let mut digits = Vec::with_capacity(display.ilog10() as usize + 1);
					let mut idxs = Vec::with_capacity(display.ilog10() as usize + 1);
					let mut n = display;
					while n > 0 {
						let digit = n % 10;
						if digit == old {
							idxs.push(digits.len());
						}
						digits.push(digit);
						n /= 10;
					}
					// while *idxs.last().unwrap_or(&100) == digits.len() - 1 {
					// 	idxs.pop();
					// 	digits.pop();
					// }
					let combs = 1 << idxs.len();
					let mut results = Vec::with_capacity(combs);
					for comb in 1..combs {
						// println!("comb = {:b}", comb);
						let mut result_digits = digits.clone();
						for (i, idx) in idxs.iter().enumerate() {
							if comb & (1 << i) > 0 {
								result_digits[*idx] = new;
							}
						}
						let mut result = 0;
						for digit in result_digits.into_iter().rev() {
							result = result * 10 + digit;
						}
						results.push(result);
					}
					// dbg!(results.len());
					ApplyResult::Many(results)
				}
			}
			Button::Oct => {
				let mut dec = 0;
				let mut n = display;
				let mut pow = 1;
				while n > 0 {
					if n % 10 > 7 {
						return ApplyResult::Many(vec![]);
					}
					dec += (n % 10) * pow;
					pow *= 8;
					n /= 10;
				}
				ApplyResult::One(dec)
			}
			Button::Backspace => ApplyResult::Many((0..=9).map(|d| display * 10 + d).collect()),
		}
	}

	pub fn solvfgve(buttons: Parsed) -> usize {
		let test = 9990;
		let mut numbers = HashSet::new();
		// for target in test..=test {
		for target in 0..=9_999 {
			dbg!(target);
			let mut queue = VecDeque::from([target]);
			// let mut queue = VecDeque::from([(target, vec![])]);
			let mut seen = vec![];
			while let Some(node) = queue.pop_front() {
				// if numbers.contains(&node) {
				// 	continue;
				// }
				if node == 0 {
					let mut display = 0;
					// dbg!(&history);
					// for button in &history {
					// 	display = apply(display, button);
					// }
					// if display != target {
					// 	continue;
					// 	dbg!(display, target);
					// }
					numbers.insert(target);
					break;
				}
				if node > 9_999 {
					continue;
				}
				if seen.contains(&node) {
					continue;
				}
				seen.push(node);
				for button in &buttons {
					// dbg!(node, button, undo(node, button));
					match undo(node, button) {
						ApplyResult::One(next) => queue.push_back(next),
						ApplyResult::Many(nexts) => {
							let len = nexts.len();
							queue.extend(nexts);
						}
					}
					// let mut new_history = history.clone();
					// new_history.push(button);
					// match undo(node, button) {
					// 	ApplyResult::One(next) => queue.push_back((next, new_history)),
					// 	ApplyResult::Many(nexts) => {
					// 		let len = nexts.len();
					// 		queue.extend(nexts.into_iter().zip(vec![new_history; len]));
					// 	}
					// }
				}
			}
		}
		numbers.iter().sum()
		// 43156082 too low
		// 43215077 too high
	}*/

	pub fn solve(buttons: Parsed) -> usize {
		let mut queue = VecDeque::from([0]);
		let mut seen = HashSet::new();
		while let Some(node) = queue.pop_front() {
			if node > 9_999 || seen.contains(&node) {
				continue;
			}
			seen.insert(node);
			for button in &buttons {
				queue.push_back(apply(node, &button));
			}
		}
		seen.iter().sum()
	}
}

pub fn main(test: bool, verbose: bool) -> Duration {
	let test_input = "[9] [*9] [/2] [1->9] [oct] [bksp]".to_owned();
	let puzzle_input = if test {
		test_input
	} else {
		read_to_string("../inputs/2026/day_05_input.txt").unwrap()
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
