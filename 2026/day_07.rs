//! https://adventofcode.com/2026/day/7
//! https://adventofcode.com/2026/day/7/input

use std::{
	collections::HashMap,
	fs,
	fs::read_to_string,
	process::{Command, Stdio},
	time::{Duration, Instant},
};

use regex::Regex;

type Parsed = Vec<Location>;

#[derive(Copy, Clone, Debug)]
pub enum Instruction {
	At { x: isize, y: isize },
	Between { p1: usize, p2: usize },
	From { dx: isize, dy: isize, p: usize },
	Missing,
}

#[derive(Clone, Debug, Default)]
pub struct Location {
	pub name: String,
	pub id: usize,
	pub instructions: Vec<Instruction>,
}

fn parse(input: &str) -> Parsed {
	let mut name_to_id = HashMap::new();
	let mut locations: Vec<Location> = Vec::new();
	for line in input.lines() {
		let parts: Vec<_> = line.split_whitespace().collect();
		let name = parts[0];
		let len = name_to_id.len();
		let id = *name_to_id.entry(name).or_insert(len);
		if locations.len() <= id {
			locations.resize(id + 1, Default::default());
		}
		locations[id].id = id;
		locations[id].name = name.to_string();
		let instr = match parts[2].chars().next().unwrap() {
			_at @ 'a' => {
				let mut coords = parts[3].split(',');
				Instruction::At {
					x: coords.next().unwrap().parse().unwrap(),
					y: coords.next().unwrap().parse().unwrap(),
				}
			}
			_between @ 'b' => {
				let p1_name = parts[3];
				let len = name_to_id.len();
				let p1_id = *name_to_id.entry(p1_name).or_insert(len);
				let p2_name = parts[5];
				let len = name_to_id.len();
				let p2_id = *name_to_id.entry(p2_name).or_insert(len);
				for (p_id, p_name) in [(p1_id, p1_name), (p2_id, p2_name)] {
					if locations.len() <= p_id {
						locations.resize(p_id + 1, Default::default());
					}
					locations[p_id].id = p_id;
					locations[p_id].name = p_name.to_string();
				}
				Instruction::Between {
					p1: p1_id,
					p2: p2_id,
				}
			}
			_from => {
				let p_name = parts[4];
				let len = name_to_id.len();
				let p_id = *name_to_id.entry(p_name).or_insert(len);
				if locations.len() <= p_id {
					locations.resize(p_id + 1, Default::default());
				}
				locations[p_id].id = p_id;
				locations[p_id].name = p_name.to_string();
				let mut coords = parts[2].split(',');
				Instruction::From {
					p: p_id,
					dx: coords.next().unwrap().parse().unwrap(),
					dy: coords.next().unwrap().parse().unwrap(),
				}
			}
		};
		locations[id].instructions.push(instr);
	}
	locations
}

fn to_z3(locations: Vec<Location>) -> String {
	let mut z3 = String::new();
	for Location { name, .. } in &locations {
		z3.push_str(&format!("(declare-const {name}x Real)\n"));
		z3.push_str(&format!("(declare-const {name}y Real)\n"));
	}
	for Location {
		name, instructions, ..
	} in &locations
	{
		for instruction in instructions {
			match instruction {
				Instruction::At { x, y } => {
					z3.push_str(&format!("(assert (= {name}x {x}))\n"));
					z3.push_str(&format!("(assert (= {name}y {y}))\n"));
				}
				Instruction::Between { p1, p2 } => {
					let l1 = &locations[*p1];
					let l2 = &locations[*p2];
					z3.push_str(&format!(
						"(assert (= {name}x (/ (+ {}x {}x) 2)))\n",
						l1.name, l2.name
					));
					z3.push_str(&format!(
						"(assert (= {name}y (/ (+ {}y {}y) 2)))\n",
						l1.name, l2.name
					));
				}
				Instruction::From { p, dx, dy } => {
					let l = &locations[*p];
					z3.push_str(&format!("(assert (= {name}x (+ {}x {dx})))\n", l.name));
					z3.push_str(&format!("(assert (= {name}y (+ {}y {dy})))\n", l.name));
				}
				Instruction::Missing => {}
			}
		}
	}
	z3.push_str("(check-sat)\n");
	z3
}

fn run_and_get_var(mut z3: String, var: &str) -> String {
	let file_name = "2026_day_07.txt";
	z3.push_str(&format!("(get-value ({var}x {var}y))\n"));
	z3.push_str("(get-value (Xx Xy))\n");
	fs::write(file_name, z3).unwrap();
	let output = Command::new("z3")
		.arg(file_name)
		.stdout(Stdio::piped())
		.output()
		.unwrap();
	let stdout = String::from_utf8(output.stdout).unwrap();
	let re = Regex::new(&format!(r"{var}. (\d+)\.0")).unwrap();
	let mut captures = re.captures_iter(&stdout);
	let x = captures.next().unwrap().get(1).unwrap().as_str();
	let y = captures.next().unwrap().get(1).unwrap().as_str();
	format!("{},{}", x, y)
}

pub mod part1 {
	use super::{run_and_get_var, to_z3, Parsed};

	/*fn resolve(locations: &[Location], id: usize) -> (isize, isize) {
		match locations[id].instructions[0] {
			Instruction::Between { p1, p2 } => {
				let (x1, y1) = resolve(locations, p1);
				let (x2, y2) = resolve(locations, p2);
				((x1 + x2) / 2, (y1 + y2) / 2)
			}
			Instruction::At { x, y } => (x, y),
			Instruction::From { dx, dy, p } => {
				let (px, py) = resolve(locations, p);
				(px + dx, py + dy)
			}
			Instruction::Missing => unimplemented!(),
		}
	}*/

	pub fn solve(locations: Parsed) -> String {
		let z3 = to_z3(locations);
		let var = "SHOVEL";
		run_and_get_var(z3, var)
	}
}

pub mod part2 {
	use super::{run_and_get_var, to_z3, Parsed};

	pub fn solve(locations: Parsed) -> String {
		let z3 = to_z3(locations);
		let var = "X";
		run_and_get_var(z3, var)
	}
}

pub fn main(test: bool, verbose: bool) -> Duration {
	let test_input = "A is at 0,2
SHOVEL is at 1,0
D is +1,+0 from SHOVEL
A is between B and C
D is between B and X
C is between D and X
E is between C and F
G is between X and F
AA is at 0,0
BB is +2,+2 from AA
CC is between AA and BB
CC is +2,+2 from AA
"
	.to_owned();
	let puzzle_input = if test {
		test_input
	} else {
		read_to_string("../inputs/2026/day_07_input.txt").unwrap()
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
