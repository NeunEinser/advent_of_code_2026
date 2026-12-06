use std::fs;
use crate::Error;

pub fn main(args: Vec<String>) -> Result<Box<str>, Error> {
	let syntax = get_syntax_because_rusts_compiler_is_a_pussy(&args);

	if args.len() != 3 && args.len() != 7 || (args.len() == 7 && args[3] != "look_for") {
		return Err(Error::InvalidSyntax(syntax))
	}

	let coordinates = if args.len() == 7 {
		let look_for: u16 = args[4].parse().map_err(|_| Error::InvalidSyntax(syntax))?;
		let mut coordinates = args[5..7]
			.iter()
			.map(|node_coords| {
				let split_ind = node_coords.find('=').ok_or(Error::InvalidSyntax(format!("{}; Expected '=' within argument '{}'", get_syntax_because_rusts_compiler_is_a_pussy(&args), node_coords).into_boxed_str()))?;

				let node_id: u16 = node_coords[..split_ind].parse().map_err(|_| Error::InvalidSyntax(format!("{}; Could not parse '{}' as integer", get_syntax_because_rusts_compiler_is_a_pussy(&args), &node_coords[..split_ind]).into_boxed_str()))?;
				let mut coordinates_iter = node_coords[split_ind + 1..]
					.split(',')
					.map(|component| component.parse::<i16>().map_err(|_| Error::InvalidSyntax(get_syntax_because_rusts_compiler_is_a_pussy(&args))));

				let coordinates = [
					coordinates_iter.next().ok_or(Error::InvalidSyntax(format!("{}; Expected coordinate pair like '<x>,<y>' at the right side of the '=' in '{}'", get_syntax_because_rusts_compiler_is_a_pussy(&args), node_coords).into_boxed_str()))??,
					coordinates_iter.next().ok_or(Error::InvalidSyntax(get_syntax_because_rusts_compiler_is_a_pussy(&args)))??,
				];

				if coordinates_iter.next().is_some() {
					return Err(Error::InvalidSyntax(format!("{}; Expected coordinate pair like '<x>,<y>' at the right side of the '=' in '{}'", get_syntax_because_rusts_compiler_is_a_pussy(&args), node_coords).into_boxed_str()));
				}

				Ok((node_id, coordinates))
			});
		
		let coordinates = [ coordinates.next().unwrap()?, coordinates.next().unwrap()? ];
		if coordinates[0].1[0] == coordinates[1].1[0] || coordinates[0].1[1] == coordinates[1].1[1] {
			return Err(Error::InvalidSyntax(format!("{}; Coordinate pairs must not be in distinct grid x and y positions", get_syntax_because_rusts_compiler_is_a_pussy(&args)).into_boxed_str()))
		}
		if (coordinates[0].1[0] - coordinates[1].1[0]).abs() == (coordinates[0].1[1] - coordinates[1].1[1]).abs() {
			return Err(Error::InvalidSyntax(format!("{}; Coordinate pairs must not be in distinct grid x and y positions", get_syntax_because_rusts_compiler_is_a_pussy(&args)).into_boxed_str()))
		}
		Some((look_for, coordinates))
	} else { None };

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

	if let Some((look_for, coordinates)) = coordinates {
		let mut positions = coordinates
			.iter()
			.map(|coord| grid
				.iter()
				.position(|&i| i == coord.0)
				.map(|pos| [ (pos % width) as i16, (pos / width) as i16 ]).ok_or(Error::InvalidInput(format!("Could not find requested node with id {}.", coordinates[0].0).into_boxed_str()))
			);

		let positions = [
			positions.next().unwrap()?,
			positions.next().unwrap()?,
		];

		let x_coord_diff = coordinates[0].1[0] - coordinates[1].1[0];
		let transformer: fn(i16, i16, i16, i16) -> [i16; 2] = if x_coord_diff == positions[0][0] - positions[1][0] {
			|x, y, _, height| {
				[x, height - y]
			}
		} else if x_coord_diff == positions[1][0] - positions[0][0] {
			|x, y, width, _| {
				[width as i16 - x, y]
			}
		} else if x_coord_diff == positions[0][1] - positions[1][1] {
			|x, y, _, height| {
				[height - y, x]
			}
		} else if x_coord_diff == positions[1][1] - positions[0][1] {
			|x, y, width, _| {
				[y, width as i16 - x]
			}
		} else {
			return Err(Error::InvalidInput("X coordinate difference of points in input does not match the difference of the given coordinate pairs".into()))
		};

		let transformer = |x: i16, y: i16| {
			transformer(x, y, width as i16, height as i16)
		};

		if coordinates[0].1[1] - coordinates[1].1[1] != transformer(positions[0][0], positions[0][1])[1] - transformer(positions[1][0], positions[1][1])[1] {
			return Err(Error::InvalidInput(format!("Expected y coordinate difference of points with id {} and {} to be {}, but was {}.", coordinates[0].0, coordinates[1].0, coordinates[0].1[1] - coordinates[1].1[1], transformer(positions[0][0], positions[0][1])[1] - transformer(positions[1][0], positions[1][1])[1]).into_boxed_str()))
		}

		assert_eq!(coordinates[0].1[0] - coordinates[1].1[0], transformer(positions[0][0], positions[0][1])[0] - transformer(positions[1][0], positions[1][1])[0]);

		let x_translation = coordinates[0].1[0] - transformer(positions[0][0], positions[0][1])[0];
		let y_translation = coordinates[0].1[1] - transformer(positions[0][0], positions[0][1])[1];

		let transformer = |x: i16, y: i16| {
			let rotated = transformer(x, y);
			[rotated[0] + x_translation, rotated[1] + y_translation]
		};

		let requested_node_position = grid
			.iter()
			.position(|&i| i == look_for)
			.ok_or(Error::InvalidInput(format!("Could not find requested node with id {}.", coordinates[0].0).into_boxed_str()))?;

		let result = transformer((requested_node_position % width) as i16, (requested_node_position / width) as i16);

		Ok(format!("The node in the center is {}. The node with id {} is at position {},{}", center, look_for, result[0], result[1]).into_boxed_str())
	} else {
		Ok(format!("The node in the center is {}.", center).into_boxed_str())
	}
}

fn get_syntax_because_rusts_compiler_is_a_pussy(args: &[String]) -> Box<str> {
	format!("{} {} <file path> [look_for <node_id> <node_id>=<coordinates> <node_id>=<coordinates>]", args[0], args[1]).into_boxed_str()
}