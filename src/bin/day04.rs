fn main() -> Result<(), std::io::Error> {
    let mut data = Vec::new();

    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        let row: Vec<_> = line.chars().collect();
        data.push(row);
    }

    println!("data {}x{}", data.len(), data[0].len());
    let mut sum = 0;
    let mut sum_part2 = 0;
    let increments = vec![
        (1, 0),   // down
        (-1, 0),  // up
        (0, 1),   // right
        (0, -1),  // left
        (-1, -1), // top-left
        (-1, 1),  // top-right
        (1, 1),   // bottom-right
        (1, -1),  // bottom-left
    ];
    for r in 0..data.len() {
        for c in 0..data[0].len() {
            // part 1
            if data[r][c] == 'X' {
                let mut valid: Vec<bool> = increments.iter().map(|_| true).collect();
                for (i_letter, letter) in "XMAS".chars().enumerate().skip(1) {
                    for (i_inc, (dr, dc)) in increments.iter().enumerate() {
                        if valid[i_inc] {
                            let r_index = (r as i32) + (i_letter as i32) * dr;
                            let c_index = (c as i32) + (i_letter as i32) * dc;
                            if r_index >= 0
                                && r_index < data.len() as i32
                                && c_index >= 0
                                && c_index < data[0].len() as i32
                            {
                                if letter != data[r_index as usize][c_index as usize] {
                                    valid[i_inc] = false;
                                }
                            } else {
                                valid[i_inc] = false;
                            }
                        }
                    }
                }
                for v in valid {
                    if v {
                        sum += 1;
                    }
                }
            }
            // part 2
            else if data[r][c] == 'A' {
                // S.S
                // .A.
                // M.M
                if r > 0 && r + 1 < data.len() && c > 0 && c + 1 < data[0].len() {
                    let top_left = data[r - 1][c - 1];
                    let top_right = data[r - 1][c + 1];
                    if (top_left == 'M' || top_left == 'S')
                        && (top_right == 'M' || top_right == 'S')
                    {
                        let bottom_right = if top_left == 'M' { 'S' } else { 'M' };
                        let bottom_left = if top_right == 'M' { 'S' } else { 'M' };
                        if data[r + 1][c + 1] == bottom_right && data[r + 1][c - 1] == bottom_left {
                            sum_part2 += 1;
                        }
                    }
                }
            }
        }
    }

    dbg!(sum);
    dbg!(sum_part2);

    Ok(())
}
