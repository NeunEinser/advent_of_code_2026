use std::fs;
use crate::Error::{self, InvalidInputLine};

pub fn main(args: Vec<String>) -> Result<Box<str>, Error> {
	let syntax = format!("{} {} <file path> [simple|count_rotated]", args[0], args[1]).into_boxed_str();

	if args.len() < 3 || args.len() > 5 || (args.len() > 3 && args[3] != "simple" && args[3] != "count_rotated") {
		return Err(Error::InvalidSyntax(syntax))
	}
	let count_rotated = args.len() > 3 && args[3] == "count_rotated";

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

	let result: usize = (0..len - width)
		.filter(|i| get_bitmap_val(bitmap, *i))
		.flat_map(|i| {
			let x = i % width;
			let y = i / width;
			let max_y_bounds = if count_rotated {
				height
			} else {
				height - y
			};
			// iterate for all square lengths to check
			(1..(width - x).min(max_y_bounds)).map(move |l| (l, x, y))
		})
		// iterate for all possible rotations
		.flat_map(|(l, x, y)| {
			let min_rotation = if l < height - y {
				0
			} else {
				l + y - height + 1
			};
			let max_rotation_excl = if count_rotated {
				l.min(y + 1)
			} else {
				1
			};

			(min_rotation..max_rotation_excl).map(move |r| (l, r, x, y))
		})
		// check if square originating at x y with length l and rotation r has all other corners set
		.filter(|&(l, r, x, y)|
			get_bitmap_val(bitmap, (y - r) * width + x + l - r)
			&& get_bitmap_val(bitmap, (y + l - r) * width + x + r)
			&& get_bitmap_val(bitmap, (y + l - 2 * r) * width + x + l)
		)
		.count();

	return Ok(format!("There are {result} squares.").into_boxed_str())
}

fn get_bitmap_val(bitmap: &[u64], i: usize) -> bool {
	bitmap[i / 64] & 1 << 63 - i % 64 != 0
}

// Rotation Cases:
// #...#
// .....
// .....
// .....
// #...#

// ...#.
// #....
// .....
// ....#
// .#...

// ..#..
// .....
// #...#
// .....
// ..#..

// .#...
// ....#
// .....
// #....
// ...#.