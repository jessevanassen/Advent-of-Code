use std::io::stdin;

fn main() {
	let barcodes = stdin()
		.lines()
		.map(Result::unwrap)
		.map(|line| {
			line.chars()
				.map(|ch| Color::try_from(ch).unwrap())
				.collect::<Vec<_>>()
		})
		.collect::<Vec<_>>();

	let part1 = barcodes
		.iter()
		.map(|barcode| minimum_prefix_length(barcode))
		.inspect(|len| println!("{len}"))
		.sum::<usize>();
	println!("Part 1: {part1}");

	let long = barcodes.iter().flatten().copied().collect::<Vec<_>>();
	let part2 = minimum_prefix_length(&long);
	println!("Part 2: {part2}");
}

fn minimum_prefix_length(barcode: &[Color]) -> usize {
	let options = barcode.iter().cloned().collect::<ColorOptions>();
	if options.len() <= 1 {
		return 1;
	}

	for prefix_length in 2..=barcode.len() {
		let prefix = &barcode[0..prefix_length];

		if !is_prefix(barcode, prefix) {
			continue;
		}

		if prefix
			.iter()
			.enumerate()
			.filter(|(_, color)| **color == Color::Wildcard)
			.all(|(i, _)| {
				options.iter().any(|color| {
					let mut indices_to_check = (i..barcode.len()).step_by(prefix_length);
					indices_to_check.all(|i| color.matches(barcode[i]))
				})
			}) {
				return prefix_length;
			}
	}

	barcode.len()
}

fn is_prefix(barcode: &[Color], prefix: &[Color]) -> bool {
	barcode
		.iter()
		.zip(prefix.iter().cycle())
		.all(|(x, y)| x.matches(*y))
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, derive_more::TryFrom)]
#[try_from(repr)]
#[repr(C)]
enum Color {
	R = 0b000001,
	O = 0b000010,
	Y = 0b000100,
	G = 0b001000,
	B = 0b010000,
	V = 0b100000,
	Wildcard = 0b111111,
}

impl TryFrom<char> for Color {
	type Error = String;

	fn try_from(value: char) -> Result<Self, Self::Error> {
		Ok(match value {
			'r' => Self::R,
			'o' => Self::O,
			'y' => Self::Y,
			'g' => Self::G,
			'b' => Self::B,
			'v' => Self::V,
			'?' => Self::Wildcard,
			_ => return Err(format!("Unknown value {value}")),
		})
	}
}

impl Color {
	pub fn matches(self, other: Color) -> bool {
		(self as u8) & (other as u8) != 0
	}

	pub fn values() -> impl Iterator<Item = Color> {
		(0..6).map(|i| Self::try_from(1 << i).unwrap())
	}
}

#[derive(Clone, Copy)]
struct ColorOptions(u8);

impl FromIterator<Color> for ColorOptions {
	fn from_iter<I: IntoIterator<Item = Color>>(iter: I) -> Self {
		let flags = iter
			.into_iter()
			.filter(|&color| color != Color::Wildcard)
			.fold(0u8, |acc, color| acc | (color as u8));
		Self(flags)
	}
}

impl ColorOptions {
	pub fn contains(self, color: Color) -> bool {
		color != Color::Wildcard && self.0 & color as u8 != 0
	}

	pub fn len(self) -> u32 {
		self.0.count_ones()
	}

	pub fn iter(self) -> impl Iterator<Item = Color> {
		Color::values().filter(move |&color| self.contains(color))
	}
}
