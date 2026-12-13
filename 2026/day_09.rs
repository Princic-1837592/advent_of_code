//! https://adventofcode.com/2026/day/9
//! https://adventofcode.com/2026/day/9/input

use std::{
	self,
	collections::{HashSet, VecDeque},
	fmt::Debug,
	fs::read_to_string,
	time::{Duration, Instant},
};

use utils::{
	coords::{u_iter_cross_near, Direction},
	from_char,
	parsing::parse_matrix,
};
use Connection::*;

type Parsed = Vec<Vec<Tile>>;

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
#[from_char]
pub enum Tile {
	Obstruction = '#',
	Damaged = '.',
	Vertical = '|',
	Horizontal = '-',
	CornerF = 'F',
	Corner7 = '7',
	CornerL = 'L',
	CornerJ = 'J',
}

#[derive(Debug, Copy, Clone)]
pub enum Connection {
	Strong,
	Weak,
	Absent,
}

impl Tile {
	pub fn can_connect(&self, dir: Direction) -> Connection {
		match (self, dir) {
			(Tile::Obstruction, _) => Absent,
			(Tile::Damaged, _) => Weak,
			(Tile::Vertical, Direction::N | Direction::S) => Strong,
			(Tile::Vertical, _) => Absent,
			(Tile::Horizontal, Direction::E | Direction::W) => Strong,
			(Tile::Horizontal, _) => Absent,
			(Tile::CornerF, Direction::E | Direction::S) => Strong,
			(Tile::CornerF, _) => Absent,
			(Tile::Corner7, Direction::W | Direction::S) => Strong,
			(Tile::Corner7, _) => Absent,
			(Tile::CornerL, Direction::N | Direction::E) => Strong,
			(Tile::CornerL, _) => Absent,
			(Tile::CornerJ, Direction::N | Direction::W) => Strong,
			(Tile::CornerJ, _) => Absent,
		}
	}
}

fn parse(input: &str) -> Parsed {
	parse_matrix(input)
}

fn cost(board: &[Vec<Tile>]) -> usize {
	let mut ms = 0;
	for (r, row) in board.iter().enumerate() {
		for (c, tile) in row.iter().enumerate() {
			let tile_cost = match tile {
				Tile::Vertical => 2,
				Tile::Horizontal => 3,
				Tile::CornerF => 5,
				Tile::Corner7 => 7,
				Tile::CornerL => 11,
				Tile::CornerJ => 13,
				_ => 0,
			};
			if tile_cost > 0 {
				ms += tile_cost * (1 + r + c * 1000);
			}
		}
	}
	ms
}

fn candidates(board: &[Vec<Tile>], r: usize, c: usize) -> HashSet<Tile> {
	let mut result = HashSet::from([
		Tile::Vertical,
		Tile::Horizontal,
		Tile::CornerF,
		Tile::Corner7,
		Tile::CornerL,
		Tile::CornerJ,
	]);
	let [n, e, s, w] = [
		board.get(r - 1).and_then(|row| row.get(c)),
		board.get(r).and_then(|row| row.get(c + 1)),
		board.get(r + 1).and_then(|row| row.get(c)),
		board.get(r).and_then(|row| row.get(c - 1)),
	];
	match (
		n.map(|t| t.can_connect(Direction::S)).unwrap_or(Absent),
		e.map(|t| t.can_connect(Direction::W)).unwrap_or(Absent),
		s.map(|t| t.can_connect(Direction::N)).unwrap_or(Absent),
		w.map(|t| t.can_connect(Direction::E)).unwrap_or(Absent),
	) {
		(Absent, _, _, _) => {
			result.remove(&Tile::Vertical);
			result.remove(&Tile::CornerL);
			result.remove(&Tile::CornerJ);
		}
		(_, Absent, _, _) => {
			result.remove(&Tile::Horizontal);
			result.remove(&Tile::CornerF);
			result.remove(&Tile::CornerL);
		}
		(_, _, Absent, _) => {
			result.remove(&Tile::Vertical);
			result.remove(&Tile::CornerF);
			result.remove(&Tile::Corner7);
		}
		(_, _, _, Absent) => {
			result.remove(&Tile::Horizontal);
			result.remove(&Tile::Corner7);
			result.remove(&Tile::CornerJ);
		}
		_ => {}
	}
	result
}

