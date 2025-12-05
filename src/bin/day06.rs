#[derive(PartialEq, Clone)]
enum Cell {
    Empty,
    Obstacle,
    Visited(Orientation),
}

#[derive(PartialEq, Clone, Copy)]
enum Orientation {
    Up,
    Down,
    Left,
    Right,
}

#[derive(PartialEq, Clone)]
struct Guard {
    r: usize,
    c: usize,
    ori: Orientation,
}

fn main() -> Result<(), std::io::Error> {
    let mut map = Vec::new();
    let mut guard = None;

    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        let mut row = Vec::new();
        for (i, c) in line.chars().enumerate() {
            match c {
                '.' => row.push(Cell::Empty),
                '#' => row.push(Cell::Obstacle),
                '^' => {
                    row.push(Cell::Empty);
                    guard = Some(Guard {
                        r: map.len(),
                        c: i,
                        ori: Orientation::Up,
                    });
                }
                _ => unreachable!(),
            }
        }
        map.push(row);
    }
    let mut guard = guard.unwrap();

    let map_copy = map.clone();
    let guard_copy = guard.clone();

    // part 1
    // move guard and count visited cells
    {
        loop {
            // mark guard
            map[guard.r][guard.c] = Cell::Visited(guard.ori);
            // move guard
            match guard.ori {
                Orientation::Up => {
                    if guard.r == 0 {
                        break;
                    }
                    if map[guard.r - 1][guard.c] == Cell::Obstacle {
                        guard.ori = Orientation::Right;
                    } else {
                        guard.r -= 1;
                    }
                }
                Orientation::Down => {
                    if guard.r + 1 == map.len() {
                        break;
                    }
                    if map[guard.r + 1][guard.c] == Cell::Obstacle {
                        guard.ori = Orientation::Left;
                    } else {
                        guard.r += 1;
                    }
                }
                Orientation::Left => {
                    if guard.c == 0 {
                        break;
                    }
                    if map[guard.r][guard.c - 1] == Cell::Obstacle {
                        guard.ori = Orientation::Up;
                    } else {
                        guard.c -= 1;
                    }
                }
                Orientation::Right => {
                    if guard.c + 1 == map[0].len() {
                        break;
                    }
                    if map[guard.r][guard.c + 1] == Cell::Obstacle {
                        guard.ori = Orientation::Down;
                    } else {
                        guard.c += 1;
                    }
                }
            }
        }
        // count visited
        let mut sum = 0;
        for r in 0..map.len() {
            for c in 0..map[0].len() {
                if map[r][c] != Cell::Empty && map[r][c] != Cell::Obstacle {
                    sum += 1;
                }
            }
        }
        dbg!(sum);
    }

    // part 2
    {
        // for row in map_copy.iter() {
        //     for c in row.iter() {
        //         match c {
        //             Cell::Empty => print!("."),
        //             Cell::Obstacle => print!("#"),
        //             _ => print!("X"),
        //         }
        //     }
        //     println!("");
        // }
        let mut sum = 0;
        for r in 0..map_copy.len() {
            println!("row {} of {}", r + 1, map_copy.len());
            for c in 0..map_copy[0].len() {
                let mut map = map_copy.clone();
                if r == guard_copy.r && c == guard_copy.c {
                    continue; // cannot place on start position of guard
                } else if map[r][c] == Cell::Empty {
                    map[r][c] = Cell::Obstacle;
                    if detect_loop(guard_copy.clone(), map) {
                        sum += 1;
                    }
                }
            }
        }

        dbg!(sum);
    }

    Ok(())
}

fn detect_loop(mut guard: Guard, mut map: Vec<Vec<Cell>>) -> bool {
    loop {
        // loop detected
        if let Cell::Visited(ori) = map[guard.r][guard.c] {
            if ori == guard.ori {
                return true;
            }
        }
        // mark guard (only when empty to avoid 2x2 or 2x1 undetectable loops)
        if map[guard.r][guard.c] == Cell::Empty {
            map[guard.r][guard.c] = Cell::Visited(guard.ori);
        }
        // move guard
        match guard.ori {
            Orientation::Up => {
                if guard.r == 0 {
                    break;
                }
                if map[guard.r - 1][guard.c] == Cell::Obstacle {
                    guard.ori = Orientation::Right;
                } else {
                    guard.r -= 1;
                }
            }
            Orientation::Down => {
                if guard.r + 1 == map.len() {
                    break;
                }
                if map[guard.r + 1][guard.c] == Cell::Obstacle {
                    guard.ori = Orientation::Left;
                } else {
                    guard.r += 1;
                }
            }
            Orientation::Left => {
                if guard.c == 0 {
                    break;
                }
                if map[guard.r][guard.c - 1] == Cell::Obstacle {
                    guard.ori = Orientation::Up;
                } else {
                    guard.c -= 1;
                }
            }
            Orientation::Right => {
                if guard.c + 1 == map[0].len() {
                    break;
                }
                if map[guard.r][guard.c + 1] == Cell::Obstacle {
                    guard.ori = Orientation::Down;
                } else {
                    guard.c += 1;
                }
            }
        }
    }
    return false;
}
