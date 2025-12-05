use std::{
    collections::HashMap,
    fmt,
    ops::{Add, Sub},
};

#[derive(PartialEq, Clone, Copy)]
enum Cell {
    Empty,
    Tower(char),
    Antinode,
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Cell::Empty => '.',
                Cell::Tower(c) => *c,
                Cell::Antinode => '#',
            }
        )
    }
}

#[derive(Debug, Clone, Copy)]
struct Point {
    r: i64,
    c: i64,
}

impl Point {
    fn new(r: i64, c: i64) -> Self {
        Self { r, c }
    }

    fn in_map(&self, map: &Vec<Vec<Cell>>) -> bool {
        if 0 <= self.r && self.r < map.len() as i64 && 0 <= self.c && self.c < map[0].len() as i64 {
            return true;
        }
        return false;
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Self {
            r: self.r - other.r,
            c: self.c - other.c,
        }
    }
}
impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Self {
            r: self.r + other.r,
            c: self.c + other.c,
        }
    }
}

fn main() -> Result<(), std::io::Error> {
    let mut map = Vec::new();
    let mut towers: HashMap<char, Vec<Point>> = HashMap::new();

    // for (row, line) in include_str!("../input_example.txt")
    for (row, line) in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
        .enumerate()
    {
        let row: Vec<_> = line
            .chars()
            .enumerate()
            .map(|(col, c)| match c {
                '.' => Cell::Empty,
                _ => {
                    let pt = Point::new(row as i64, col as i64);
                    match towers.get_mut(&c) {
                        Some(v) => v.push(pt),
                        None => {
                            towers.insert(c, vec![pt]);
                            ()
                        }
                    };
                    Cell::Tower(c)
                }
            })
            .collect();
        map.push(row);
    }

    for row in map.iter() {
        for cell in row.iter() {
            print!("{}", cell);
        }
        println!("");
    }

    // part 1
    {
        // each type of tower
        let mut map = map.clone();
        for (_key, tower_points) in towers.iter() {
            // each pair of towers of this type
            for i in 0..tower_points.len() {
                for j in i + 1..tower_points.len() {
                    let diff = tower_points[j] - tower_points[i];

                    let back = tower_points[i] - diff;
                    let forw = tower_points[j] + diff;

                    if back.in_map(&map) {
                        map[back.r as usize][back.c as usize] = Cell::Antinode;
                    }
                    if forw.in_map(&map) {
                        map[forw.r as usize][forw.c as usize] = Cell::Antinode;
                    }
                }
            }
        }
        let mut sum = 0;
        for r in 0..map.len() {
            for c in 0..map[0].len() {
                if map[r][c] == Cell::Antinode {
                    sum += 1;
                }
            }
        }
        dbg!(sum);
        // dbg!(towers);
        // for row in map.iter() {
        //     for cell in row.iter() {
        //         print!("{}", cell);
        //     }
        //     println!("");
        // }
    }

    // part 2
    {
        // each type of tower
        let mut map = map.clone();
        for (_key, tower_points) in towers.iter() {
            // each pair of towers of this type
            for i in 0..tower_points.len() {
                for j in i + 1..tower_points.len() {
                    let diff = tower_points[j] - tower_points[i];
                    let mut point = tower_points[i];
                    while point.in_map(&map) {
                        map[point.r as usize][point.c as usize] = Cell::Antinode;
                        point = point - diff;
                    }
                    let mut point = tower_points[i];
                    while point.in_map(&map) {
                        map[point.r as usize][point.c as usize] = Cell::Antinode;
                        point = point + diff;
                    }
                }
            }
        }
        let mut sum = 0;
        for r in 0..map.len() {
            for c in 0..map[0].len() {
                if map[r][c] == Cell::Antinode {
                    sum += 1;
                }
            }
        }
        dbg!(sum);
        // dbg!(towers);
        // for row in map.iter() {
        //     for cell in row.iter() {
        //         print!("{}", cell);
        //     }
        //     println!("");
        // }
    }

    Ok(())
}
