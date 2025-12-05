enum Cell {
    Wall,
    Box,
    Free,
}

#[derive(Debug)]
enum Move {
    Up,
    Down,
    Left,
    Right,
}

impl Move {
    fn get_increment(&self) -> Point {
        match self {
            Move::Up => Point::new(-1, 0),
            Move::Down => Point::new(1, 0),
            Move::Left => Point::new(0, -1),
            Move::Right => Point::new(0, 1),
        }
    }
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
struct Point {
    r: i64,
    c: i64,
}

impl Point {
    fn new(r: i64, c: i64) -> Self {
        Self { r, c }
    }
    fn in_limits(&self, max_r: i64, max_c: i64) -> bool {
        if 0 <= self.r && self.r < max_r {
            if 0 <= self.c && self.c < max_c {
                return true;
            }
        }
        false
    }
}

impl std::ops::Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Self {
            r: self.r + other.r,
            c: self.c + other.c,
        }
    }
}
impl std::ops::Mul<i64> for Point {
    type Output = Self;

    fn mul(self, scalar: i64) -> Self::Output {
        Self {
            r: self.r * scalar,
            c: self.c * scalar,
        }
    }
}

fn show(map: &[Vec<Cell>], robot: &Point) {
    for r in 0..map.len() {
        for c in 0..map[0].len() {
            if r == (robot.r as usize) && c == (robot.c as usize) {
                if let Cell::Free = map[r][c] {
                    print!("@");
                } else {
                    print!("X");
                }
            } else {
                match map[r][c] {
                    Cell::Box => print!("O"),
                    Cell::Free => print!("."),
                    Cell::Wall => print!("#"),
                }
            }
        }
        println!();
    }
}

fn main() -> Result<(), std::io::Error> {
    let mut map = Vec::new();
    let mut moves = Vec::new();
    let mut robot = None;
    let mut parsing_map = true;

    // for (r, line) in include_str!("../input_example.txt")
    for (r, line) in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
        .enumerate()
    {
        if line.len() == 0 {
            parsing_map = false;
            continue;
        }
        if parsing_map {
            let row: Vec<Cell> = line
                .chars()
                .enumerate()
                .map(|(c, val)| match val {
                    '#' => Cell::Wall,
                    'O' => Cell::Box,
                    '.' => Cell::Free,
                    '@' => {
                        robot = Some(Point::new(r as i64, c as i64));
                        Cell::Free
                    }
                    _ => unreachable!(),
                })
                .collect();
            map.push(row);
        } else {
            let row: Vec<Move> = line
                .chars()
                .map(|val| match val {
                    '^' => Move::Up,
                    '>' => Move::Right,
                    '<' => Move::Left,
                    'v' => Move::Down,
                    _ => unreachable!(),
                    // <^^>>>vv<v>>v<<
                })
                .collect();
            moves.extend(row);
        }
    }

    // part 1
    {
        let mut robot = robot.unwrap();
        show(&map, &robot);
        for m in moves {
            println!("{:?}", m);
            let inc = m.get_increment();
            let mut dis = 0;
            loop {
                let neigh = robot + inc * (dis + 1);
                if neigh.in_limits(map.len() as i64, map[0].len() as i64) {
                    match map[neigh.r as usize][neigh.c as usize] {
                        Cell::Wall => {
                            dis = 0; // cannot move, no free found
                            break;
                        }
                        Cell::Free => {
                            dis += 1; // free is here
                            break;
                        }
                        Cell::Box => {
                            dis += 1; // keep searching
                        }
                    }
                } else {
                    unreachable!(); // surrounded by walls
                }
            }
            if dis > 0 {
                if dis > 1 {
                    // change map (first neighbor obstacle to free space)
                    let next = robot + inc;
                    map[next.r as usize][next.c as usize] = Cell::Free;
                    let free = robot + inc * dis;
                    map[free.r as usize][free.c as usize] = Cell::Box;
                }
                // move robot
                robot = robot + inc;
                show(&map, &robot);
            }
        }

        let mut sum = 0;
        for r in 0..map.len() {
            for c in 0..map[0].len() {
                if let Cell::Box = map[r][c] {
                    sum += r * 100 + c;
                }
            }
        }

        dbg!(sum);
    }

    // part 2
    {}

    Ok(())
}
