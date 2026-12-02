// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use crate::utils;
use anyhow::Result;

// Example template.

pub fn solve() -> Result<()> {
    // Load your input file.
    let input = utils::load_input(2026, 2)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 2 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(input: &str) -> Result<impl std::fmt::Display> {
    let chars: Vec<char> = input.trim().chars().collect();
    let mut current_point: char = 'r';
    let mut total = 0;
    for waypoint in chars {
        match calculate_distance(&mut current_point, &waypoint) {
            Ok(distance) => total += distance,
            Err(error) => eprintln!("Could not calculate distance: {error}"),
        }
    }
    Ok(total)
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    let chars: Vec<char> = _input.chars().collect();
    let mut diff: usize = 6;
    let max_order = ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut total = 0;
    for point in max_order {
        let count = chars.iter().filter(|&&ch| ch == point).count();
        if count == 0 {
            diff -= 1;
            continue;
        }
        total += diff;
        total += (count - 1) * 6;
        diff = 5;
    }
    Ok(total)
}

fn point_index(c: char) -> Option<usize> {
    match c {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}
fn calculate_distance(current: &mut char, next: &char) -> Result<i32, String> {
    let current_index = point_index(*current)
        .ok_or_else(|| format!("invalid point: {current}"))?;
    let next_index =
        point_index(*next).ok_or_else(|| format!("invalid point: {next}"))?;
    let distance = (next_index + 6 - current_index) % 6;
    let distance = if distance == 0 { 6 } else { distance };
    *current = *next;
    Ok(distance as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_TEST_INPUT_1: &str = "obbvb";
    const PART1_TEST_INPUT_2: &str = "roygbv";
    const PART1_TEST_INPUT_3: &str = "vbgyor";
    const PART1_TEST_INPUT_4: &str = "vvvvvv";

    #[test]
    fn part1_test1() {
        let input = PART1_TEST_INPUT_1;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "16");
    }

    #[test]
    fn part1_test2() {
        let input = PART1_TEST_INPUT_2;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "11");
    }

    #[test]
    fn part1_test3() {
        let input = PART1_TEST_INPUT_3;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "30");
    }

    #[test]
    fn part1_test4() {
        let input = PART1_TEST_INPUT_4;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "35");
    }

    const PART2_TEST_INPUT_1: &str = "rybryb";
    const PART2_TEST_INPUT_2: &str = "vrvbvg";
    const PART2_TEST_INPUT_3: &str = "groovyyoyo";
    const PART2_TEST_INPUT_4: &str = "roygbvroygbvroygbv";

    #[test]
    fn part2_test1() {
        let input = PART2_TEST_INPUT_1;
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "32");
    }
    #[test]
    fn part2_test2() {
        let input = PART2_TEST_INPUT_2;
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "33");
    }
    #[test]
    fn part2_test3() {
        let input = PART2_TEST_INPUT_3;
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "55");
    }
    #[test]
    fn part2_test4() {
        let input = PART2_TEST_INPUT_4;
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "103");
    }
}
