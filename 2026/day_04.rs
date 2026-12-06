//! https://adventofcode.com/2026/day/4
//! https://adventofcode.com/2026/day/4/input

use std::{
	fs::read_to_string,
	time::{Duration, Instant},
};

use utils::parsing::parse_lines;

type Parsed = Vec<String>;

fn parse(input: &str) -> Parsed {
	parse_lines(input)
}

fn solve_barcode(bc: String) -> usize {
	'chunk_size: for chunk_size in 1..bc.len() {
		let mut chunk: Vec<_> = bc[..chunk_size].chars().collect();
		for start in (chunk_size..bc.len()).step_by(chunk_size) {
			for (from_chunk, from_bc) in chunk.iter_mut().zip(bc[start..].chars()) {
				if *from_chunk == '?' {
					*from_chunk = from_bc;
				}
				if from_bc != '?' && *from_chunk != from_bc {
					continue 'chunk_size;
				}
			}
		}
		return chunk_size;
	}
	bc.len()
}

pub mod part1 {
	use super::{solve_barcode, Parsed};

	pub fn solve(barcodes: Parsed) -> usize {
		let mut instrs = 0;
		for bc in barcodes {
			instrs += solve_barcode(bc);
		}
		instrs
	}
}

pub mod part2 {
	use super::{solve_barcode, Parsed};

	pub fn solve(barcodes: Parsed) -> usize {
		let barcode = barcodes.join("");
		solve_barcode(barcode)
	}
}

pub fn main(test: bool, verbose: bool) -> Duration {
	let test_input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"
	.to_owned();
	let puzzle_input = if test {
		test_input
	} else {
		read_to_string("../inputs/2026/day_04_input.txt").unwrap()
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
/*

 ?   r   v
000 001 110

000 001

000 000

 ?   r   v
000 001 110

		000 001

		110 000

*/
