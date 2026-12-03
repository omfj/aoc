use std::str::FromStr;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Tile {
    Empty,
    Tree,
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Tile::Empty,
            '#' => Tile::Tree,
            _ => panic!("Invalid tile character: {}", c),
        }
    }
}

struct Grid {
    tiles: Vec<Vec<Tile>>,
}

impl FromStr for Grid {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let tiles = s
            .lines()
            .map(|line| line.chars().map(Tile::from).collect())
            .collect();
        Ok(Grid { tiles })
    }
}

impl Grid {
    /// Counts grid aligned squares of trees in NxM grid.
    fn count_squares(&self) -> usize {
        let mut count = 0;
        let rows = self.tiles.len();
        let cols = self.tiles[0].len();

        for i in 0..rows - 1 {
            for j in 0..cols - 1 {
                // Get the top-left corner
                if self.tiles[i][j] != Tile::Tree {
                    continue;
                }
                // Offset by one, we don't want to count the initial tree as a square
                for k in (j + 1)..cols {
                    if self.tiles[i][k] != Tile::Tree {
                        continue;
                    }
                    // Check bottom corners
                    let bottom_row = i + (k - j);
                    if bottom_row >= rows {
                        break;
                    }
                    let left_bottom = self.tiles[bottom_row][j];
                    let right_bottom = self.tiles[bottom_row][k];
                    if left_bottom == Tile::Tree && right_bottom == Tile::Tree {
                        count += 1;
                    }
                }
            }
        }

        count
    }

    /// Counts squares of trees in NxM grid, including rotated squares.
    fn count_squares_with_rotations(&self) -> usize {
        let mut count = 0;
        let rows = self.tiles.len();
        let cols = self.tiles[0].len();

        for i in 0..rows {
            for j in 0..cols {
                if self.tiles[i][j] != Tile::Tree {
                    continue;
                }

                // Search for the top corner inside of a smaller square downard and to the right
                // of the top left corner, using that as a root/reference.
                for a in i..rows {
                    for b in (j + 1)..cols {
                        if self.tiles[a][b] != Tile::Tree {
                            continue;
                        }

                        let delta_row = a - i;
                        let delta_col = b - j;

                        // Check bounds
                        let Some(left_col) = j.checked_sub(delta_row) else {
                            continue;
                        };
                        let Some(right_col) = b.checked_sub(delta_row) else {
                            continue;
                        };
                        let Some(left_row) = i.checked_add(delta_col).filter(|&r| r < rows) else {
                            continue;
                        };
                        let Some(right_row) = a.checked_add(delta_col).filter(|&r| r < rows) else {
                            continue;
                        };

                        let left_bottom = self.tiles[left_row][left_col];
                        let right_bottom = self.tiles[right_row][right_col];

                        if left_bottom == Tile::Tree && right_bottom == Tile::Tree {
                            count += 1;
                        }
                    }
                }
            }
        }

        count
    }
}

pub fn part_one(input: &str) -> usize {
    let map: Grid = input.parse().expect("failed to parse input");
    map.count_squares()
}

pub fn part_two(input: &str) -> usize {
    let map: Grid = input.parse().expect("failed to parse input");
    map.count_squares_with_rotations()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example_1() {
        let case = r##"#...#
.....
.....
.....
#...#
"##;

        assert_eq!(part_one(case), 1);
    }

    #[test]
    fn part_one_example_2() {
        let case = r##".#..#
.....
.....
.#..#
.....
"##;
        assert_eq!(part_one(case), 1);
    }

    #[test]
    fn part_one_example_3() {
        let case = r##".....
.....
.##..
.##..
.....
"##;

        assert_eq!(part_one(case), 1);
    }

    #[test]
    fn part_one_example_4() {
        let case = r##"#.###
.##.#
##.##
.#.#.
.##.#
"##;
        assert_eq!(part_one(case), 1);
    }

    #[test]
    fn part_one_example_5() {
        let case = r##"#..#
.##.
.##.
#..#
"##;

        assert_eq!(part_one(case), 2);
    }

    #[test]
    fn part_one_example_6() {
        let case = r##"#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"##;

        assert_eq!(part_one(case), 2);
    }

    #[test]
    fn part_one_example_7() {
        let case = r##"#.#.#
.....
#.#.#
.....
#.#.#
"##;

        assert_eq!(part_one(case), 5);
    }

    #[test]
    fn part_one_example_8() {
        let case = r##"#####
#####
#####
#####
#####
"##;

        assert_eq!(part_one(case), 30);
    }

    #[test]
    fn part_two_example_1() {
        let case = r##"#...#
.....
.....
.....
#...#
"##;

        assert_eq!(part_two(case), 1);
    }

    #[test]
    fn part_two_example_2() {
        let case = r##".#...
....#
.....
#....
...#.
"##;

        assert_eq!(part_two(case), 1);
    }

    #[test]
    fn part_two_example_3() {
        let case = r##"....#..
.......
#......
.......
......#
.......
..#....
"##;

        assert_eq!(part_two(case), 1);
    }

    #[test]
    fn part_two_example_4() {
        let case = r##"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"##;

        assert_eq!(part_two(case), 6);
    }

    #[test]
    fn part_two_example_5() {
        let case = r##"#.###
.##.#
##.##
.#.#.
.##.#
"##;

        assert_eq!(part_two(case), 5);
    }

    #[test]
    fn part_two_example_6() {
        let case = r##"#######
#######
#######
#######
#######
#######
#######
"##;

        assert_eq!(part_two(case), 196);
    }
}
