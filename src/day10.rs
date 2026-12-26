use aoc::{Grid, Point};
use std::collections::{HashMap, VecDeque};

pub struct Solution;

impl aoc::Solution for Solution {
    fn solve_1(&self, input: String) -> String {
        input
            .split("\n\n")
            .map(|block| solve_1(&block.parse().unwrap()))
            .product::<i64>()
            .to_string()
    }

    fn solve_2(&self, input: String) -> String {
        input
            .split("\n\n")
            .map(|block| solve_2(&block.parse().unwrap()))
            .product::<i64>()
            .to_string()
    }
}

enum Tile {
    Open,
    Wall,
    Start,
    Goal,
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Tile::Open,
            '#' => Tile::Wall,
            '@' => Tile::Start,
            'S' => Tile::Goal,
            _ => panic!("Unknown tile character: {c}"),
        }
    }
}

fn flood_fill(map: &Grid<Tile>, start: Point, distances: &mut Grid<i64>) {
    let mut queue = VecDeque::new();
    distances[start] = 0;
    queue.push_back(start);

    while let Some(p) = queue.pop_front() {
        let d = distances[p];
        for n in p.adj() {
            if distances[n] == -1 && !matches!(map[n], Tile::Wall) {
                distances[n] = d + 1;
                queue.push_back(n);
            }
        }
    }
}

fn compute_distances(map: &Grid<Tile>) -> Grid<i64> {
    let mut distances = Grid::from_elem(map.width(), map.height(), -1);
    for start in map
        .points_with_item()
        .filter_map(|(p, t)| matches!(t, Tile::Goal).then_some(p))
    {
        flood_fill(map, start, &mut distances);
    }
    distances
}

fn solve_1(map: &Grid<Tile>) -> i64 {
    let distances = compute_distances(map);
    map.points_with_item()
        .filter_map(|(p, t)| matches!(t, Tile::Start).then_some(distances[p]))
        .sum::<i64>()
}

type State = (Vec<Point>, i64);

fn solve_2(map: &Grid<Tile>) -> i64 {
    log::info!("starting solve_2");

    let distances = compute_distances(map);
    let mut q = BucketQueue::new();
    let mut seen: HashMap<Vec<Point>, i64> = HashMap::new();
    q.push(initial_state(map), 0);
    while let Some(state) = q.pop() {
        if is_finished(&state, map) {
            log::info!("finished with score {}", state.1);
            return state.1;
        }
        for next in next_states(&state, map) {
            match seen.get_mut(&next.0) {
                Some(score) if next.1 < *score => *score = next.1,
                Some(_) => continue,
                None => {
                    seen.insert(next.0.clone(), next.1);
                }
            }

            let priority = priority(&next, &distances);
            q.push(next, priority);
        }
    }
    panic!("No solution found");
}

fn initial_state(map: &Grid<Tile>) -> State {
    let starts = map
        .points_with_item()
        .filter_map(|(p, t)| matches!(t, Tile::Start).then_some(p))
        .collect::<Vec<_>>();
    (starts, 0)
}

fn next_state(state: &State, map: &Grid<Tile>, dir: Point) -> State {
    let mut new_positions = Vec::new();
    for &p in &state.0 {
        let new_p = p + dir;
        if matches!(map[new_p], Tile::Open | Tile::Goal | Tile::Start) {
            new_positions.push(new_p);
        } else {
            new_positions.push(p);
        }
    }
    (new_positions, state.1 + 1)
}

fn next_states(state: &State, map: &Grid<Tile>) -> [State; 4] {
    [
        next_state(state, map, Point(0, -1)),
        next_state(state, map, Point(0, 1)),
        next_state(state, map, Point(-1, 0)),
        next_state(state, map, Point(1, 0)),
    ]
}

fn priority(state: &State, distances: &Grid<i64>) -> usize {
    usize::try_from(state.1 + remaining_distance(state, distances)).unwrap()
}

fn is_finished(state: &State, map: &Grid<Tile>) -> bool {
    state.0.iter().all(|&p| matches!(map[p], Tile::Goal))
}

fn remaining_distance(state: &State, distances: &Grid<i64>) -> i64 {
    state.0.iter().map(|&p| distances[p]).max().unwrap()
}

struct BucketQueue<T> {
    buckets: Vec<Vec<T>>,
    current: usize,
}

impl<T> BucketQueue<T> {
    fn new() -> Self {
        Self {
            buckets: Vec::new(),
            current: 0,
        }
    }

    fn push(&mut self, item: T, priority: usize) {
        if priority >= self.buckets.len() {
            self.buckets.resize_with(priority + 1, || Vec::new());
        }
        self.buckets[priority].push(item);
        if priority < self.current {
            self.current = priority;
        }
    }

    fn pop(&mut self) -> Option<T> {
        while self.current < self.buckets.len() {
            if let Some(item) = self.buckets[self.current].pop() {
                return Some(item);
            }
            self.current += 1;
        }
        None
    }
}
