use std::collections::VecDeque;

#[derive(Debug)]
struct Rule {
    before: usize,
    anchor: usize,
}

impl Rule {
    fn new(before: usize, anchor: usize) -> Self {
        Rule {
            before: before,
            anchor: anchor,
        }
    }
    fn complies(&self, pages: &[usize]) -> bool {
        let before_index = pages.iter().position(|v| *v == self.before);
        let anchor_index = pages.iter().position(|v| *v == self.anchor);
        if before_index.is_none() || anchor_index.is_none() {
            // rule cannot be violated
            return true;
        }
        return before_index.unwrap() < anchor_index.unwrap();
    }
    fn fails_at(&self, pages: &VecDeque<usize>) -> Option<usize> {
        let before_index = pages.iter().position(|v| *v == self.before);
        let anchor_index = pages.iter().position(|v| *v == self.anchor);
        if before_index.is_none() || anchor_index.is_none() {
            // rule cannot be violated
            return None;
        }
        if before_index.unwrap() < anchor_index.unwrap() {
            return None;
        }
        return Some(anchor_index.unwrap());
    }
}

fn all_comply(pages: &VecDeque<usize>, rules: &[Rule]) -> bool {
    for rule in rules.iter() {
        if !rule.fails_at(pages).is_none() {
            return false;
        }
    }
    return true;
}

fn make_comply(pages: &[usize], rules: &[Rule]) -> Vec<usize> {
    let mut reordered: VecDeque<_> = pages.iter().map(|v| *v).collect();
    while !all_comply(&reordered, rules) {
        for rule in rules.iter() {
            if let Some(index) = rule.fails_at(&reordered) {
                let element = reordered.remove(index).unwrap();
                reordered.push_back(element);
            }
        }
    }
    reordered.iter().map(|v| *v).collect()
}

fn main() -> Result<(), std::io::Error> {
    let mut rules = Vec::new();
    let mut sum = 0;
    let mut sum_part2 = 0;
    let mut reading_rules = true;

    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        if reading_rules {
            if line.len() == 0 {
                reading_rules = false;
                continue;
            }

            let numbers: Vec<usize> = line.split("|").map(|v| v.parse().unwrap()).collect();
            rules.push(Rule::new(numbers[0], numbers[1]));
        } else {
            // reading printed pages
            let pages: Vec<usize> = line.split(",").map(|v| v.parse().unwrap()).collect();
            let mut valid = true;
            for rule in rules.iter() {
                if !rule.complies(&pages) {
                    valid = false;
                    println!("{:?} in {:?}", rule, &pages);
                    let reordered = make_comply(&pages, &rules);
                    let middle = reordered[reordered.len() / 2];
                    println!("  reordered {}", middle);
                    sum_part2 += middle;
                    break;
                }
            }
            if valid {
                let middle = pages[pages.len() / 2];
                println!("valid {}", middle);
                sum += middle;
            }
        }
    }

    // part 1
    // page ordering rules X|Y
    // pages to produce in each update
    dbg!(sum);

    // part 2
    // reorder invalid ones
    dbg!(sum_part2);

    Ok(())
}
