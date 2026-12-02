use itertools::Itertools;

pub enum Freqvency {
    Most,
    Least,
}

fn parse_input(input: &str) -> impl Iterator<Item = u32> + '_ {
    input.lines().map(|line| line.parse::<u32>().unwrap())
}

fn product_of_top_n(input: &str, n: usize, freqcency: Freqvency) -> u32 {
    parse_input(input)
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

pub fn part_one(input: &str) -> u32 {
    product_of_top_n(input, 3, Freqvency::Most)
}

pub fn part_two(input: &str) -> u32 {
    product_of_top_n(input, 3, Freqvency::Least)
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
    fn part_one_example() {
        assert_eq!(part_one(DATA), 186276);
    }

    #[test]
    fn part_two_example() {
        assert_eq!(part_two(DATA), 193050);
    }
}
