use std::{collections::HashSet, fs};
use crate::{Error, day5::Operation::Replace};

pub fn main(args: Vec<String>) -> Result<Box<str>, Error> {
	let syntax = format!("{} {} <file path> [<sequence_length>]", args[0], args[1]).into_boxed_str();

	if args.len() < 3 || args.len() > 5 {
		return Err(Error::InvalidSyntax(syntax))
	}
	let sequence_length = if args.len() == 3 { 3u32 } else { args[3].parse().map_err(|_| Error::InvalidSyntax(format!("Expected a u32 for arguemnt 2, but got '{}'", args[3]).into_boxed_str()))? };

	let input = &fs::read_to_string(&args[2])?
		.trim()
		.split(' ')
		.map(|button| {
			if !button.starts_with('[') || !button.ends_with(']') || button.len() < 3 || button.len() > 6 {
				return Err(Error::InvalidInput(format!("Encountered invalid instruction '{}'.", button).into_boxed_str()))
			}
			let first = button.bytes().nth(1).unwrap();
			if button.len() == 3 && first >= b'0' && first <= b'9' {
				Ok(Operation::Append(first - b'0'))
			} else if first == b'*' || first == b'/' {
				let instruction_name = if first == b'*' { "multiplication" } else { "division" };
				if button.len() != 4 {
					return Err(Error::InvalidInput(format!("Encountered {} instruction without an operand '{}'.", instruction_name, button).into_boxed_str()))
				}
				let operand = button.bytes().nth(2).unwrap();
				if operand < b'0' || operand > b'9' {
					return Err(Error::InvalidInput(format!("Encountered {} instruction with invalid operand '{}'.", instruction_name, char::from(operand)).into_boxed_str()))
				}
				Ok(if first == b'*' { Operation::Multiply(operand - b'0') } else { Operation::Divide(operand - b'0') })
			} else if button.len() == 6 && button.bytes().nth(2).unwrap() == b'-' && button.bytes().nth(3).unwrap() == b'>' {
				if first < b'0' || first > b'9' {
					return Err(Error::InvalidInput(format!("Encountered replace instruction with invalid operand '{}'.", char::from(first)).into_boxed_str()))
				}
				let second = button.bytes().nth(4).unwrap();
				if second < b'0' || second > b'9' {
					return Err(Error::InvalidInput(format!("Encountered replace instruction with invalid operand '{}'.", char::from(second)).into_boxed_str()))
				}
				Ok(Replace(first - b'0', second - b'0'))
			} else if button == "[oct]" {
				Ok(Operation::ConvertToOctal)
			} else if button == "[bksp]" {
				Ok(Operation::Backspace)
			} else {
				Err(Error::InvalidInput(format!("Encountered invalid instruction {}.", char::from(first)).into_boxed_str()))
			}
		})
		.collect::<Result<Vec<_>, _>>()?[..];

	let mut processed = HashSet::new();
	let mut current_results = HashSet::from([0u32]);
	let mut next_results;

	for _ in 1..=sequence_length {
		next_results = current_results
			.iter()
			.flat_map(|i| input.iter().map(|op| op.calculate(*i)))
			.filter(|r| !processed.contains(r) && !current_results.contains(r))
			.collect();

		processed = processed.union(&current_results).map(|&i| i).collect();
		current_results = next_results;
	}
	processed = processed.union(&current_results).map(|&i| i).collect();

	Ok(format!("There sum of all reachable numbers is {}.", processed.iter().sum::<u32>()).into_boxed_str())
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Operation {
	Append(u8),
	Multiply(u8),
	Divide(u8),
	Replace(u8, u8),
	ConvertToOctal,
	Backspace,
}

impl Operation {
	pub fn calculate(&self, input: u32) -> u32 {
		match self {
			Self::Append(op) => input * 10 + *op as u32,
			Self::Multiply(op) => input * *op as u32,
			Self::Divide(op) => input / *op as u32,
			Self::Replace(op1, op2) => input.to_string().replace(char::from(*op1 + b'0'), &op2.to_string()).parse().unwrap(),
			Self::ConvertToOctal => {
				let mut mult = 1;
				let mut num = input;
				let mut result = 0;
				while num != 0 {
					result += (num % 8) * mult;
					mult *= 10;
					num /= 8;
				}
				result
			},
			Self::Backspace => input / 10
		}
	}
}