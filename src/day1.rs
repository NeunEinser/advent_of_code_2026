use std::{collections::HashMap, fs};
use crate::Error::{self, InvalidInput};

pub fn main(args: Vec<String>) -> Result<Box<str>, Error> {
	let syntax = format!("{} {} <file path> [most_common|least_common]", args[0], args[1]).into_boxed_str();

	if args.len() < 3 || args.len() > 5 || (args.len() > 3 && args[3] != "least_common" && args[3] != "most_common") {
		return Err(Error::InvalidSyntax(syntax.into()))
	}

	let content = fs::read_to_string(&args[2])?;

	let mut result = HashMap::new();
	for (i, line) in content.trim().lines().enumerate() {
		*result
			.entry(line
				.parse::<u32>()
				.map_err(|_| Error::InvalidInputLine(i, format!("{} is not a valid u32", line).into_boxed_str()))?
			)
			.or_insert(0) += 1;
	}

	let mut result: Vec<_> = result.iter().map(|(k, v)| (*k, *v)).collect();
	result.sort_by_key(|(_, v)| *v);

	if result.len() < 3 {
		return Err(InvalidInput("Input contains less than 3 unique ids".into()));
	}

	let result = &result.iter().map(|(k, _)| *k).collect::<Vec<_>>();
	let (result, occ_type) = if args.len() > 3 && args[3] == "least_common" { 
		(&result[..3], "least")
	} else {
		(&result[result.len()-3..], "most")
	};

	Ok(format!("The ids with the 3 {} occurances are: {}, {}, {}; with product {}", occ_type, result[0], result[1], result[2], result[0] * result[1] * result[2]).into_boxed_str())
}