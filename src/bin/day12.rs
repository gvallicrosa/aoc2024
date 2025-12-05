use std::collections::{HashMap, VecDeque};

struct Data {
    area: usize,
    perimeter: usize,
}

impl Data {
    fn new() -> Self {
        Self {
            area: 0,
            perimeter: 0,
        }
    }
}

#[derive(Debug, Eq, PartialEq, Hash)]
struct Point {
    r: usize,
    c: usize,
}

impl Point {
    fn new(r: usize, c: usize) -> Self {
        Self { r, c }
    }
}

fn main() -> Result<(), std::io::Error> {
    let mut map = Vec::new();

    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        let row: Vec<char> = line.chars().collect();
        map.push(row);
    }
    println!("map {}x{}", map.len(), map[0].len());

    // part 1
    {
        // make distinct zones
        let mut visited = vec![vec![false; map[0].len()]; map.len()];
        let mut field = vec![vec![0; map[0].len()]; map.len()];
        let mut current_field = 0;
        for r in 0..map.len() {
            for c in 0..map[0].len() {
                // floodfill this region
                if !visited[r][c] {
                    println!("({}, {}) => {}", r, c, map[r][c]);
                    current_field += 1;
                    let mut queue = VecDeque::new();
                    queue.push_back(Point::new(r, c));
                    visited[r][c] = true;
                    while !queue.is_empty() {
                        let pt = queue.pop_front().unwrap();
                        field[pt.r][pt.c] = current_field;
                        if pt.r > 0
                            && !visited[pt.r - 1][pt.c]
                            && map[pt.r][pt.c] == map[pt.r - 1][pt.c]
                        {
                            queue.push_back(Point::new(pt.r - 1, pt.c));
                            visited[pt.r - 1][pt.c] = true;
                        }
                        if pt.r + 1 < map.len()
                            && !visited[pt.r + 1][pt.c]
                            && map[pt.r][pt.c] == map[pt.r + 1][pt.c]
                        {
                            queue.push_back(Point::new(pt.r + 1, pt.c));
                            visited[pt.r + 1][pt.c] = true;
                        }
                        if pt.c > 0
                            && !visited[pt.r][pt.c - 1]
                            && map[pt.r][pt.c] == map[pt.r][pt.c - 1]
                        {
                            queue.push_back(Point::new(pt.r, pt.c - 1));
                            visited[pt.r][pt.c - 1] = true;
                        }
                        if pt.c + 1 < map[0].len()
                            && !visited[pt.r][pt.c + 1]
                            && map[pt.r][pt.c] == map[pt.r][pt.c + 1]
                        {
                            queue.push_back(Point::new(pt.r, pt.c + 1));
                            visited[pt.r][pt.c + 1] = true;
                        }
                    }
                }
            }
        }
        println!("floodfill done");

        // count areas and perimeters
        let mut data = HashMap::new();
        for r in 0..field.len() {
            for c in 0..field[0].len() {
                let value = field[r][c];
                let entry = data.entry(value).or_insert(Data::new());
                entry.area += 1;
                if (r == 0) || field[r - 1][c] != value {
                    entry.perimeter += 1;
                }
                if (r + 1 == field.len()) || field[r + 1][c] != value {
                    entry.perimeter += 1;
                }
                if (c == 0) || field[r][c - 1] != value {
                    entry.perimeter += 1;
                }
                if (c + 1 == field[0].len()) || field[r][c + 1] != value {
                    entry.perimeter += 1;
                }
            }
        }
        let mut sum = 0;
        for (_key, data) in data {
            println!("{}: {} x {}", _key, data.area, data.perimeter);
            sum += data.area * data.perimeter;
        }
        dbg!(sum);
    }

    Ok(())
}
