use std::fmt;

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

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() -> Result<(), std::io::Error> {
    let mut buttons_a = Vec::new();
    let mut buttons_b = Vec::new();
    let mut buttons_goal = Vec::new();

    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        // Button A: X+94, Y+34
        // Button B: X+22, Y+67
        // Prize: X=8400, Y=5400
        //
        // Button A: X+26, Y+66
        if line.starts_with("Button A:") {
            let x: i64 = line
                .split("X")
                .skip(1)
                .next()
                .unwrap()
                .split(", ")
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let y: i64 = line.split("Y").skip(1).next().unwrap().parse().unwrap();
            buttons_a.push(Point::new(x, y));
        } else if line.starts_with("Button B:") {
            let x: i64 = line
                .split("X")
                .skip(1)
                .next()
                .unwrap()
                .split(", ")
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let y: i64 = line.split("Y").skip(1).next().unwrap().parse().unwrap();
            buttons_b.push(Point::new(x, y));
        } else if line.starts_with("Prize:") {
            let x: i64 = line
                .split("X=")
                .skip(1)
                .next()
                .unwrap()
                .split(", ")
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let y: i64 = line.split("Y=").skip(1).next().unwrap().parse().unwrap();
            buttons_goal.push(Point::new(x, y));
        }
    }

    println!("total {}", buttons_a.len());
    for i in 0..buttons_a.len() {
        println!(
            "A {}, B {}, GOAL {}",
            buttons_a[i], buttons_b[i], buttons_goal[i]
        );
    }

    // part 1
    {
        let a_cost = 3;
        let b_cost = 1;
        let mut sum = 0;
        for i in 0..buttons_a.len() {
            let mut eq0 = (buttons_a[i].x, buttons_b[i].x, buttons_goal[i].x);
            let mut eq1 = (buttons_a[i].y, buttons_b[i].y, buttons_goal[i].y);
            let eq0_copy = eq0.clone();
            // eq0 *= eq1.A
            eq0.0 *= eq1.0;
            eq0.1 *= eq1.0;
            eq0.2 *= eq1.0;
            // eq1 *= eq0.A
            eq1.0 *= eq0_copy.0;
            eq1.1 *= eq0_copy.0;
            eq1.2 *= eq0_copy.0;
            // eq1 -= eq0
            eq1.0 -= eq0.0;
            eq1.1 -= eq0.1;
            eq1.2 -= eq0.2;
            assert!(eq1.0 == 0);
            let b = eq1.2 / eq1.1;
            let b_rem = eq1.2 % eq1.1;
            let a = (eq0.2 - eq0.1 * b) / eq0.0;
            let a_rem = (eq0.2 - eq0.1 * b) % eq0.0;
            println!("a={} ({}) b={} ({})", a, a_rem, b, b_rem);
            if b_rem == 0 && a_rem == 0 {
                println!("  {} has solution a={} b={}", i, a, b);
                sum += a * a_cost + b * b_cost;
            }
        }
        dbg!(sum);
    }
    // part 2
    {
        let a_cost = 3;
        let b_cost = 1;
        let mut sum = 0;
        for i in 0..buttons_a.len() {
            let mut eq0 = (
                buttons_a[i].x,
                buttons_b[i].x,
                buttons_goal[i].x + 10_000_000_000_000,
            );
            let mut eq1 = (
                buttons_a[i].y,
                buttons_b[i].y,
                buttons_goal[i].y + 10_000_000_000_000,
            );
            let eq0_copy = eq0.clone();
            // eq0 *= eq1.A
            eq0.0 *= eq1.0;
            eq0.1 *= eq1.0;
            eq0.2 *= eq1.0;
            // eq1 *= eq0.A
            eq1.0 *= eq0_copy.0;
            eq1.1 *= eq0_copy.0;
            eq1.2 *= eq0_copy.0;
            // eq1 -= eq0
            eq1.0 -= eq0.0;
            eq1.1 -= eq0.1;
            eq1.2 -= eq0.2;
            assert!(eq1.0 == 0);
            let b = eq1.2 / eq1.1;
            let b_rem = eq1.2 % eq1.1;
            let a = (eq0.2 - eq0.1 * b) / eq0.0;
            let a_rem = (eq0.2 - eq0.1 * b) % eq0.0;
            println!("a={} ({}) b={} ({})", a, a_rem, b, b_rem);
            if b_rem == 0 && a_rem == 0 {
                println!("  {} has solution a={} b={}", i, a, b);
                sum += a * a_cost + b * b_cost;
            }
        }
        dbg!(sum);
    }

    Ok(())
}
