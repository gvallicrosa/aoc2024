fn main() -> Result<(), std::io::Error> {
    let mut left = Vec::new();
    let mut right = Vec::new();

    for line in include_str!("../input_example.txt")
        // for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        let numbers: Vec<i64> = line
            .split_whitespace()
            .map(|v| v.parse().unwrap())
            .collect();
        left.push(numbers[0]);
        right.push(numbers[1]);
    }

    left.sort();
    right.sort();

    // part 1
    {
        let mut sum = 0;

        for (l, r) in left.iter().zip(right.clone()) {
            sum += (l - r).abs();
        }
        dbg!(sum);
    }

    // part 2
    {
        let mut sum = 0;

        for l in left.iter() {
            let c = right.iter().filter(|v| *v == l).count();
            sum += l * (c as i64);
        }
        dbg!(sum);
    }

    Ok(())
}
