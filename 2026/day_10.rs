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

	pub fn solve(input: Parsed) -> usize {
		let mut result = 1;
		for (region, robots, _shelters) in input {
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
	use utils::{
		coords::u_iter_cross_near,
		matrix::{pprint, PPrintOptions},
	};

	use super::{Parsed, Tile};

	unzip_n!(pub 4);

	pub fn solve(input: Parsed) -> usize {
		const DIRECTIONS: [char; 4] = ['U', 'R', 'D', 'L'];
		let mut result = 1;
		for (r, (region, robots, shelters)) in input.into_iter().enumerate() {
			dbg!(r);
			// if r == 1 {
			// 	continue;
			// }
			//181736064
			//29383200
			//1112685904
			//173443248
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
			pprint(&distances, Some(PPrintOptions { width: 3 }));
			let mut regional_min = usize::MAX;
			// let mut queue = VecDeque::from([(0, usize::MAX, robots, String::new())]);
			let mut queue = MinHeap::from([(
				usize::MAX,
				robots.iter().map(|&(r, c)| distances[r][c]).sum::<usize>(),
				0,
				robots,
				String::new(),
			)]);
			let mut seen = HashSet::new();
			let mut min_steps = usize::MAX;
			// while let Some((dist, steps, robots, directions)) = queue.pop_front() {
			let mut iter = 0;
			while let Some((_heuristic, dist, steps, robots, directions)) = queue.pop() {
				// if iter == 3 {
				// 	break;
				// }
				// iter += 1;
				// if robots
				// 	.iter()
				// 	.all(|&(r, c)| matches!(region[r][c], Tile::Shelter))
				// {
				// 	regional_sum += steps;
				// 	break;
				// }
				// dbg!(dist, &directions);
				// if directions == "RRRRD" {
				// dbg!("RRRRD", dist, steps);
				// }
				if dist == 0 {
					regional_min = regional_min.min(steps);
					// dbg!(steps, regional_min, directions);
					min_steps = min_steps.min(steps);
					break;
				}
				// if steps > min_steps {
				// 	continue;
				// }
				// if dist < min_steps {
				// 	dbg!(dist);
				// 	min_steps = dist;
				// }
				if seen.contains(&robots) {
					continue;
				}
				seen.insert(robots.clone());
				let unzip = robots
					.clone()
					.into_iter()
					.map(|(r, c)| {
						let mut nexts = u_iter_cross_near(r, c, width, height);
						let (n0, n1, n2, n3) = (
							nexts.next().unwrap(),
							nexts.next().unwrap(),
							nexts.next().unwrap(),
							nexts.next().unwrap(),
						);
						(
							if let Tile::Crystal = region[n0.0][n0.1] {
								(r, c)
							} else {
								n0
							},
							if let Tile::Crystal = region[n1.0][n1.1] {
								(r, c)
							} else {
								n1
							},
							if let Tile::Crystal = region[n2.0][n2.1] {
								(r, c)
							} else {
								n2
							},
							if let Tile::Crystal = region[n3.0][n3.1] {
								(r, c)
							} else {
								n3
							},
						)
					})
					.unzip_n_vec();
				queue.extend(
					[
						(unzip.0, DIRECTIONS[0]),
						(unzip.1, DIRECTIONS[1]),
						(unzip.2, DIRECTIONS[2]),
						(unzip.3, DIRECTIONS[3]),
					]
					.map(|(robots, direction)| {
						let next_dirs = format!("{}{}", directions, direction);
						let estimated_dist =
							robots.iter().map(|&(r, c)| distances[r][c]).sum::<usize>();
						(
							estimated_dist + steps * 30,
							estimated_dist,
							steps + 1,
							robots,
							next_dirs,
						)
					}),
				);
				// dbg!(&queue);
			}
			result *= regional_min;
		}
		result
		// 14357149056 too high
	}
}

/*
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
*/

pub fn main(test: bool, verbose: bool) -> Duration {
	let test_input = "###################\r
#@#...#@....#@....#\r
#.#.#.#.###.#.#####\r
#...#.#.#.#.#.#...#\r
#.#####.#.#.#.#.#.#\r
#....S#...#S#...#S#\r
###################\r
"
	.to_owned();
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
