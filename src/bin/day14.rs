use std::collections::VecDeque;

// example
// const FILE: &str = include_str!("../input_example.txt");
// const MAX_X: i64 = 11;
// const MAX_Y: i64 = 7;
// real
const FILE: &str = include_str!("../input.txt");
const MAX_X: i64 = 101;
const MAX_Y: i64 = 103;

#[derive(Debug, Eq, PartialEq, Clone)]
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(Debug, Eq, PartialEq, Clone)]
struct Robot {
    position: Point,
    velocity: Point,
}

impl Robot {
    fn new(x: i64, y: i64, vx: i64, vy: i64) -> Self {
        Self {
            position: Point::new(x, y),
            velocity: Point::new(vx, vy),
        }
    }
}

impl std::fmt::Display for Robot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "p={}, v={}", self.position, self.velocity)
    }
}

fn show_state(robots: &[Robot], quadrants: bool) -> String {
    let mut map = vec![vec![0; MAX_Y as usize]; MAX_X as usize];
    for robot in robots.iter() {
        map[robot.position.x as usize][robot.position.y as usize] += 1;
    }
    let mut output: Vec<char> = Vec::with_capacity(((MAX_X + 1) * (MAX_Y + 1)) as usize);
    for y in 0..MAX_Y as usize {
        for x in 0..MAX_X as usize {
            if quadrants {
                if x == (MAX_X as usize) / 2 || y == (MAX_Y as usize) / 2 {
                    output.push(' ');
                    // print!(" ");
                    continue;
                }
            }
            let mut v = map[x][y];
            if v == 0 {
                output.push('.');
                // print!(".");
            } else {
                if v > 9 {
                    v = 9;
                }

                output.push(format!("{}", v).chars().next().unwrap());
                // print!("{}", v);
            }
        }
        output.push('\n');
        // println!("");
    }
    return output.iter().collect();
}

fn check_pattern(robots: &[Robot]) -> bool {
    let mut map = vec![vec![0; MAX_Y as usize]; MAX_X as usize];
    let mut visited = vec![vec![false; MAX_Y as usize]; MAX_X as usize];
    for robot in robots.iter() {
        map[robot.position.x as usize][robot.position.y as usize] = 1; // overwrite
    }
    for y in 0..MAX_Y as usize {
        for x in 0..(MAX_X / 2) as usize {
            if map[x][y] == 1 && !visited[x][y] {
                let mut count = 0;
                let mut queue = VecDeque::new();
                queue.push_back((x, y));
                while !queue.is_empty() {
                    count += 1;
                    let (px, py) = queue.pop_front().unwrap();
                    if px > 0 && !visited[px - 1][py] && map[px - 1][py] == 1 {
                        visited[px - 1][py] = true;
                        queue.push_back((px - 1, py));
                    }
                    if px + 1 < MAX_X as usize && !visited[px + 1][py] && map[px + 1][py] == 1 {
                        visited[px + 1][py] = true;
                        queue.push_back((px + 1, py));
                    }
                    if py > 0 && !visited[px][py - 1] && map[px][py - 1] == 1 {
                        visited[px][py - 1] = true;
                        queue.push_back((px, py - 1));
                    }
                    if py + 1 < MAX_Y as usize && !visited[px][py + 1] && map[px][py + 1] == 1 {
                        visited[px][py + 1] = true;
                        queue.push_back((px, py + 1));
                    }
                }
                if count > 50 {
                    return true;
                }
            }
        }
    }
    return false;
}

fn main() -> Result<(), std::io::Error> {
    let mut robots = Vec::new();

    for line in FILE.replace("\r\n", "\n").split("\n") {
        // p=0,4 v=3,-3
        let mut s = line.split_whitespace();
        let pos: Vec<_> = s.next().unwrap()[2..]
            .split(",")
            .map(|v| v.parse().unwrap())
            .collect();
        let vel: Vec<_> = s.next().unwrap()[2..]
            .split(",")
            .map(|v| v.parse().unwrap())
            .collect();

        robots.push(Robot::new(pos[0], pos[1], vel[0], vel[1]));
    }

    // part 1
    {
        let mut robots = robots.clone();
        println!("{}", show_state(&robots, false));
        dbg!((4 - 2 * 100) % MAX_X);
        dbg!(-15 % MAX_X);
        let seconds = 100;
        for robot in robots.iter_mut() {
            print!("{} => ", robot);
            robot.position.x = (robot.position.x + robot.velocity.x * seconds) % MAX_X;
            robot.position.y = (robot.position.y + robot.velocity.y * seconds) % MAX_Y;
            if robot.position.x < 0 {
                robot.position.x += MAX_X;
            }
            if robot.position.y < 0 {
                robot.position.y += MAX_Y;
            }
            println!("{}", robot);
        }
        println!("{}", show_state(&robots, false));
        println!("===");
        println!("{}", show_state(&robots, true));
        dbg!(MAX_X);
        dbg!(MAX_X / 2);

        let mut quadrants = vec![0; 4];
        for robot in robots.iter() {
            if robot.position.x == MAX_X / 2 || robot.position.y == MAX_Y / 2 {
                continue;
            }
            if robot.position.x < MAX_X / 2 {
                // left
                if robot.position.y < MAX_Y / 2 {
                    // top
                    quadrants[0] += 1;
                } else {
                    // bottom
                    quadrants[1] += 1;
                }
            } else {
                // right
                if robot.position.y < MAX_Y / 2 {
                    // top
                    quadrants[2] += 1;
                } else {
                    // bottom
                    quadrants[3] += 1;
                }
            }
        }
        println!("{:?}", quadrants);
        dbg!(quadrants.iter().product::<i64>());
    }

    {
        // part 2
        // find easter egg
        let total_seconds = MAX_X * MAX_Y;
        for seconds in 1..total_seconds + 1 {
            if seconds % 100 == 0 {
                println!("{}/{}", seconds, total_seconds);
            }
            // let mut center_top = false;
            for robot in robots.iter_mut() {
                robot.position.x = (robot.position.x + robot.velocity.x) % MAX_X;
                robot.position.y = (robot.position.y + robot.velocity.y) % MAX_Y;
                if robot.position.x < 0 {
                    robot.position.x += MAX_X;
                }
                if robot.position.y < 0 {
                    robot.position.y += MAX_Y;
                }
                // if robot.position.x == MAX_X / 2 && robot.position.y == 0 {
                //     center_top = true;
                // }
            }
            // if center_top {
            //     println!("candidate at {} seconds", seconds);
            //     std::fs::write(format!("{}.txt", seconds), show_state(&robots, false)).unwrap();
            // }
            if check_pattern(&robots) {
                println!("found at {} seconds", seconds);
                println!("{}", show_state(&robots, false));
                break;
            }
        }
    }

    Ok(())
}
