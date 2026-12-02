use crate::AdventDay;

pub struct Day02 {
    input: String,
}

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

impl Day02 {
    fn instructions(&self) -> Vec<Color> {
        self.input
            .chars()
            .take_while(|&c| Color::try_from(c).is_ok())
            .flat_map(Color::try_from)
            .collect()
    }

    fn execute_instructions(&self, instructions: &[Color]) -> usize {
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
}

impl AdventDay for Day02 {
    fn new(input: String) -> Self {
        Self { input }
    }

    fn part_one(&self) -> String {
        let score = self.execute_instructions(&self.instructions());

        score.to_string()
    }

    fn part_two(&self) -> String {
        let mut instructions = self.instructions();
        instructions.sort();

        let score = self.execute_instructions(&instructions);

        score.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one() {
        let cases = [("roygbv", "11"), ("vbgyor", "30"), ("vvvvvv", "35")];

        for (input_str, expected) in cases {
            let input = Day02::new(input_str.to_string());
            assert_eq!(input.part_one(), expected);
        }
    }

    #[test]
    fn part_two() {
        let cases = [
            ("vrvbvg", "33"),
            ("groovyyoyo", "55"),
            ("roygbvroygbvroygbv", "103"),
        ];

        for (input_str, expected) in cases {
            let input = Day02::new(input_str.to_string());
            assert_eq!(input.part_two(), expected);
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
