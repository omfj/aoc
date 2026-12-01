use itertools::Itertools;

use crate::AdventDay;
use std::collections::HashMap;

pub struct Day01 {
    input: String,
}

impl AdventDay for Day01 {
    fn new(input: String) -> Self {
        Self { input }
    }

    fn part_one(&self) -> String {
        let mut counter = HashMap::new();
        for line in self.input.lines() {
            let number: i32 = line.parse().unwrap();
            *counter.entry(number).or_insert(0) += 1;
        }
        let three_most_common: Vec<_> = counter
            .iter()
            .sorted_by(|a, b| b.1.cmp(a.1))
            .take(3)
            .collect();

        let sum: i32 = three_most_common.iter().map(|(num, _)| **num).product();

        sum.to_string()
    }

    fn part_two(&self) -> String {
        let mut counter = HashMap::new();
        for line in self.input.lines() {
            let number: i32 = line.parse().unwrap();
            *counter.entry(number).or_insert(0) += 1;
        }
        let three_most_common: Vec<_> = counter
            .iter()
            .sorted_by(|a, b| a.1.cmp(b.1))
            .take(3)
            .collect();

        let sum: i32 = three_most_common.iter().map(|(num, _)| **num).product();

        sum.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;

    #[test]
    fn part_one() {
        let day01 = Day01::new(DATA.to_string());
        assert_eq!(day01.part_one(), "186276");
    }

    #[test]
    #[ignore]
    fn part_two() {
        let day01 = Day01::new(DATA.to_string());
        assert_eq!(day01.part_two(), "193050");
    }
}
