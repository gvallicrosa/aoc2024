use std::collections::{HashMap, VecDeque};

#[derive(Debug, PartialEq, Eq, Hash)]
struct Computation {
    stone: usize,
    blinks: usize,
}

fn main() -> Result<(), std::io::Error> {
    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        let stones: VecDeque<usize> = line
            .split_whitespace()
            .map(|v| v.parse().unwrap())
            .collect();

        // part 1
        //   0 => 1
        //   even digits XY => X, Y  (or XXYY => XX, YY)
        //   _ => X * 2024
        {
            let blinks = 25;
            let mut memory = HashMap::new();
            let mut count = 0;
            for stone in stones.iter() {
                count += compute(*stone, blinks, &mut memory);
            }
            dbg!(count);
        }
        {
            let blinks = 75;
            let mut memory = HashMap::new();
            let mut count = 0;
            for stone in stones {
                count += compute(stone, blinks, &mut memory);
            }
            dbg!(count);
        }
    }

    Ok(())
}

fn count_digits(mut value: usize) -> usize {
    // Base case
    if value == 0 {
        return 1;
    }
    let mut count = 0;
    // Iterate till n has digits remaining
    while value != 0 {
        // Remove rightmost digit
        value /= 10;
        // Increment digit count by 1
        count += 1;
    }
    return count;
}

fn compute(stone: usize, blinks: usize, memory: &mut HashMap<Computation, usize>) -> usize {
    if blinks == 0 {
        return 1;
    }
    let c = Computation { stone, blinks };
    if memory.contains_key(&c) {
        return memory[&c];
    } else {
        if stone == 0 {
            // 0 => 1
            let res = compute(1, blinks - 1, memory);
            memory.insert(c, res);
            return res;
        } else if count_digits(stone) % 2 == 0 {
            // XY => X, Y     XXYY => XX, YY
            let reduction = 10usize.pow((count_digits(stone) / 2) as u32);
            let left = stone / reduction;
            let right = stone - left * reduction;
            let res = compute(left, blinks - 1, memory) + compute(right, blinks - 1, memory);
            memory.insert(c, res);
            return res;
        } else {
            let res = compute(stone * 2024, blinks - 1, memory);
            memory.insert(c, res);
            return res;
        }
    }
}
