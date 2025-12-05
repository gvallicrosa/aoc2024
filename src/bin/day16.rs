use std::collections::{HashSet, VecDeque};

#[derive(Debug, PartialEq)]
enum Cell {
    Wall,
    Free,
    End,
}

#[derive(Debug, Clone, Copy)]
enum Orientation {
    Up,
    Down,
    Left,
    Right,
}

impl Orientation {
    fn as_symbol(&self) -> String {
        match self {
            Orientation::Up => "^",
            Orientation::Down => "v",
            Orientation::Left => "<",
            Orientation::Right => ">",
        }
        .into()
    }
    fn as_index(&self) -> usize {
        match self {
            Orientation::Up => 0,
            Orientation::Down => 1,
            Orientation::Left => 2,
            Orientation::Right => 3,
        }
    }
    fn increment(&self, point: &Point) -> Point {
        match self {
            Orientation::Up => Point::new(point.r - 1, point.c),
            Orientation::Down => Point::new(point.r + 1, point.c),
            Orientation::Left => Point::new(point.r, point.c - 1),
            Orientation::Right => Point::new(point.r, point.c + 1),
        }
    }
    fn rotate_cw(&self) -> Self {
        match self {
            Orientation::Up => Orientation::Right,
            Orientation::Right => Orientation::Down,
            Orientation::Down => Orientation::Left,
            Orientation::Left => Orientation::Up,
        }
    }
    fn rotate_ccw(&self) -> Self {
        match self {
            Orientation::Up => Orientation::Left,
            Orientation::Right => Orientation::Up,
            Orientation::Down => Orientation::Right,
            Orientation::Left => Orientation::Down,
        }
    }
}

#[derive(Debug, Eq, PartialEq, Clone, Copy, Hash)]
struct Point {
    r: usize,
    c: usize,
}

