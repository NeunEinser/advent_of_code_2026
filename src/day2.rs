use std::{cmp::Ordering, fs};
use crate::Error;

pub fn main(args: Vec<String>) -> Result<Box<str>, Error> {
	let syntax = format!("{} {} <file path> [sorted|unsorted]", args[0], args[1]).into_boxed_str();

	if args.len() < 3 || args.len() > 6  || (args.len() > 3 && args[3] != "sorted" && args[3] != "unsorted") {
		return Err(Error::InvalidSyntax(syntax))
	}

	let sorted = args.len() > 3 && args[3] == "sorted";

	let input = &mut fs::read_to_string(&args[2])?
		.trim()
		.bytes()
		.map(|b| Color::from_u8(b).ok_or(Error::InvalidInput(format!("Encountered invalid color '{}' in input pattern", char::from(b)).into_boxed_str())))
		.collect::<Result<Vec<_>, _>>()?[..];
	if sorted {
		input.sort_unstable();
	}
	let input: &_ = input; // no longer need it mutable. This isn't necessary, I just like to remove the underlines in the highlighter, I guess...

	let waypoint_pattern = [Color::Orange, Color::Yellow, Color::Green, Color::Blue, Color::Violet, Color::Red];
	let mut waypoint_iter = waypoint_pattern.iter().cycle();
	let result: u32 = input
		.into_iter()
		.map(|c| {
			let mut i = 1;
			loop {
				let current = waypoint_iter.next().unwrap();
				if *current == *c {
					return i
				}
				i += 1;
			}
		})
		.sum();

	Ok(format!("The robot travelled a distance of {}.", result).into_boxed_str())
}

#[repr(u8)]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Color {
	Red = b'r',
	Orange = b'o',
	Yellow = b'y',
	Green = b'g',
	Blue = b'b',
	Violet = b'v',
}

impl Color {
	pub fn from_u8(v: u8) -> Option<Self> {
		match v {
			b'r' => Some(Self::Red),
			b'o' => Some(Self::Orange),
			b'y' => Some(Self::Yellow),
			b'g' => Some(Self::Green),
			b'b' => Some(Self::Blue),
			b'v' => Some(Self::Violet),
			_ => None,
		}
	}

	fn to_order_index(&self) -> u8 {
		match self {
			Self:: Red => 0,
			Self:: Violet => 1,
			Self:: Blue => 2,
			Self:: Green => 3,
			Self:: Yellow => 4,
			Self:: Orange => 5,
		}
	}
}

impl PartialOrd for Color {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

impl Ord for Color {
	fn cmp(&self, other: &Self) -> Ordering {
		if self == other {
			Ordering::Equal
		} else if self.to_order_index() < other.to_order_index() {
			Ordering::Less
		} else {
			Ordering::Greater
		}
	}
}