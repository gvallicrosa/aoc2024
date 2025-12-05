use std::collections::{HashSet, VecDeque};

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
        let row: Vec<_> = line.chars().map(|v| v.to_digit(10).unwrap()).collect();
        map.push(row);
    }

    // part 1
    let mut total_peaks = 0;
    let mut total_trails = 0;
    for r in 0..map.len() {
        for c in 0..map[0].len() {
            if map[r][c] == 0 {
                let (peaks, trails) = search_trails(&map, Point::new(r, c));
                // dbg!(r, c, res);
                total_peaks += peaks;
                total_trails += trails;
            }
        }
    }
    dbg!(total_peaks);
    dbg!(total_trails);

    Ok(())
}

fn search_trails(map: &[Vec<u32>], pt: Point) -> (usize, usize) {
    let mut queue = VecDeque::new();
    queue.push_back(pt);
    let mut peaks = HashSet::new();
    let mut trails = 0;
    while !queue.is_empty() {
        // println!("{:?}", queue);
        let point = queue.pop_front().unwrap();
        let value = map[point.r][point.c];
        // println!("({}, {}): {}", point.r, point.c, value);
        if value == 9 {
            trails += 1;
            peaks.insert(point);
            continue;
        }
        if point.r > 0 && map[point.r - 1][point.c] == value + 1 {
            queue.push_back(Point::new(point.r - 1, point.c));
            // println!("- up");
        }
        if point.r + 1 < map.len() && map[point.r + 1][point.c] == value + 1 {
            queue.push_back(Point::new(point.r + 1, point.c));
            // println!("- down");
        }
        if point.c > 0 && map[point.r][point.c - 1] == value + 1 {
            queue.push_back(Point::new(point.r, point.c - 1));
            // println!("- left");
        }
        if point.c + 1 < map[0].len() && map[point.r][point.c + 1] == value + 1 {
            queue.push_back(Point::new(point.r, point.c + 1));
            // println!("- right");
        }
    }
    (peaks.len(), trails)
}
