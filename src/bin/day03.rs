use std::{collections::HashSet, io::stdin};

fn main() {
	let mut coordinates = HashSet::new();
	let mut max_x = 0;
	let mut max_y = 0;
	for (y, line) in stdin().lines().map(Result::unwrap).enumerate() {
		let y = y as i32;
		for (x, _) in line.char_indices().filter(|(_, ch)| *ch == '#') {
			let x = x as i32;
			coordinates.insert([x, y]);

			max_x = max_x.max(x);
			max_y = max_y.max(y);
		}
	}

	let part1 = coordinates
		.iter()
		.map(|&[x, y]| {
			((x + 1)..=max_x)
				.filter(|&x_| {
					let y_ = y + (x_ - x);
					coordinates.contains(&[x_, y])
						&& coordinates.contains(&[x, y_])
						&& coordinates.contains(&[x_, y_])
				})
				.count()
		})
		.sum::<usize>();
	println!("Part 1: {part1}");

	let part2 = coordinates.iter().map(|&[x, y]| {
		let others = coordinates.iter().filter(|&&[x_, y_]| x_ > x && y_ >= y);
		others.filter(|&&[x_, y_]| {
			let diff_x = x_ - x;
			let diff_y = y_ - y;

			coordinates.contains(&[x - diff_y, y + diff_x]) && coordinates.contains(&[x_ - diff_y, y_ + diff_x])
		}).count()
	}).sum::<usize>();
	println!("Part 2: {part2}");
}
