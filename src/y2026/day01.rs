use itertools::Itertools;

use crate::AdventDay;

pub struct Day01 {
    input: String,
}

pub enum Freqvency {
    Most,
    Least,
}

impl Day01 {
    fn parse_input(&self) -> impl Iterator<Item = u32> + '_ {
        self.input.lines().map(|line| line.parse::<u32>().unwrap())
    }

    fn product_of_top_n(&self, n: usize, freqcency: Freqvency) -> u32 {
        self.parse_input()
            .counts()
            .iter()
            .sorted_by(|a, b| match freqcency {
                Freqvency::Most => b.1.cmp(a.1),
                Freqvency::Least => a.1.cmp(b.1),
            })
            .take(n)
            .map(|(k, _)| *k)
            .product::<u32>()
    }
}

impl AdventDay for Day01 {
    fn new(input: String) -> Self {
        Self { input }
    }

    fn part_one(&self) -> String {
        self.product_of_top_n(3, Freqvency::Most).to_string()
    }

    fn part_two(&self) -> String {
        self.product_of_top_n(3, Freqvency::Least).to_string()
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
    fn part_two() {
        let day01 = Day01::new(DATA.to_string());
        assert_eq!(day01.part_two(), "193050");
    }
}
