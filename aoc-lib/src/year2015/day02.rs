// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use crate::utils;
use anyhow::Result;

// Example template.

pub fn solve() -> Result<()> {
    // Load your input file.
    let input = utils::load_input(2015, 2)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 2 / Year 2015");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    let mut total = 0;
    for line in _input.lines() {
        let sides: Vec<&str> = line.trim().split('x').collect();
        let length: i32 = sides[0].parse().expect("not a valid integer");
        let width: i32 = sides[1].parse().expect("not a valid integer");
        let height: i32 = sides[2].parse().expect("not a valid integer");
        let area1 = length * width;
        let mut min = area1;
        let area2 = width * height;
        if area2 < area1 {
            min = area2;
        }
        let area3 = height * length;
        if area3 < area2 && area3 < area1 {
            min = area3;
        }
        total += min + (2 * area1) + (2 * area2) + (2 * area3)
    }
    Ok(total)
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    let mut total = 0;
    for line in _input.lines() {
        let mut sides: Vec<i32> = line
            .trim()
            .split('x')
            .map(|s| s.parse::<i32>().expect("invalid side"))
            .collect();
        let length: i32 = sides[0];
        let width: i32 = sides[1];
        let height: i32 = sides[2];
        let volume = length * width * height;
        sides.sort();
        total += volume + (2 * sides[0]) + (2 * sides[1]);
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_DATA_1: &str = "2x3x4";
    const TEST_DATA_2: &str = "1x1x10";

    #[test]
    fn part1_test1() {
        let input = TEST_DATA_1;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "58");
    }

    #[test]
    fn part1_test2() {
        let input = TEST_DATA_2;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "43");
    }

    #[test]
    fn part2_test1() {
        let input = TEST_DATA_1;
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "34");
    }

    #[test]
    fn part2_test2() {
        let input = TEST_DATA_2;
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "14");
    }
}
