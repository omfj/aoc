use crate::utils::CountDigits;
use std::collections::HashSet;
use std::iter;
use std::str::FromStr;

use itertools::Itertools;

/// Represents a button on the microwave (calculator / machine)
#[derive(Copy, Clone, Debug, PartialEq)]
enum Button {
    /// Append a value to the displayed value
    Appned(u64),
    /// Multiply the displayed value by a value
    Multiply(u64),
    /// Divide the displayed value by a value
    Divide(u64),
    /// Replace all instances of a value in the displayed value with another value
    Replace(u64, u64),
    /// Replace the displayed value with the octal representation
    Octal,
    /// Remove the rightmost digit of the displayed value
    Backspace,
}

impl FromStr for Button {
    type Err = ();

    /// Parses a string into a Button enum variant.
    ///
    /// A button is encapsulated in square brackets, e.g., "[A]", where A is a number or command.
    ///
    /// - [A] - Append
    /// - [*A] - Multiply
    /// - [/A] - Divide
    /// - [A->B] - Replace A with B
    /// - [oct]
    /// - [bksp]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if !s.starts_with('[') || !s.ends_with(']') {
            return Err(());
        }
        let content = &s[1..s.len() - 1];
        match content {
            "oct" => Ok(Button::Octal),
            "bksp" => Ok(Button::Backspace),
            _ if content.starts_with('*') => {
                let value = content[1..].parse::<u64>().unwrap();
                Ok(Button::Multiply(value))
            }
            _ if content.starts_with('/') => {
                let value = content[1..].parse::<u64>().unwrap();
                Ok(Button::Divide(value))
            }
            _ if content.contains("->") => {
                let parts: Vec<&str> = content.split("->").collect();
                if parts.len() != 2 {
                    return Err(());
                }
                let from = parts[0].parse::<u64>().unwrap();
                let to = parts[1].parse::<u64>().unwrap();
                Ok(Button::Replace(from, to))
            }
            _ => {
                let value = content.parse::<u64>().unwrap();
                Ok(Button::Appned(value))
            }
        }
    }
}

#[derive(Clone, Debug)]
struct Microwave {
    display: u64,
}

impl Microwave {
    fn new() -> Self {
        Microwave { display: 0 }
    }

    fn display(&self) -> u64 {
        self.display
    }

    fn set_display(&mut self, value: u64) {
        self.display = value;
    }

    fn press(&mut self, button: &Button) {
        match button {
            Button::Appned(value) => {
                self.set_display(self.display * 10 + value);
            }
            Button::Multiply(value) => {
                let new_display = self.display * value;
                self.set_display(new_display);
            }
            Button::Divide(value) => {
                if value != &0 {
                    let new_display = self.display / value;
                    self.set_display(new_display);
                }
            }
            Button::Replace(from, to) => {
                let mut new_display = 0;
                let mut multiplier = 1;
                let mut tmp = self.display;

                if self.display == 0 && from == &0 {
                    self.set_display(*to);
                    return;
                }

                while tmp > 0 {
                    let digit = tmp % 10;
                    if &digit == from {
                        new_display += to * multiplier;
                    } else {
                        new_display += digit * multiplier;
                    }
                    multiplier *= 10;
                    tmp /= 10;
                }

                self.set_display(new_display);
            }
            Button::Octal => {
                let oct = format!("{:o}", self.display);
                self.set_display(oct.parse::<u64>().unwrap_or(0));
            }
            Button::Backspace => {
                let new_display = self.display / 10;
                self.set_display(new_display);
            }
        }
    }
}

/// Parse the input into a vector of Option<Button> enums, where None represents no button pressed.
fn parse_buttons(input: &str) -> Vec<Option<Button>> {
    input
        .split_whitespace()
        .map(|s| Some(s.parse::<Button>().unwrap()))
        .chain(iter::once(None)) // Add a None to represent no button pressed
        .collect::<Vec<Option<Button>>>()
}

pub fn part_one(input: &str) -> u64 {
    let mut results = HashSet::new();

    let buttons = parse_buttons(input);
    // Try all possible combinations of button presses up to 3 presses (technically always 3
    // presses, but some may be None :) ).
    for to_press in iter::repeat_n(&buttons, 3).multi_cartesian_product() {
        let mut microwave = Microwave::new();

        for button in to_press {
            if let Some(button) = button {
                microwave.press(&button);
            }
        }

        results.insert(microwave.display());
    }

    results.iter().sum()
}

pub fn part_two(input: &str) -> u64 {
    let mut results = HashSet::new();
    let mut microwave = Microwave::new();

    let buttons = parse_buttons(input);

    // Search all possible combinations of button presses recursively, allowing for any number of
    // presses.
    //
    // Stop deeper searches if the displayed value contains more than 4 digits or if we already
    // have the displayed value in the results set.
    fn press_buttons(
        microwave: &mut Microwave,
        buttons: &[Option<Button>],
        results: &mut HashSet<u64>,
    ) {
        for button in buttons {
            let mut new_microwave = microwave.clone();

            if let Some(button) = button {
                new_microwave.press(button);
            }

            if new_microwave.display().digits() > 4 {
                continue;
            }

            // Do not recurse if the display is already in the results set
            if results.insert(new_microwave.display()) {
                press_buttons(&mut new_microwave, buttons, results);
            }
        }
    }

    press_buttons(&mut microwave, &buttons, &mut results);

    results.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        assert_eq!(part_one("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn part_two_example() {
        assert_eq!(part_two("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }
}
