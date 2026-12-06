//! https://adventofcode.com/2026/day/3
//! https://adventofcode.com/2026/day/3/input

use std::{
	fs::read_to_string,
	time::{Duration, Instant},
};

use utils::{from_char, parsing::parse_matrix};

type Parsed = Vec<Vec<Cell>>;

#[derive(Debug, Copy, Clone)]
#[from_char]
pub enum Cell {
	Tree = '#',
	Empty = '.',
}

fn parse(input: &str) -> Parsed {
	parse_matrix(input)
}

pub mod part1 {
	use super::{Cell, Parsed};

	pub fn solve(forest: Parsed) -> usize {
		let mut squares = 0;
		for (r, row) in forest.iter().enumerate() {
			let mut prev_idxs = vec![];
			for (c, &cell) in row.iter().enumerate() {
				if let Cell::Tree = cell {
					for &prev in prev_idxs.iter() {
						let dist = c - prev;
						if let Some(top_row) = r.checked_sub(dist) {
							if let (Cell::Tree, Cell::Tree) =
								(forest[top_row][prev], forest[top_row][c])
							{
								squares += 1;
							}
						}
					}
					prev_idxs.push(c);
				}
			}
		}
		squares
	}
}

pub mod part2 {
	use super::{Cell, Parsed};

	pub fn solve(forest: Parsed) -> usize {
		let mut trees = vec![];
		for (r, row) in forest.iter().enumerate() {
			for (c, &cell) in row.iter().enumerate() {
				if let Cell::Tree = cell {
					trees.push((r, c));
				}
			}
		}
		let mut squares = 0;
		for (i, (r1, c1)) in trees.iter().enumerate() {
			for (j, (r2, c2)) in trees[i + 1..].iter().enumerate() {
				if c2 <= c1 {
					continue;
				}
				let (dr, dc) = (r2 - r1, c2 - c1);
				let (r3, Some(c3)) = (r2 + dc, c2.checked_sub(dr)) else {
					continue;
				};
				if r3 >= forest.len() || c3 >= forest[0].len() {
					continue;
				}
				let (r4, Some(c4)) = (r3 - dr, c3.checked_sub(dc)) else {
					continue;
				};
				if r4 >= forest.len() || c4 >= forest[0].len() {
					continue;
				}
				if let (Cell::Tree, Cell::Tree) = (forest[r3][c3], forest[r4][c4]) {
					squares += 1;
				}
			}
		}
		squares
	}
}

pub fn main(test: bool, verbose: bool) -> Duration {
	let test_input = "#######
#######
#######
#######
#######
#######
#######
"
	.to_owned();
	let puzzle_input = if test {
		test_input
	} else {
		read_to_string("../inputs/2026/day_03_input.txt").unwrap()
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
