#[derive(Debug, Clone, Copy, Ord, PartialOrd, PartialEq, Eq)]
enum Color {
    Red,
    Violet,
    Blue,
    Green,
    Yellow,
    Orange,
}

const PATTERN: [Color; 6] = [
    Color::Red,
    Color::Orange,
    Color::Yellow,
    Color::Green,
    Color::Blue,
    Color::Violet,
];

impl TryFrom<char> for Color {
    type Error = ();

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            _ => Err(()),
        }
    }
}

fn instructions(input: &str) -> Vec<Color> {
    input
        .chars()
        .take_while(|&c| Color::try_from(c).is_ok())
        .flat_map(Color::try_from)
        .collect()
}

fn execute_instructions(instructions: &[Color]) -> usize {
    let mut score = 0;

    let mut waypoints = PATTERN.iter().cycle();
    waypoints.next();

    for instr in instructions {
        for color in waypoints.by_ref() {
            score += 1;
            if color == instr {
                break;
            }
        }
    }

    score
}

pub fn part_one(input: &str) -> usize {
    execute_instructions(&instructions(input))
}

pub fn part_two(input: &str) -> usize {
    let mut instructions = instructions(input);
    instructions.sort();
    execute_instructions(&instructions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let cases = [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)];

        for (input_str, expected) in cases {
            assert_eq!(part_one(input_str), expected);
        }
    }

    #[test]
    fn part_two_example() {
        let cases = [
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (input_str, expected) in cases {
            assert_eq!(part_two(input_str), expected);
        }
    }

    #[test]
    fn sort_correctly() {
        let mut colors = vec![
            Color::Red,
            Color::Yellow,
            Color::Blue,
            Color::Red,
            Color::Yellow,
            Color::Blue,
        ];

        colors.sort();

        assert_eq!(
            vec![
                Color::Red,
                Color::Red,
                Color::Blue,
                Color::Blue,
                Color::Yellow,
                Color::Yellow
            ],
            colors
        );
    }
}
