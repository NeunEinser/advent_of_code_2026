use std::fs;
use crate::Error::{self, InvalidInputLine};

pub fn main(args: Vec<String>) -> Result<Box<str>, Error> {
	let syntax = format!("{} {} <file path>", args[0], args[1]).into_boxed_str();

	if args.len() < 3 || args.len() > 4 {
		return Err(Error::InvalidSyntax(syntax))
	}

	let content = fs::read_to_string(&args[2])?;
	let content = content.trim();
	let width = content.lines().next().unwrap_or("").len();

	let mut bitmap = Vec::<u64>::with_capacity(width * width / 64);

	let mut cur = 0u64;
	let mut cur_len = 0u8;
	for (i, line) in content.lines().enumerate() {
		if line.len() != width {
			return Err(InvalidInputLine(i, format!("Expected all lines to have the same length. Previous lines were length {}, while current line is {}.", width, line.len()).into_boxed_str()))
		}

		for c in line.bytes() {
			if cur_len == 64 {
				bitmap.push(cur);
				cur = 0;
				cur_len = 0;
			}

			cur <<= 1;
			if c == b'#' {
				cur |= 1;
			} else if c != b'.' {
				return Err(InvalidInputLine(i, format!("Encountered invalid character '{}'. Expected '#' or '.'.", char::from(c)).into_boxed_str()))
			}
			cur_len += 1;
		}
	}
	let len = bitmap.len() * 64 + cur_len as usize;
	if cur_len > 0 {
		cur <<= 64 - cur_len;
		bitmap.push(cur);
	}
	let bitmap = &bitmap[..];

	let height = len / width;

	let result: usize = (0..len)
		.filter(|i| get_bitmap_val(bitmap, *i))
		.map(|i| {
			let x = i % width;
			let y = i / width;
			(1..usize::min(width - x, height - y))
				.filter(|j|
					get_bitmap_val(bitmap, y * width + x + *j)
					&& get_bitmap_val(bitmap, (y + *j) * width + x)
					&& get_bitmap_val(bitmap, (y + *j) * width + x + *j)
				)
				.count()
		})
		.sum();

	return Ok(format!("There are {result} squares.").into_boxed_str())
}

fn get_bitmap_val(bitmap: &[u64], i: usize) -> bool {
	bitmap[i / 64] & 1 << 63 - i % 64 != 0
}