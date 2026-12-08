use std::{collections::HashMap, io::stdin};

fn main() {
	let digits = stdin()
		.lines()
		.map(Result::unwrap)
		.map(|digit| digit.parse())
		.collect::<Result<Vec<i64>, _>>()
		.unwrap();

	let mut occurrences = HashMap::<i64, usize>::new();
	for digit in digits.iter().copied() {
		*occurrences.entry(digit).or_default() += 1;
	}

	let mut entries = occurrences.into_iter().collect::<Vec<_>>();
	entries.sort_by_key(|(_, count)| *count);

	fn sum_first_three<'a>(iter: impl IntoIterator<Item = &'a (i64, usize)>) -> i64 {
		iter.into_iter()
			.map(|(x, _)| *x)
			.take(3)
			.product()
	}

	let least_common = sum_first_three(&entries);
	let most_common = sum_first_three(entries.iter().rev());

	println!("Part 1: {most_common}");
	println!("Part 2: {least_common}");
}
