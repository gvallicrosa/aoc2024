struct Computer {
    reg_a: usize,
    reg_b: usize,
    reg_c: usize,
    pointer: usize,
}

impl Computer {
    fn new(reg_a: usize, reg_b: usize, reg_c: usize) -> Self {
        Self {
            reg_a,
            reg_b,
            reg_c,
            pointer: 0,
        }
    }
    fn combo(&self, operand: usize) -> usize {
        match operand {
            0 | 1 | 2 | 3 => operand,
            4 => self.reg_a,
            5 => self.reg_b,
            6 => self.reg_c,
            _ => unreachable!(),
        }
    }
    fn compute(&mut self, program: &[usize]) -> String {
        let mut out = Vec::new();
        loop {
            if self.pointer >= program.len() {
                // halt
                return out.iter().map(|v| format!("{}", v)).collect();
            }
            let opcode = program[self.pointer];
            let operand = program[self.pointer + 1];
            println!(
                "p: {}, opcode: {}, operand: {}",
                self.pointer, opcode, operand
            );
            println!("  a: {}, b: {}, c: {}", self.reg_a, self.reg_b, self.reg_c);
            // advance pointer
            if opcode != 3 || self.reg_a == 0 {
                self.pointer += 2;
            }
            // do the operation
            match opcode {
                0 => {
                    // Adv: division A / (2 ^ combo) => A
                    self.reg_a = self.reg_a / (2usize.pow(self.combo(operand) as u32) as usize);
                }
                1 => {
                    // Bxl: bitwise xor B ^ literal => B
                    self.reg_b = self.reg_b ^ operand;
                }
                2 => {
                    // Bst: combo % 8 => B
                    self.reg_b = self.combo(operand) % 8;
                }
                3 => {
                    // Jnz: nothing if A == 0 else jump by literal
                    if self.reg_a != 0 {
                        self.pointer = operand;
                    }
                }
                4 => {
                    // Bxc: bitwise xor B ^ C => B
                    self.reg_b = self.reg_b ^ self.reg_c;
                }
                5 => {
                    // Out: combo % 8 => output
                    out.push(self.combo(operand) % 8);
                }
                6 => {
                    // Bdv: same as Adv but store in B
                    self.reg_b = self.reg_a / (2usize.pow(self.combo(operand) as u32) as usize);
                }
                7 => {
                    // Cdv: same as Adv but store in B
                    self.reg_c = self.reg_a / (2usize.pow(self.combo(operand) as u32) as usize);
                }
                _ => unreachable!(),
            }
        }
    }
}

fn main() -> Result<(), std::io::Error> {
    let mut register_a = 0;
    let mut register_b = 0;
    let mut register_c = 0;

    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        // Register A: 729
        // Register B: 0
        // Register C: 0
        // Program: 0,1,5,4,3,0
        if line.starts_with("Register A:") {
            register_a = line.split(": ").skip(1).next().unwrap().parse().unwrap();
        } else if line.starts_with("Register B:") {
            register_b = line.split(": ").skip(1).next().unwrap().parse().unwrap();
        } else if line.starts_with("Register C:") {
            register_c = line.split(": ").skip(1).next().unwrap().parse().unwrap();
        } else if line.starts_with("Program:") {
            let program: Vec<usize> = line
                .split(": ")
                .skip(1)
                .next()
                .unwrap()
                .split(",")
                .map(|v| v.parse().unwrap())
                .collect();
            let mut comp = Computer::new(register_a, register_b, register_c);
            dbg!(comp.compute(&program));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combo() {
        // If register C contains 9, the program 2,6 would set register B to 1.
        let comp = Computer {
            reg_a: 10,
            reg_b: 11,
            reg_c: 12,
            pointer: 0,
        };
        assert_eq!(comp.combo(0), 0);
        assert_eq!(comp.combo(1), 1);
        assert_eq!(comp.combo(2), 2);
        assert_eq!(comp.combo(3), 3);
        assert_eq!(comp.combo(4), comp.reg_a);
        assert_eq!(comp.combo(5), comp.reg_b);
        assert_eq!(comp.combo(6), comp.reg_c);
    }
    #[test]
    fn test_1() {
        // If register C contains 9, the program 2,6 would set register B to 1.
        let mut comp = Computer {
            reg_a: 0,
            reg_b: 0,
            reg_c: 9,
            pointer: 0,
        };
        comp.compute(&[2, 6]);
        assert_eq!(comp.reg_b, 1);
    }
    #[test]
    fn test_2() {
        // If register A contains 10, the program 5,0,5,1,5,4 would output 0,1,2.
        let mut comp = Computer {
            reg_a: 10,
            reg_b: 0,
            reg_c: 0,
            pointer: 0,
        };
        let out = comp.compute(&[5, 0, 5, 1, 5, 4]);
        assert_eq!(out, "012");
    }
    #[test]
    fn test_3() {
        // If register A contains 2024, the program 0,1,5,4,3,0 would output 4,2,5,6,7,7,7,7,3,1,0 and leave 0 in register A.
        let mut comp = Computer {
            reg_a: 2024,
            reg_b: 0,
            reg_c: 0,
            pointer: 0,
        };
        let out = comp.compute(&[0, 1, 5, 4, 3, 0]);
        assert_eq!(out, "42567777310");
        assert_eq!(comp.reg_a, 0);
    }
    #[test]
    fn test_4() {
        // If register B contains 29, the program 1,7 would set register B to 26.
        let mut comp = Computer {
            reg_a: 0,
            reg_b: 29,
            reg_c: 0,
            pointer: 0,
        };
        comp.compute(&[1, 7]);
        assert_eq!(comp.reg_b, 26);
    }
    #[test]
    fn test_5() {
        // If register B contains 2024 and register C contains 43690, the program 4,0 would set register B to 44354.
        let mut comp = Computer {
            reg_a: 0,
            reg_b: 2024,
            reg_c: 43690,
            pointer: 0,
        };
        comp.compute(&[4, 0]);
        assert_eq!(comp.reg_b, 44354);
    }
}
