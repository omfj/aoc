// o??v???y = 5
// ovyvo|ovy
fn min_needed_instructions(barcode: &str) -> usize {
    // Try every possible subsequence length from 1 to the length of the barcode
    for len in 1..=barcode.len() {
        let mut is_repeating = true;
        let mut pattern = vec![None; len];

        for (i, c) in barcode.chars().enumerate() {
            // Skip unknown colors
            if c == '?' {
                continue;
            }

            // Check if the color can fit into the current pattern
            let pos = i % len;
            match pattern[pos] {
                // Position is already in use, we need to expand the pattern length
                Some(existing) if existing != c => {
                    is_repeating = false;
                    break;
                }
                _ => pattern[pos] = Some(c),
            }
        }

        if is_repeating {
            return len;
        }
    }

    usize::MAX
}

pub fn part_one(input: &str) -> usize {
    let lines: Vec<_> = input.lines().collect();
    lines.iter().map(|line| min_needed_instructions(line)).sum()
}

pub fn part_two(input: &str) -> usize {
    let input = input.replace("\n", ""); // flatten to one single line
    min_needed_instructions(input.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example_1() {
        assert_eq!(part_one("o??v???y"), 5);
    }

    #[test]
    fn part_one_example_2() {
        assert_eq!(part_one("??bg?v??"), 4);
    }

    #[test]
    fn part_one_example_3() {
        assert_eq!(part_one("??b?????"), 1);
    }

    #[test]
    fn part_one_example_4() {
        assert_eq!(part_one("???"), 1);
    }

    #[test]
    fn part_one_example_full() {
        let full = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"#;
        assert_eq!(part_one(full), 16);
    }

    #[test]
    fn part_two_example() {
        let case = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!(part_two(case), 16);
    }
}
