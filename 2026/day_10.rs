//! https://adventofcode.com/2026/day/10
//! https://adventofcode.com/2026/day/10/input

use std::{
	fs::read_to_string,
	time::{Duration, Instant},
};

use utils::{from_char, parsing::parse_matrix};

use crate::LINE_ENDING;

type Coord = (usize, usize);
type Parsed = Vec<(Vec<Vec<Tile>>, Vec<Coord>, Vec<Coord>)>;

#[derive(Copy, Clone)]
#[from_char]
pub enum Tile {
	Path = '.',
	Crystal = '#',
	Robot = '@',
	Shelter = 'S',
}

fn parse(input: &str) -> Parsed {
	let separator = LINE_ENDING.repeat(2);
	let regions: Vec<Vec<Vec<Tile>>> = input.split(&separator).map(parse_matrix).collect();
	regions
		.into_iter()
		.map(|mut region| {
			let mut robots = vec![];
			let mut shelters = vec![];
			for (r, row) in region.iter_mut().enumerate() {
				for (c, tile) in row.iter_mut().enumerate() {
					match tile {
						Tile::Robot => {
							robots.push((r, c));
							*tile = Tile::Path;
						}
						Tile::Shelter => {
							shelters.push((r, c));
						}
						_ => {}
					}
				}
			}
			(region, robots, shelters)
		})
		.collect()
}

pub mod part1 {
	use std::collections::VecDeque;

	use utils::coords::u_iter_cross_near;

	use super::{Parsed, Tile};

	pub fn solve(regions: Parsed) -> usize {
		let mut result = 1;
		for (region, robots, _shelters) in regions {
			let (width, height) = (region[0].len(), region.len());
			let mut regional_sum = 0;
			for robot in robots {
				let mut queue = VecDeque::from([(robot, 0)]);
				let mut seen = vec![vec![false; width]; height];
				while let Some(((r, c), steps)) = queue.pop_front() {
					if let Tile::Shelter = region[r][c] {
						regional_sum += steps;
						break;
					}
					if let Tile::Crystal = region[r][c] {
						continue;
					}
					if seen[r][c] {
						continue;
					}
					seen[r][c] = true;
					for next in u_iter_cross_near(r, c, width, height) {
						queue.push_back((next, steps + 1));
					}
				}
			}
			result *= regional_sum;
		}
		result
	}
}

pub mod part2 {
	use std::collections::{HashSet, VecDeque};

	use min_heap::MinHeap;
	use unzip_n::unzip_n;
	use utils::coords::u_iter_cross_near;

	use super::{Parsed, Tile};

	unzip_n!(pub 4);

	pub fn solve(regions: Parsed) -> usize {
		let mut result = 1;
		for (region, robots, shelters) in regions {
			let (width, height) = (region[0].len(), region.len());
			let mut distances = vec![vec![usize::MAX; width]; height];
			let mut queue = VecDeque::from(shelters.iter().map(|&s| (s, 0)).collect::<Vec<_>>());
			while let Some(((r, c), steps)) = queue.pop_front() {
				if distances[r][c] != usize::MAX {
					continue;
				}
				if let Tile::Crystal = region[r][c] {
					continue;
				}
				distances[r][c] = steps;
				queue.extend(u_iter_cross_near(r, c, width, height).map(|next| (next, steps + 1)));
			}
			for row in &mut distances {
				for dist in row {
					if *dist == usize::MAX {
						*dist = 0;
					}
				}
			}
			let mut queue = MinHeap::from([(usize::MAX, usize::MAX, 0, robots)]);
			let mut seen = HashSet::new();
			while let Some((_heuristic, dist, steps, robots)) = queue.pop() {
				if dist == 0 {
					result *= steps;
					break;
				}
				if seen.contains(&robots) {
					continue;
				}
				seen.insert(robots.clone());
				let unzip = robots
					.clone()
					.into_iter()
					.map(|(r, c)| {
						let mut nexts =
							u_iter_cross_near(r, c, width, height).map(|n @ (nr, nc)| {
								if let Tile::Crystal = region[nr][nc] {
									(r, c)
								} else {
									n
								}
							});
						(
							nexts.next().unwrap(),
							nexts.next().unwrap(),
							nexts.next().unwrap(),
							nexts.next().unwrap(),
						)
					})
					.unzip_n_vec();
				queue.extend([unzip.0, unzip.1, unzip.2, unzip.3].map(|robots| {
					let estimated_dist =
						robots.iter().map(|&(r, c)| distances[r][c]).max().unwrap();
					(estimated_dist + steps, estimated_dist, steps + 1, robots)
				}));
			}
		}
		result
	}
}

pub fn main(test: bool, verbose: bool) -> Duration {
	let test_input = "###################\r
#@#...#@....#@....#\r
#.#.#.#.###.#.#####\r
#...#.#.#.#.#.#...#\r
#.#####.#.#.#.#.#.#\r
#....S#...#S#...#S#\r
###################\r
\r
#########################\r
#@..#.#@....#@..#.#@....#\r
#.###.#.#####.#.#.#####.#\r
#.....#.#...#.#.#.#.#...#\r
#####.#.#.###.###.#.#.###\r
#....S#....S#....S#....S#\r
#########################\r
\r
#########################\r
#@..#...#@....#.#@......#\r
#.#.#.#.#.#####.#.#.#####\r
#.#...#.#.#.....#.#.....#\r
#.#######.#.###.#.#####.#\r
#...#...#.#...#.#.#...#.#\r
#.#.#.###.###.#.#.###.#.#\r
#.#....S#.....#S#...#..S#\r
#########################\r
"
	.to_owned();
	let puzzle_input = if test {
		test_input
	} else {
		read_to_string("../inputs/2026/day_10_input.txt").unwrap()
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
