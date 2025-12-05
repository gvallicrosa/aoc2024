fn main() -> Result<(), std::io::Error> {
    let mut sum = 0;
    let mut sum_part2 = 0;

    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        let mut iter = line.split(": ");
        let test_value = iter.next().unwrap().parse::<usize>().unwrap();
        let numbers: Vec<usize> = iter
            .next()
            .unwrap()
            .split_whitespace()
            .map(|v| v.parse().unwrap())
            .collect();

        let num_operators = numbers.len() - 1;
        for options in 0..2usize.pow(num_operators as u32) {
            let mut res = numbers[0];
            for index in 0..num_operators {
                let next_num = numbers[1 + index];
                if (options & (1 << index)) > 0 {
                    // add
                    res += next_num;
                } else {
                    // multiply
                    res *= next_num;
                }
            }
            if res == test_value {
                sum += test_value;
                break;
            }
        }
        for options in 0..3usize.pow(num_operators as u32) {
            let mut res = numbers[0];
            for index in 0..num_operators {
                let next_num = numbers[1 + index];

                let reduced = options / 3usize.pow(index as u32);
                match reduced % 3 {
                    0 => res += next_num,
                    1 => res *= next_num,
                    2 => res = res * 10usize.pow((next_num as f64).log10() as u32 + 1) + next_num,
                    _ => unreachable!(),
                }
            }
            if res == test_value {
                sum_part2 += test_value;
                break;
            }
        }
    }

    // part 1
    dbg!(sum);

    // part 2
    dbg!(sum_part2);

    Ok(())
}
