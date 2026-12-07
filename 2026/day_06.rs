//! https://adventofcode.com/2026/day/6
//! https://adventofcode.com/2026/day/6/input

use std::{
	collections::HashSet,
	fs::read_to_string,
	time::{Duration, Instant},
};

type Parsed = Vec<HashSet<usize>>;

fn parse(input: &str) -> Parsed {
	let mut result = vec![];
	for line in input.lines() {
		let mut parts = line.split('-');
		let from = parts.next().unwrap().parse().unwrap();
		let tos: Vec<usize> = parts
			.next()
			.unwrap()
			.split(',')
			.map(|x| x.parse().unwrap())
			.collect();
		if result.len() <= from {
			result.resize(from + 1, HashSet::new());
		}
		for &to in &tos {
			if result.len() <= to {
				result.resize(to + 1, HashSet::new());
			}
			result[to].insert(from);
		}
		result[from].extend(tos);
	}
	result
}

pub mod part1 {
	use super::Parsed;

	pub fn solve(grid: Parsed) -> usize {
		let (mut corner, edges) = grid
			.iter()
			.enumerate()
			.find(|(_node, edges)| edges.len() == 2)
			.unwrap();
		let mut edges = edges.clone();
		let mut path = vec![corner];
		while !edges.is_empty() {
			let mut edges_iter = edges.iter();
			corner = grid[*edges_iter.next().unwrap()]
				.intersection(&grid[*edges_iter.next().unwrap()])
				.copied()
				.find(|&x| x != corner)
				.unwrap();
			path.push(corner);
			edges = grid[corner].difference(&edges).copied().collect();
		}
		path[path.len() / 2]
	}
}

pub mod part2 {
	use std::collections::HashSet;

	use super::Parsed;

	pub fn solve(grid: Parsed) -> String {
		let nodes = grid.iter().filter(|&n| !n.is_empty()).count();
		let side = nodes.isqrt();
		let mut matrix = vec![vec![0; side]; side];
		let (corner, edges) = grid
			.iter()
			.enumerate()
			.find(|(_node, edges)| edges.len() == 2)
			.unwrap();
		let mut edges = edges.iter();
		matrix[0][0] = corner;
		matrix[1][0] = *edges.next().unwrap();
		matrix[0][1] = *edges.next().unwrap();
		let mut done = HashSet::from([matrix[0][0], matrix[1][0], matrix[0][1]]);
		for r in 2..side {
			let node = grid[matrix[r - 1][0]]
				.iter()
				.find(|&&n| grid[n].len() < 4 && !done.contains(&n));
			if let Some(&node) = node {
				matrix[r][0] = node;
				done.insert(node);
			}
		}
		for c in 2..side {
			let node = grid[matrix[0][c - 1]]
				.iter()
				.find(|&&n| grid[n].len() < 4 && !done.contains(&n));
			if let Some(&node) = node {
				matrix[0][c] = node;
				done.insert(node);
			}
		}
		let mut coords = [(0, 0), (0, 0), (0, 0), (0, 0)];
		for r in 1..side {
			for c in 1..side {
				let next = *grid[matrix[r - 1][c]]
					.intersection(&grid[matrix[r][c - 1]])
					.find(|n| !done.contains(n))
					.unwrap();
				matrix[r][c] = next;
				done.insert(next);
				if next <= 3 {
					coords[next] = (r, c);
				}
				if next == 2026 {
					coords[0] = (r, c);
				}
			}
		}
		let right = |(r, c): (usize, usize)| (c, side - r - 1);
		let horiz = |(r, c): (usize, usize)| (r, side - c - 1);
		for t in 0..9 {
			let c1_c2 = (
				coords[1].0.wrapping_sub(coords[2].0),
				coords[1].1.wrapping_sub(coords[2].1),
			);
			let c2_c3 = (
				coords[2].0.wrapping_sub(coords[3].0),
				coords[2].1.wrapping_sub(coords[3].1),
			);
			if c1_c2 == (47_usize.wrapping_sub(29), 30_usize.wrapping_sub(59))
				&& c2_c3 == (29_usize.wrapping_sub(56), 59_usize.wrapping_sub(35))
			{
				let (dr, dc) = (coords[1].0.wrapping_sub(47), coords[1].1.wrapping_sub(30));
				return format!(
					"{},{}",
					coords[0].0.wrapping_sub(dr),
					coords[0].1.wrapping_sub(dc)
				);
			}
			coords = if t == 4 {
				coords.map(horiz)
			} else {
				coords.map(right)
			};
		}
		unreachable!();
	}
}

pub fn main(test: bool, verbose: bool) -> Duration {
	let test_input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"
	.to_owned();
	let puzzle_input = if test {
		test_input
	} else {
		read_to_string("../inputs/2026/day_06_input.txt").unwrap()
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