impl Point {
    fn new(r: usize, c: usize) -> Self {
        Self { r, c }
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

#[derive(Debug, Clone, Copy)]
struct Robot {
    pos: Point,
    ori: Orientation,
}

impl Robot {
    fn new(r: usize, c: usize) -> Self {
        Self {
            pos: Point::new(r, c),
            ori: Orientation::Right,
        }
    }
    fn new_with_ori(r: usize, c: usize, ori: Orientation) -> Self {
        Self {
            pos: Point::new(r, c),
            ori,
        }
    }
    fn rotate_cw(&self) -> Self {
        Robot::new_with_ori(self.pos.r, self.pos.c, self.ori.rotate_cw())
    }
    fn rotate_ccw(&self) -> Self {
        Robot::new_with_ori(self.pos.r, self.pos.c, self.ori.rotate_ccw())
    }
    fn step(&self) -> Self {
        let next = self.ori.increment(&self.pos);
        Robot::new_with_ori(next.r, next.c, self.ori.clone())
    }
}

fn show(map: &[Vec<Cell>], robot: &Robot) {
    for r in 0..map.len() {
        for c in 0..map[0].len() {
            if r == robot.pos.r && c == robot.pos.c {
                if let Cell::Free = map[r][c] {
                    print!("{}", robot.ori.as_symbol());
                } else {
                    print!("X");
                }
            } else {
                match map[r][c] {
                    Cell::End => print!("E"),
                    Cell::Free => print!("."),
                    Cell::Wall => print!("#"),
                }
            }
        }
        println!();
    }
}

const COST_STEP: usize = 1;
const COST_ROTATE: usize = 1000;

fn main() -> Result<(), std::io::Error> {
    let mut map = Vec::new();
    let mut robot = None;
    let mut end = None;

    for (r, line) in include_str!("../input_example.txt")
        // for (r, line) in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
        .enumerate()
    {
        let row: Vec<Cell> = line
            .chars()
            .enumerate()
            .map(|(c, val)| match val {
                '#' => Cell::Wall,
                'E' => {
                    end = Some(Point::new(r, c));
                    Cell::End
                }
                '.' => Cell::Free,
                'S' => {
                    robot = Some(Robot::new(r, c));
                    Cell::Free
                }
                _ => unreachable!(),
            })
            .collect();
        map.push(row);
    }

    // part 1
    {
        let end = end.unwrap();
        let robot = robot.unwrap();
        let init = robot.pos.clone();
        show(&map, &robot);
        let mut costmap = vec![vec![vec![None; 4]; map[0].len()]; map.len()];
        let mut queue = VecDeque::new();
        queue.push_back(robot);
        while !queue.is_empty() {
            let current = queue.pop_front().unwrap();
            // step forward
            {
                let next_cost = COST_STEP
                    + match costmap[current.pos.r][current.pos.c][current.ori.as_index()] {
                        Some(c) => c,
                        None => 0,
                    };
                let next_robot = current.step();
                if let Some(rob) = advance(&next_robot, &next_cost, &map, &mut costmap) {
                    queue.push_back(rob);
                }
            }
            // turn cw + step forward
            {
                let next_cost = COST_STEP
                    + COST_ROTATE
                    + match costmap[current.pos.r][current.pos.c][current.ori.as_index()] {
                        Some(c) => c,
                        None => 0,
                    };
                let next_robot = current.rotate_cw().step();
                if let Some(rob) = advance(&next_robot, &next_cost, &map, &mut costmap) {
                    queue.push_back(rob);
                }
            }
            // turn ccw + step forward
            {
                let next_cost = COST_STEP
                    + COST_ROTATE
                    + match costmap[current.pos.r][current.pos.c][current.ori.as_index()] {
                        Some(c) => c,
                        None => 0,
                    };
                let next_robot = current.rotate_ccw().step();
                if let Some(rob) = advance(&next_robot, &next_cost, &map, &mut costmap) {
                    queue.push_back(rob);
                }
            }
            // turn + step forward
            {
                let next_cost = COST_STEP
                    + COST_ROTATE
                    + COST_ROTATE
                    + match costmap[current.pos.r][current.pos.c][current.ori.as_index()] {
                        Some(c) => c,
                        None => 0,
                    };
                let next_robot = current.rotate_ccw().rotate_ccw().step();
                if let Some(rob) = advance(&next_robot, &next_cost, &map, &mut costmap) {
                    queue.push_back(rob);
                }
            }
        }
        for r in 0..costmap.len() {
            for c in 0..costmap[0].len() {
                match map[r][c] {
                    Cell::Wall => print!("  #   "),
                    _ => {
                        let mut cost: Option<usize> = None;
                        for c in costmap[r][c].iter() {
                            if let Some(v) = c {
                                if cost.is_none() || *v < cost.unwrap() {
                                    cost = Some(*v);
                                }
                            }
                        }
                        match cost {
                            None => print!("      "),
                            Some(v) => print!("{:5} ", v),
                        }
                    }
                }
            }
            println!();
        }

        let lowers = get_lower_indexs(&costmap[end.r][end.c]);
        dbg!(&lowers);
        dbg!(costmap[end.r][end.c][lowers[0]].unwrap());
        // part 2
        {
            let mut cells = HashSet::new();
            let mut candidates = VecDeque::new();
            candidates.push_back(end);
            while !candidates.is_empty() {
                let curr = candidates.pop_front().unwrap();
                cells.insert(curr.clone());
                if curr.r == init.r && curr.c == init.c {
                    continue;
                }
                // check neighbors
                let cost = get_lowest(&costmap[curr.r][curr.c]);
                for pt in vec![
                    Point::new(curr.r - 1, curr.c),
                    Point::new(curr.r + 1, curr.c),
                    Point::new(curr.r, curr.c - 1),
                    Point::new(curr.r, curr.c + 1),
                ] {
                    if map[pt.r][pt.c] != Cell::Wall && get_lowest(&costmap[pt.r][pt.c]) < cost {
                        candidates.push_back(pt);
                    }
                }
            }
            dbg!(cells.len());
        }
    }

    Ok(())
}

fn get_lower_indexs(cell_cost: &[Option<usize>]) -> Vec<usize> {
    let mut out = Vec::new();
    let mut lowest = usize::max_value();
    for (i, c) in cell_cost.iter().enumerate() {
        match c {
            None => (),
            Some(v) => {
                if out.len() == 0 {
                    lowest = *v;
                    out.push(i);
                } else {
                    if *v == lowest {
                        out.push(i);
                    } else if *v < lowest {
                        lowest = *v;
                        out = vec![i];
                    }
                }
            }
        }
    }
    out
}
fn get_lowest(cell_cost: &[Option<usize>]) -> usize {
    let mut out = None;
    for c in cell_cost.iter() {
        match c {
            None => (),
            Some(v) => {
                if out.is_none() || *v < out.unwrap() {
                    out = Some(*v);
                }
            }
        }
    }
    out.unwrap()
}

fn advance(
    robot: &Robot,
    cost: &usize,
    map: &[Vec<Cell>],
    costmap: &mut [Vec<Vec<Option<usize>>>],
) -> Option<Robot> {
    match map[robot.pos.r][robot.pos.c] {
        Cell::Wall => None,
        Cell::End | Cell::Free => match costmap[robot.pos.r][robot.pos.c][robot.ori.as_index()] {
            None => {
                costmap[robot.pos.r][robot.pos.c][robot.ori.as_index()] = Some(*cost);
                if map[robot.pos.r][robot.pos.c] == Cell::Free {
                    Some(*robot)
                } else {
                    None
                }
            }
            Some(c) => {
                if c > *cost {
                    costmap[robot.pos.r][robot.pos.c][robot.ori.as_index()] = Some(*cost);
                    if map[robot.pos.r][robot.pos.c] == Cell::Free {
                        Some(*robot)
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
        },
    }
}
