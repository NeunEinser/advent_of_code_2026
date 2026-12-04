use std::fs;
use crate::Error;

pub fn main(args: Vec<String>) -> Result<Box<str>, Error> {
	let syntax = format!("{} {} <file path> [split_newlines|ignore_newlines]", args[0], args[1]).into_boxed_str();

	if args.len() < 3 || args.len() > 5  || (args.len() > 3 && args[3] != "split_newlines" && args[3] != "ignore_newlines") {
		return Err(Error::InvalidSyntax(syntax))
	}
	let split_newlines = args.len() <= 3 || args[3] == "split_newlines";

	let input = fs::read_to_string(&args[2])?;
	let input = if split_newlines {
		&input.trim()[..]
	} else {
		&input.replace("\n", "").replace("\r", "")[..]
	};

	let input = &input
		.lines()
		.map(|l| l
			.bytes()
			.map(|b| if b == b'?'
			{
				Ok(None)
			} else
			{
				Color::from_u8(b).map_or(Err(Error::InvalidInput(format!("Encountered invalid color '{}' in input pattern", char::from(b)).into_boxed_str())), |c| Ok(Some(c)))
			})
			.collect::<Result<Vec<_>, _>>()
		)
		.collect::<Result<Vec<_>, _>>()?[..];

	let result: usize = input
		.iter()
		.map(|l: &Vec<Option<Color>>| (1usize..)
			.filter(|&i| {
				let solution: &mut [Option<Color>] = &mut vec![None; i][..];

				l
					.iter()
					.enumerate()
					.all(|(i, c)| match c {
						Some(cur) => match solution[i % solution.len()] {
							Some(expected) => *cur == expected,
							None => { solution[i % solution.len()] = *c; true }
						}
						None => true
					})
			})
			.next()
			.unwrap()
		)
		.sum();

	Ok(format!("There are {result} required instructions.").into_boxed_str())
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