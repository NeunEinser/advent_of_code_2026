use std::fs;
use crate::Error;

pub fn main(args: Vec<String>) -> Result<Box<str>, Error> {
	let syntax = format!("{} {} <file path>", args[0], args[1]).into_boxed_str();

	if args.len() < 3 || args.len() > 5  {
		return Err(Error::InvalidSyntax(syntax))
	}

	let mut nodes: Vec<[u16;4]> = Vec::new();

	fs::read_to_string(&args[2])?
		.trim()
		.lines()
		.enumerate()
		.try_for_each(|(i, l)|
			{
				let split_ind = l.find('-').ok_or(Error::InvalidInputLine(i, format!("Found no dash in '{}'", l).into_boxed_str()))?;
				let first = &l[..split_ind];
				let first: u16 = first.parse().map_err(|_| Error::InvalidInputLine(i, format!("Could not parse '{}' as a number", first).into_boxed_str()))?;

				if first as usize >= nodes.len() {
					nodes.append(&mut vec![[u16::MAX; 4]; first as usize - nodes.len() + 1]);
				}

				l[split_ind + 1..]
					.split(',')
					.map(|id| id.parse::<u16>().map_err(|_| Error::InvalidInputLine(i, format!("Could not parse '{}' as a number", id).into_boxed_str())))
					.try_for_each(|id| {
						let id = id?;
						if id as usize >= nodes.len() {
							nodes.append(&mut vec![[u16::MAX; 4]; id as usize - nodes.len() + 1]);
						}
						let index = nodes[id as usize].iter().position(|&i| i == u16::MAX).ok_or(Error::InvalidInputLine(i, format!("Attempted to insert a 5th conntection to node with id {}", id).into_boxed_str()))?;
						nodes[id as usize][index] = first;

						let index = nodes[first as usize].iter().position(|&i| i == u16::MAX).ok_or(Error::InvalidInputLine(i, format!("Attempted to insert a 5th conntection to node with id {}", first).into_boxed_str()))?;
						nodes[first as usize][index] = id;

						Ok::<(), Error>(())
					})?;
				Ok::<(), Error>(())
		})?;
	let nodes = &nodes[..];

	let node_count = nodes.iter().filter(|n| n[0] != u16::MAX).count();
	let mut grid = Vec::with_capacity(node_count);
	grid.push(nodes.iter().position(|n| n[1] != u16::MAX && n[2] == u16::MAX).ok_or(Error::InvalidInput("Cannot find any corner in the given nodes".into()))? as u16);
	grid.push(nodes[grid[0] as usize][0]);

	let mut width = 0;

	for i in 2..node_count {
		let (above, above_index) = if width > 0 {
			let ind = (i / width - 1) * width + i % width;
			(grid[(i / width - 1) * width + i % width], ind)
		} else {
			(u16::MAX, 0)
		};

		let left = if width == 0 || i % width > 0 {
			grid[i-1]
		} else {
			u16::MAX
		};

		let left_str = if left == u16::MAX { "the edge" } else { &left.to_string() };
		let above_str = if above == u16::MAX { "the edge" } else { &above.to_string() };
		let neighbor = if left != u16::MAX { left } else { above };
		let next_node = *nodes[neighbor as usize].iter()
			.filter(|&&candidate|
				candidate != u16::MAX
				&& (above_index == 0 || candidate != grid[above_index - 1]) // node is not the one left of above
				&& (width == 0 || i / width < 2 || candidate != grid[(i / width - 2) * width + i % width]) // node is not the one above of above
				&& candidate != grid[above_index + 1] // node is not the one right of above
				&& candidate != grid[i - 2] // node is not the one left of left
				&& nodes[candidate as usize].contains(&above)
			)
			.next()
			.ok_or(Error::InvalidInput(format!("Unable to find adequat note for grid index {} because no node can be next to {} and {}.", i, left_str, above_str).into_boxed_str()))?;

		grid.push(next_node);
		if width == 0 && nodes[next_node as usize][2] == u16::MAX {
			width = i + 1;
		}
	}

	let height = node_count / width;
	let center = grid[width / 2 + height / 2 * width];

	Ok(format!("The node in the center is {}.", center).into_boxed_str())
}
