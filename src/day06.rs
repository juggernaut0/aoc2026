use aoc::parse_lines;
use std::collections::{HashMap, HashSet};
use std::str::FromStr;

pub struct Solution;

impl aoc::Solution for Solution {
    fn solve_1(&self, input: String) -> String {
        let grid = assemble_grid(&input);

        if log::max_level() >= log::Level::Info {
            print_grid(&grid);
        }

        let h = grid.len();
        let w = grid[0].len();

        grid[h / 2][w / 2].to_string()
    }

    fn solve_2(&self, input: String) -> String {
        let mut grid = assemble_grid(&input);
        let one = find_coords(&grid, 1);
        let two = find_coords(&grid, 2);
        //let three = find_coords(&grid, 3);
        log::info!("{one:?} {two:?}");

        if (one.0 - two.0).abs() != 18 {
            log::info!("rotating");
            rotate_grid_clockwise(&mut grid);
        }

        let one = find_coords(&grid, 1);
        let two = find_coords(&grid, 2);
        log::info!("{one:?} {two:?}");

        if one.0 < two.0 {
            log::info!("flipping on x");
            flip_grid_x(&mut grid);
        }
        if one.1 > two.1 {
            log::info!("flipping on y");
            flip_grid_y(&mut grid);
        }

        let one = find_coords(&grid, 1);
        log::info!("{one:?} {two:?}");

        let x_off = 47 - one.0;
        let y_off = 30 - one.1;

        let target = find_coords(&grid, 2026);
        let x = target.0 + x_off;
        let y = target.1 + y_off;

        format!("{x},{y}")
    }
}

struct Light {
    id: u64,
    connections: Vec<u64>,
}

impl FromStr for Light {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (id_str, conn_str) = s.split_once('-').ok_or("no dash")?;
        let id = id_str.parse().map_err(|e| format!("{e:?}"))?;
        let connections: Vec<u64> = conn_str
            .split(',')
            .map(|s| s.parse::<u64>().map_err(|e| e.to_string()))
            .collect::<Result<_, _>>()?;
        Ok(Light { id, connections })
    }
}

#[allow(clippy::too_many_lines)] // not gonna clean it up
fn assemble_grid(input: &str) -> Vec<Vec<u64>> {
    let mut graph = HashMap::new();
    for light in parse_lines::<Light>(input) {
        graph
            .entry(light.id)
            .or_insert(Vec::new())
            .extend(&light.connections);
        for &conn in &light.connections {
            graph.entry(conn).or_insert(Vec::new()).push(light.id);
        }
    }
    /*
    Find a corner (2 connections)
    Pick one of its neighbors and use that to start building first row. The unpicked neighbor is designated "start of next row"
    For first row, follow nodes that have <=2 unvisited neighbors until you get to other corner (2 neighbors)
    As you build the row, mark the nodes you have visited.
    For subsequent rows, start from the designated "start of next row." This should have 3 neighbors. Pick the unvisited neighbor with <4 conns as "start of next row", and follow neighbors that have 4 neighbors (2 unvisited) until you reach the next edge (3 neighbors).
    Repeat until "start of next row" has 2 neighbors. This is the last row.
    For the last row, follow nodes that have 1 unvisited neighbor until you reach the other corner (2 neighbors).
     */
    let mut grid = vec![vec![]];
    let mut start_of_next_row;
    let mut visited = HashSet::new();
    let mut y = 0;
    // first row
    let first_corner = graph.iter().find(|(_, conns)| conns.len() == 2).unwrap();
    grid[y].push(*first_corner.0);
    visited.insert(*first_corner.0);
    start_of_next_row = first_corner.1[0];
    let mut current = first_corner.1[1];
    loop {
        grid[y].push(current);
        visited.insert(current);
        let neighbors = &graph[&current];
        if neighbors.len() == 2 {
            break; // second corner
        }
        current = *neighbors
            .iter()
            .filter(|&next| !visited.contains(next))
            .find(|&next| {
                graph[next]
                    .iter()
                    .filter(|&nn| !visited.contains(nn))
                    .count()
                    <= 2
            })
            .unwrap();
    }

    // subsequent rows
    loop {
        y += 1;
        grid.push(vec![]);
        grid[y].push(start_of_next_row);
        visited.insert(start_of_next_row);
        let start_nei = &graph[&start_of_next_row];
        start_of_next_row = *start_nei
            .iter()
            .find(|n| graph[n].len() <= 3 && !visited.contains(n))
            .unwrap();
        let mut current = *start_nei.iter().find(|n| graph[n].len() == 4).unwrap();
        loop {
            grid[y].push(current);
            visited.insert(current);
            let neighbors = &graph[&current];
            if neighbors.len() == 3 {
                break; // edge
            }
            current = *neighbors
                .iter()
                .filter(|&next| !visited.contains(next))
                .find(|&next| {
                    graph[next]
                        .iter()
                        .filter(|&nn| visited.contains(nn))
                        .count()
                        == 2
                })
                .unwrap();
        }

        if graph[&start_of_next_row].len() == 2 {
            break; // last row reached
        }
    }

    // last row
    y += 1;
    grid.push(vec![]);
    grid[y].push(start_of_next_row);
    visited.insert(start_of_next_row);
    log::debug!("{start_of_next_row} -> {:?}", graph[&start_of_next_row]);
    current = *graph[&start_of_next_row]
        .iter()
        .find(|n| graph[n].len() == 3 && !visited.contains(n))
        .unwrap();
    loop {
        grid[y].push(current);
        visited.insert(current);
        let neighbors = &graph[&current];
        if neighbors.len() == 2 {
            break; // last corner
        }
        current = *neighbors
            .iter()
            .filter(|&next| !visited.contains(next))
            .find(|&next| {
                graph[next]
                    .iter()
                    .filter(|&nn| !visited.contains(nn))
                    .count()
                    <= 1
            })
            .unwrap();
    }

    grid
}

fn print_grid(grid: &[Vec<u64>]) {
    for row in grid {
        for &cell in row {
            print!("{cell:>4} ");
        }
        println!();
    }
}

fn find_coords(grid: &[Vec<u64>], value: u64) -> (i32, i32) {
    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            if cell == value {
                return (i32::try_from(j).unwrap(), i32::try_from(i).unwrap());
            }
        }
    }
    panic!("Value not found in grid");
}

fn flip_grid_y(grid: &mut Vec<Vec<u64>>) {
    let mut flipped = Vec::with_capacity(grid.len());
    for row in grid.iter().rev() {
        flipped.push(row.clone());
    }
    *grid = flipped;
}

fn flip_grid_x(grid: &mut Vec<Vec<u64>>) {
    let mut flipped = Vec::with_capacity(grid.len());
    for row in grid.iter() {
        flipped.push(row.iter().rev().copied().collect());
    }
    *grid = flipped;
}

fn rotate_grid_clockwise(grid: &mut Vec<Vec<u64>>) {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut rotated = vec![vec![0; rows]; cols];
    for i in 0..rows {
        for j in 0..cols {
            rotated[j][rows - 1 - i] = grid[i][j];
        }
    }
    *grid = rotated;
}
