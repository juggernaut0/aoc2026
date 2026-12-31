pub struct Solution;

use Dir::{E, N, S, W};
use aoc::{Dir, Grid, Point};
use std::collections::{HashMap, VecDeque};
use std::str::FromStr;

impl aoc::Solution for Solution {
    fn solve_1(&self, input: String) -> String {
        let rooms: Vec<Room> = input.split("\n\n\n").map(|s| s.parse().unwrap()).collect();
        let mut distances: HashMap<_, _> = rooms
            .iter()
            .map(|r| (r.name, RoomDistances::from_tiles(&r.mundane)))
            .collect();
        for _ in 0..9 {
            let mut new_distances = HashMap::new();
            for room in &rooms {
                let map = make_room_distance_map(room, &distances);
                new_distances.insert(room.name, RoomDistances::from_rooms(&map));
            }
            distances = new_distances;
        }

        log::info!("{distances:?}");

        distances[&'T'].distances[&(W, E)].to_string()
    }

    fn solve_2(&self, _input: String) -> String {
        "Merry way-past-Christmas!".to_string()
    }
}

struct Room {
    name: char,
    recursive: Grid<char>,
    mundane: Grid<Tile>,
}

impl FromStr for Room {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        log::debug!("Parsing room:\n{s}");
        let mut parts = s.split("\n\n");

        let name_line = parts.next().ok_or("Empty room")?;
        let name = name_line.chars().nth(6).ok_or("Room name missing")?;

        let recursive_str = parts.next().ok_or("Missing recursive map")?;
        let recursive = recursive_str
            .parse()
            .map_err(|()| "Failed to parse recursive map".to_string())?;

        let mundane_str = parts.next().ok_or("Missing mundane map")?;
        let mundane = mundane_str
            .parse()
            .map_err(|()| "Failed to parse mundane map".to_string())?;

        Ok(Room {
            name,
            recursive,
            mundane,
        })
    }
}

enum Tile {
    Open,
    Wall,
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Tile::Open,
            '#' => Tile::Wall,
            _ => panic!("Unexpected tile: {c}"),
        }
    }
}

#[derive(Clone, Debug)]
struct RoomDistances {
    distances: HashMap<(Dir, Dir), u64>,
}

impl RoomDistances {
    fn from_tiles(tiles: &Grid<Tile>) -> Self {
        let starts = [
            (N, Point(tiles.width() / 2, 0)),
            (E, Point(tiles.width() - 1, tiles.height() / 2)),
            (S, Point(tiles.width() / 2, tiles.height() - 1)),
            (W, Point(0, tiles.height() / 2)),
        ];
        let mut distances = HashMap::new();
        for &(start_side, start) in &starts[0..3] {
            let mut ds = Grid::from_elem(tiles.width(), tiles.height(), u64::MAX);
            let mut q = VecDeque::from([(start, 0)]);
            while let Some((p, d)) = q.pop_front() {
                ds[p] = d;
                for next in p.adj() {
                    if let Some(Tile::Open) = tiles.get(next)
                        && ds[next] == u64::MAX
                    {
                        q.push_back((next, d + 1));
                    }
                }
            }

            for end_side in Dir::all() {
                if start_side != end_side {
                    let end = starts.iter().find(|&&(s, _)| s == end_side).unwrap().1;
                    if ds[end] == u64::MAX {
                        continue;
                    }
                    distances.insert((start_side, end_side), ds[end]);
                    distances.insert((end_side, start_side), ds[end]);
                }
            }
        }

        RoomDistances { distances }
    }

    fn from_rooms(map: &Grid<RoomDistances>) -> Self {
        let starts = [
            (N, Point(map.width() / 2, 0)),
            (E, Point(map.width() - 1, map.height() / 2)),
            (S, Point(map.width() / 2, map.height() - 1)),
            (W, Point(0, map.height() / 2)),
        ];
        let mut distances = HashMap::new();
        for &(start_side, start) in &starts[0..3] {
            let mut ds = Grid::from_elem(map.width(), map.height(), u64::MAX);
            let mut q = VecDeque::from([(start_side, start, 0)]);
            while let Some((entry_side, p, d)) = q.pop_front() {
                ds[p] = d;
                let room = &map[p];
                for exit_side in Dir::all() {
                    if let Some(&dist) = room.distances.get(&(entry_side, exit_side)) {
                        let next = p + exit_side.diff();
                        if map.contains_point(next) {
                            if ds[next] == u64::MAX {
                                q.push_back((opposite(exit_side), next, d + dist + 1));
                            }
                        } else {
                            distances.insert((start_side, exit_side), d + dist);
                            distances.insert((exit_side, start_side), d + dist);
                        }
                    }
                }
            }
        }

        RoomDistances { distances }
    }
}

fn make_room_distance_map(
    rooms: &Room,
    room_distances: &HashMap<char, RoomDistances>,
) -> Grid<RoomDistances> {
    Grid::build(rooms.recursive.width(), rooms.recursive.height(), |p| {
        let room_name = rooms.recursive[p];
        room_distances.get(&room_name).unwrap().clone()
    })
}

fn opposite(side: Dir) -> Dir {
    match side {
        N => S,
        E => W,
        S => N,
        W => E,
    }
}
