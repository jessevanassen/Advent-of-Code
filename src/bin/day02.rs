use std::io::stdin;

fn main() {
	let waypoints = stdin()
		.lines()
		.next()
		.unwrap()
		.unwrap()
		.chars()
		.map(parse_waypoint)
		.collect::<Vec<_>>();

	let part1 = waypoints
		.iter()
		.scan(0, |acc, &waypoint| {
			let distance = distance(*acc, waypoint);
			*acc = waypoint;
			Some(distance)
		})
		.fold(0u32, |acc, distance| acc + distance as u32);
	println!("Part 1: {part1}");

	let part2 = max_distance(0, count_waypoints(&waypoints), 0);
	println!("Part 2: {part2}");
}

fn max_distance(current: usize, mut available_waypoints: [usize; 6], acc: u64) -> u64 {
	let Some((next_waypoint, distance)) = available_waypoints
		.iter()
		.enumerate()
		.filter(|(_, v)| **v != 0)
		.map(|(i, _)| (i, distance(current, i)))
		.max_by_key(|(_, distance)| *distance)
	else {
		return acc;
	};

	available_waypoints[next_waypoint] -= 1;

	max_distance(next_waypoint, available_waypoints, acc + distance)
}

fn parse_waypoint(ch: char) -> usize {
	match ch {
		'r' => 0,
		'o' => 1,
		'y' => 2,
		'g' => 3,
		'b' => 4,
		'v' => 5,
		_ => panic!("Unknown waypoint {ch}"),
	}
}

fn distance(current_waypoint: usize, next_waypoint: usize) -> u64 {
	let distance = (next_waypoint as i64 - current_waypoint as i64).rem_euclid(6);
	if distance == 0 { 6 } else { distance as u64 }
}

fn count_waypoints<'a>(waypoints: impl IntoIterator<Item = &'a usize>) -> [usize; 6] {
	waypoints.into_iter().fold([0; _], |mut acc, &waypoint| {
		acc[waypoint] += 1;
		acc
	})
}
