use std::{
	borrow::Borrow,
	collections::{HashSet, VecDeque},
	io::stdin,
	iter::repeat_n,
	str::FromStr,
};

use itertools::Itertools;

fn main() {
	let input = stdin().lines().next().unwrap().unwrap();
	let commands = input
		.split_ascii_whitespace()
		.map(|part| &part[1..(part.len() - 1)])
		.map(|command| command.parse().unwrap())
		.collect::<Vec<Command>>();

	let part1 = (1..=3)
		.flat_map(|n| repeat_n(&commands, n).multi_cartesian_product())
		.map(|sequence| sequence.iter().fold(0, |acc, command| command.apply(acc)))
		.unique()
		.sum::<u32>();
	println!("Part 1: {part1}");

	let mut seen = HashSet::new();
	let mut queue = VecDeque::new();
	queue.push_back(0);
	while let Some(v) = queue.pop_front() {
		seen.insert(v);

		for command in &commands {
			let next = command.apply(v);
			if !seen.contains(&next) {
				queue.push_back(next);
			}
		}
	}

	let part2 = seen.iter().sum::<u32>();
	println!("Part 2: {part2}");
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Command {
	Backspace,
	Octal,
	Exact(u32),
	MultiplyBy(u32),
	DivideBy(u32),
	Replace { from: u8, to: u8 },
}

impl Command {
	fn apply(self, value: u32) -> u32 {
		let result = match self {
			Command::Backspace => value / 10,
			Command::Octal => format!("{value:o}").parse().unwrap(),
			Command::Exact(v) => value * 10 + v,
			Command::MultiplyBy(v) => value * v,
			Command::DivideBy(v) => value / v,
			Command::Replace { from, to } => value
				.to_string()
				.replace(&from.to_string(), &to.to_string())
				.parse()
				.unwrap(),
		};

		if result <= 9999 { result } else { value }
	}
}

impl FromStr for Command {
	type Err = String;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		if s == "bksp" {
			return Ok(Self::Backspace);
		}

		if s == "oct" {
			return Ok(Self::Octal);
		}

		if s.starts_with('*')
			&& let Ok(value) = s[1..].parse()
		{
			return Ok(Self::MultiplyBy(value));
		};

		if s.starts_with('/')
			&& let Ok(value) = s[1..].parse()
		{
			return Ok(Self::DivideBy(value));
		};

		if s.len() > 3
			&& &s[1..3] == "->"
			&& let Ok(from) = s[..1].parse()
			&& let Ok(to) = s[3..].parse()
		{
			return Ok(Self::Replace { from, to });
		}

		if let Ok(value) = s.parse() {
			return Ok(Self::Exact(value));
		}

		Err(format!("Unknown command \"{s}\""))
	}
}