fn fill_constrained(board: &mut [Vec<Tile>]) {
	let (width, height) = (board[0].len(), board.len());
	let mut queue = VecDeque::new();
	for (r, row) in board.iter().enumerate() {
		for (c, tile) in row.iter().enumerate() {
			if !matches!(tile, Tile::Damaged) {
				queue.extend(u_iter_cross_near(r, c, width, height));
			}
		}
	}
	while let Some((r, c)) = queue.pop_front() {
		if !matches!(board[r][c], Tile::Damaged) {
			continue;
		}
		let [n, e, s, w] = [
			board.get(r - 1).and_then(|row| row.get(c)),
			board.get(r).and_then(|row| row.get(c + 1)),
			board.get(r + 1).and_then(|row| row.get(c)),
			board.get(r).and_then(|row| row.get(c - 1)),
		];
		if let Some(new_tile) = match (
			n.map(|t| t.can_connect(Direction::S)).unwrap_or(Absent),
			e.map(|t| t.can_connect(Direction::W)).unwrap_or(Absent),
			s.map(|t| t.can_connect(Direction::N)).unwrap_or(Absent),
			w.map(|t| t.can_connect(Direction::E)).unwrap_or(Absent),
		) {
			(Strong, _, Strong, _) | (_, Absent, _, Absent) => Some(Tile::Vertical),
			(_, Strong, _, Strong) | (Absent, _, Absent, _) => Some(Tile::Horizontal),
			(_, Strong, Strong, _) | (Absent, _, _, Absent) => Some(Tile::CornerF),
			(_, _, Strong, Strong) | (Absent, Absent, _, _) => Some(Tile::Corner7),
			(Strong, Strong, _, _) | (_, _, Absent, Absent) => Some(Tile::CornerL),
			(Strong, _, _, Strong) | (_, Absent, Absent, _) => Some(Tile::CornerJ),
			_ => None,
		} {
			board[r][c] = new_tile;
			queue.extend(u_iter_cross_near(r, c, width, height));
		}
	}
}

pub mod part1 {
	use super::{cost, fill_constrained, Parsed};
	pub fn solve(mut board: Parsed) -> usize {
		fill_constrained(&mut board);
		cost(&board)
	}
}

/*

F7F-.....7      F7F-7F7F-7
|||F..|L..      |||FJ||L7|
..||FJL-..      ||||FJL-J|
...LJF-..J      |LJLJF---J
L..7#L..-7      L--7#L---7
F..JF-.F7|      F--JF-7F7|
|F7#L..|||      |F7#L7||||
|||F...JLJ      |||F7|LJLJ
||||..---7      |||||L---7
LJLJL----J      LJLJL----J



F-7#F7     F-7#F7
L.....     L7|FJ|
F..JF.     FJLJFJ
L..7..     L7F7L7
F.....     FJ|L7|
L-J#LJ     L-J#LJ

*/

pub mod part2 {
	use utils::coords::Direction;

	use super::{candidates, cost, fill_constrained, Connection, Parsed, Tile};
	use crate::day_09::Connection::Absent;

	fn check_validity(board: &[Vec<Tile>]) -> bool {
		for (r, row) in board.iter().enumerate() {
			for (c, tile) in row.iter().enumerate() {
				if matches!(tile, Tile::Damaged) && candidates(board, r, c).is_empty() {
					return false;
				}
				let [n, e, s, w] = [
					board.get(r - 1).and_then(|row| row.get(c)),
					board.get(r).and_then(|row| row.get(c + 1)),
					board.get(r + 1).and_then(|row| row.get(c)),
					board.get(r).and_then(|row| row.get(c - 1)),
				];
				let connections = [
					n.map(|t| t.can_connect(Direction::S)).unwrap_or(Absent),
					e.map(|t| t.can_connect(Direction::W)).unwrap_or(Absent),
					s.map(|t| t.can_connect(Direction::N)).unwrap_or(Absent),
					w.map(|t| t.can_connect(Direction::E)).unwrap_or(Absent),
				];
				if connections
					.iter()
					.filter(|c| matches!(c, Connection::Strong))
					.count() > 2
				{
					return false;
				}
			}
		}
		true
	}

