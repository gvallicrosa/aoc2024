fn is_safe(numbers: &[i64]) -> bool {
    let mut all_decrease = true;
    let mut all_increase = true;
    let mut all_at_1_or_3 = true;
    for (prev, curr) in numbers.iter().zip(numbers.iter().skip(1)) {
        let diff = curr - prev;
        if 1 <= diff.abs() && diff.abs() <= 3 {
            if diff > 0 {
                all_decrease = false;
            } else if diff < 0 {
                all_increase = false;
            }
        } else {
            all_at_1_or_3 = false;
            break;
        }
    }
    if all_at_1_or_3 && (all_increase || all_decrease) {
        return true;
    }
    false
}

fn main() -> Result<(), std::io::Error> {
    let mut safe_levels = 0;
    let mut safe_levels_part_2 = 0;

    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        let numbers: Vec<i64> = line
            .split_whitespace()
            .map(|v| v.parse().unwrap())
            .collect();

        // part 1
        // The levels are either all increasing or all decreasing.
        // Any two adjacent levels differ by at least one and at most three.
        if is_safe(&numbers) {
            safe_levels += 1;
            safe_levels_part_2 += 1; // part 2: still good
        } else {
            // part 2
            // also try to remove a single level
            let mut skipping = Vec::with_capacity(numbers.len());
            for i in 0..numbers.len() {
                skipping.clear();
                for (j, item) in numbers.iter().enumerate() {
                    if i != j {
                        skipping.push(*item);
                    }
                }
                if is_safe(&skipping) {
                    safe_levels_part_2 += 1;
                    break;
                }
            }
        }
    }

    // part 1
    dbg!(safe_levels);

    // part 2
    dbg!(safe_levels_part_2);

    Ok(())
}
