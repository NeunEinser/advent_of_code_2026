use std::fs;
use crate::Error;

pub fn main(args: Vec<String>) -> Result<Box<str>, Error> {
	let syntax = &format!("{} {} <file path> [<waypoint_pattern>]", args[0], args[1])[..];

	if args.len() < 3 || args.len() > 5 {
		return Err(Error::InvalidSyntax(syntax.into()))
	}
	let waypoint_pattern = if args.len() > 3 { &args[3][..] } else { "roygbv" };
	let waypoint_pattern: Result<Vec<Color>, Error> = waypoint_pattern
		.bytes()
		.map(|b| Color::from_u8(b).ok_or(Error::InvalidSyntax(format!("Encountered invalid color '{}' in waypoint pattern", char::from(b)).into_boxed_str())))
		.collect();
	let mut waypoint_pattern = waypoint_pattern?.into_iter().cycle();
	// This will be red. Robot starts at red, so the first next in the loop should therefore be orange.
	waypoint_pattern.next();

	let result: Result<u32, Error> = fs::read_to_string(&args[2])
		?.bytes()
		.map(|b| Color::from_u8(b).ok_or(Error::InvalidInput(format!("Encountered invalid color '{}' in input pattern", char::from(b)).into_boxed_str())))
		.map(|c| {
			let c = c?;
			let mut i = 1;
			loop {
				let current = waypoint_pattern.next().unwrap();
				if current == c {
					return Ok(i)
				}
				i += 1;
			}
		}).sum();


	Ok(format!("The robot travelled a distance of {}.", result?).into_boxed_str())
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
}