	fn next(mut r: usize, mut c: usize, board: &[Vec<Tile>]) -> Option<(usize, usize)> {
		c += 1;
		if c == board[0].len() {
			c = 0;
			r += 1;
		}
		if r == board.len() {
			None
		} else {
			Some((r, c))
		}
	}

	fn is_connected(board: &[Vec<Tile>]) -> bool {
		for row in board {
			for tile in row {
				if matches!(tile, Tile::Damaged) {
					return true;
				}
			}
		}
		let (mut r, mut c) = (0, 0);
		let mut dir = Direction::N;
		let mut to_visit = 0;
		for (iter_r, row) in board.iter().enumerate() {
			for (iter_c, tile) in row.iter().enumerate() {
				if !matches!(tile, Tile::Obstruction) {
					to_visit += 1;
					r = iter_r;
					c = iter_c;
					dir = match tile {
						Tile::Vertical => Direction::S,
						Tile::Horizontal => Direction::E,
						Tile::CornerF => Direction::E,
						Tile::Corner7 => Direction::S,
						Tile::CornerL => Direction::E,
						Tile::CornerJ => Direction::N,
						_ => unreachable!(),
					};
				}
			}
		}
		let start = (r, c);
		(r, c) = dir.next_u(r, c);
		let mut visited = 1;
		while (r, c) != start {
			visited += 1;
			dir = match (board[r][c], dir) {
				(Tile::Vertical | Tile::Horizontal, _) => dir,
				(Tile::CornerF, Direction::W) => Direction::S,
				(Tile::CornerF, Direction::N) => Direction::E,
				(Tile::Corner7, Direction::E) => Direction::S,
				(Tile::Corner7, Direction::N) => Direction::W,
				(Tile::CornerL, Direction::S) => Direction::E,
				(Tile::CornerL, Direction::W) => Direction::N,
				(Tile::CornerJ, Direction::S) => Direction::W,
				(Tile::CornerJ, Direction::E) => Direction::N,
				_ => unreachable!(),
			};
			(r, c) = dir.next_u(r, c);
		}
		visited == to_visit
	}

	#[allow(clippy::ptr_arg)]
	fn fill_all(board: &Vec<Vec<Tile>>) -> Vec<Vec<Tile>> {
		fn recursion(board: Vec<Vec<Tile>>, r: usize, c: usize) -> Option<Vec<Vec<Tile>>> {
			if board[r][c] != Tile::Damaged {
				let Some((next_r, next_c)) = next(r, c, &board) else {
					return Some(board);
				};
				return recursion(board, next_r, next_c);
			}
			for tile in candidates(&board, r, c) {
				let mut next_board = board.clone();
				next_board[r][c] = tile;
				fill_constrained(&mut next_board);
				if !check_validity(&next_board) {
					continue;
				}
				if let Some(solution) = recursion(next_board, r, c) {
					if is_connected(&solution) {
						return Some(solution);
					}
				}
			}
			None
		}

		for (r, row) in board.iter().enumerate() {
			for (c, tile) in row.iter().enumerate() {
				if matches!(tile, Tile::Damaged) {
					return recursion(board.clone(), r, c).unwrap();
				}
			}
		}
		unreachable!();
	}

	fn pprint(board: &[Vec<Tile>]) {
		for row in board {
			for tile in row {
				print!("{:?}", tile);
			}
			println!();
		}
	}

	pub fn solve(mut board: Parsed) -> usize {
		fill_constrained(&mut board);
		// pprint(&board);
		board = fill_all(&board);
		// pprint(&board);
		cost(&board)
	}
}

pub fn main(test: bool, verbose: bool) -> Duration {
	let test_input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"
	.to_owned();
	let puzzle_input = if test {
		test_input
	} else {
		read_to_string("../inputs/2026/day_09_input.txt").unwrap()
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
