use std::{env, process};

mod day1;

fn main() {
	let args: Vec<String> = env::args().collect();

	if args.len() < 2 {
		eprintln!("Syntax: {} day<n>", args[0]);
		process::exit(1);
	}

	let result = match &args[1][..] {
		"day1" => day1::main(args),
		cmd => {
			Err(Error::UnknownDay(cmd.into()))
		}
	};

	let result = result.unwrap_or_else(|e| {
		eprintln!("{}", e.msg());
		process::exit(e.discriminant().into());
	});

	println!("{}", result)
}

#[repr(u8)]
pub enum Error {
	UnknownDay(Box<str>) = 1,
	InvalidSyntax(Box<str>),
	CannotReadFile(std::io::Error),
	InvalidInputLine(usize, Box<str>),
	InvalidInput(Box<str>),
}

impl Error {
	fn discriminant(&self) -> u8 {
		unsafe { *(self as *const Self as *const u8) }
	}

	fn msg(&self) -> Box<str> {
		match self {
			Self::UnknownDay(day) => format!("Day \"{}\" is unknown", day).into_boxed_str(),
			Self::InvalidSyntax(syntax) => format!("Syntax: {}", syntax).into_boxed_str(),
			Self::CannotReadFile(err) => format!("Cannot read file: {}", err).into_boxed_str(),
			Self::InvalidInputLine(line, msg) => format!("Cannot read line {}: {}", line, msg).into_boxed_str(),
			Self::InvalidInput(msg) => format!("Input is invalid: {}", msg).into_boxed_str(),
		}
	}
}

impl From<std::io::Error> for Error {
	fn from(err: std::io::Error) -> Self {
		Self::CannotReadFile(err)
	}
}