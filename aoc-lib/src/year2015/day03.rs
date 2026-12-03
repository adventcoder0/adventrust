// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use crate::utils;
use anyhow::Result;
use std::collections::HashSet;

// Example template.

pub fn solve() -> Result<()> {
    // Load your input file.
    let input = utils::load_input(2015, 3)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 3 / Year 2015");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    let chars: Vec<char> = _input.trim().chars().collect();
    let mut grid: HashSet<(i32, i32)> = HashSet::new();
    grid.insert((0, 0));
    let mut santa: (i32, i32) = (0, 0);
    let mut houses: usize = 1;
    for dir in chars {
        move_giver(&mut santa, &mut grid, &dir, &mut houses);
    }
    Ok(houses)
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    let chars: Vec<char> = _input.trim().chars().collect();
    let mut grid: HashSet<(i32, i32)> = HashSet::new();
    grid.insert((0, 0));
    let mut santa: (i32, i32) = (0, 0);
    let mut robot: (i32, i32) = (0, 0);
    let mut houses: usize = 1;
    let mut is_santa = true;
    for dir in chars {
        if is_santa{
            move_giver(&mut santa, &mut grid, &dir, &mut houses);
        } else {
            move_giver(&mut robot, &mut grid, &dir, &mut houses);
        }
        is_santa = !is_santa;
    }
    Ok(houses)
}

fn move_giver(
    giver: &mut (i32, i32),
    grid: &mut HashSet<(i32, i32)>,
    dir: &char,
    houses: &mut usize
) {
    match dir {
        '^' => giver.1 += 1,
        '>' => giver.0 += 1,
        '<' => giver.0 -= 1,
        'v' => giver.1 -= 1,
        _ => println!("unknown character"),
    }

    if !grid.contains(giver) {
        *houses += 1;
        grid.insert(*giver);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_DATA_1: &str = ">";
    const TEST_DATA_2: &str = "^>v<";
    const TEST_DATA_3: &str = "^v^v^v^v^v";

    #[test]
    fn part1_test1() {
        let input = TEST_DATA_1;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "2");
    }

    #[test]
    fn part1_test2() {
        let input = TEST_DATA_2;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "4");
    }

    #[test]
    fn part1_test3() {
        let input = TEST_DATA_3;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "2");
    }

    #[test]
    fn part2_test1() {
        let input = "^v";
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "3");
    }

    #[test]
    fn part2_test2() {
        let input = TEST_DATA_2;
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "3");
    }

    #[test]
    fn part2_test3() {
        let input = TEST_DATA_3;
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "11");
    }
}
