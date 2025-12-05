use regex::Regex;

// #[derive(Debug)]
// enum Operation {
//     Do { index: usize },
//     Dont { index: usize },
//     Mul { index: usize, value: usize },
// }

// impl Operation {
//     fn index(&self) -> usize {
//         match self {
//             Operation::Do { index } => *index,
//             Operation::Dont { index } => *index,
//             Operation::Mul { index, value: _ } => *index,
//         }
//     }
// }

fn main() -> Result<(), std::io::Error> {
    // let mut operations = Vec::new();
    let re = Regex::new(r"(mul\(\d{1,3},\d{1,3}\)|do\(\)|don't\(\))").unwrap();
    let re_mul = Regex::new(r"mul\((\d{1,3}),(\d{1,3})\)").unwrap();
    let mut enabled = true;
    let mut sum = 0;
    let mut sum_part2 = 0;
    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        for m in re.find_iter(line).map(|m| m.as_str()) {
            if m.starts_with("do(") {
                enabled = true;
            } else if m.starts_with("don't(") {
                enabled = false;
            } else if m.starts_with("mul(") {
                let caps = re_mul.captures(m).unwrap();
                dbg!(&caps);
                let value = caps.get(1).unwrap().as_str().parse::<usize>().unwrap()
                    * caps.get(2).unwrap().as_str().parse::<usize>().unwrap();

                sum += value;
                if enabled {
                    sum_part2 += value;
                }
            }
        }
        // results.push((path, lineno.parse::<u64>()?, line));
        // let mut index = 0;
        // while index < line.len() - 1 {
        //     let rest = &line[index..];
        //     // dbg!(index, rest);
        //     if let Some(mul_index) = rest.find("mul(") {
        //         let from_mul = &rest[mul_index + "mul(".len()..];
        //         // dbg!(mul_index, from_mul);
        //         if let Some(close_index) = from_mul.find(")") {
        //             let candidate = &from_mul[..close_index];
        //             // dbg!(close_index, candidate);
        //             let mut valid = true;
        //             for c in candidate.chars() {
        //                 if c.is_digit(10) || c == ',' {
        //                 } else {
        //                     valid = false;
        //                     break;
        //                 }
        //             }
        //             // dbg!(
        //             //     &line[mul_index..mul_index + "mul(".len() + close_index + 1],
        //             //     valid
        //             // );
        //             if valid {
        //                 let numbers: Vec<usize> =
        //                     candidate.split(",").map(|v| v.parse().unwrap()).collect();
        //                 sum += numbers[0] * numbers[1];
        //                 operations.push(Operation::Mul {
        //                     index: index + mul_index,
        //                     value: numbers[0] * numbers[1],
        //                 });
        //                 index += mul_index + "mul(".len() + close_index;
        //                 continue;
        //             }
        //         }
        //         index += mul_index + "mul(".len();
        //         continue;
        //     }
        //     break;
        // }

        // // part 2
        // index = 0;
        // while index < line.len() {
        //     let rest = &line[index..];
        //     if let Some(do_index) = rest.find("do()") {
        //         operations.push(Operation::Do {
        //             index: index + do_index,
        //         });
        //         index += do_index + "do()".len();
        //     } else {
        //         break;
        //     }
        // }
        // index = 0;
        // while index < line.len() {
        //     let rest = &line[index..];
        //     if let Some(do_index) = rest.find("don't()") {
        //         operations.push(Operation::Dont {
        //             index: index + do_index,
        //         });
        //         index += do_index + "don't()".len();
        //     } else {
        //         break;
        //     }
        // }
    }
    // part 1
    // only exactly correct "mul(123,456)"
    dbg!(sum);
    // {
    //     let mut sum = 0;
    //     for v in operations.iter() {
    //         if let Operation::Mul { index: _, value } = v {
    //             sum += value;
    //         }
    //     }
    //     dbg!(sum);
    // }

    // part 2
    // do() and don't() enable and disable mul()
    dbg!(sum_part2);
    // {
    //     let mut enabled = true;
    //     let mut sum = 0;
    //     operations.sort_by_key(|v| v.index());
    //     // dbg!(operations);
    //     for v in operations.iter() {
    //         match v {
    //             Operation::Do { index: _ } => enabled = true,
    //             Operation::Dont { index: _ } => enabled = false,
    //             Operation::Mul { index: _, value } => {
    //                 if enabled {
    //                     sum += value;
    //                 }
    //             }
    //         }
    //     }
    //     dbg!(sum);
    // }
    Ok(())
}
