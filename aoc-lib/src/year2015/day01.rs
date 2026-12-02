// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use anyhow::Result;
use crate::utils;


// Example template.

pub fn solve() -> Result<()> {
// Load your input file.
	let input = utils::load_input(2015, 1)?;

	let part1 = solve_part1(&input)?;
	let part2 = solve_part2(&input)?;

	println!("Day 1 / Year 2015");
	println!("Part 1: {}", part1);
	println!("Part 2: {}", part2);

	Ok(())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    let chars: Vec<char> = _input.trim().chars().collect();
    let mut level = 0;
    for dir in chars {
        match dir {
            '(' => level += 1,
            ')' => level -= 1,
            _ => println!("Unknown character")
        }
    }
	Ok(level)
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    let chars: Vec<char> = _input.trim().chars().collect();
    let mut level = 0;
    let mut index = 0;
    for dir in chars {
        index += 1;
        match dir {
            '(' => level += 1,
            ')' => level -= 1,
            _ => println!("Unknown character")
        }
        if level == -1 {
            break
        }
    }
	Ok(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_TEST_INPUT_1: &str = "(())";
    const PART1_TEST_INPUT_2: &str = "()()";
    const PART1_TEST_INPUT_3: &str = "(((";
    const PART1_TEST_INPUT_4: &str = "(()(()(";
    const PART1_TEST_INPUT_5: &str = "))(((((";
    const PART1_TEST_INPUT_6: &str = "())";
    const PART1_TEST_INPUT_7: &str = "))(";
    const PART1_TEST_INPUT_8: &str = ")))";
    const PART1_TEST_INPUT_9: &str = ")())())";

    #[test]
    fn part1_test1() {
        let input = PART1_TEST_INPUT_1;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "0");
    }

    #[test]
    fn part1_test2() {
        let input = PART1_TEST_INPUT_2;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "0");
    }

    #[test]
    fn part1_test3() {
        let input = PART1_TEST_INPUT_3;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "3");
    }

    #[test]
    fn part1_test4() {
        let input = PART1_TEST_INPUT_4;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "3");
    }

    #[test]
    fn part1_test5() {
        let input = PART1_TEST_INPUT_5;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "3");
    }

    #[test]
    fn part1_test6() {
        let input = PART1_TEST_INPUT_6;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "-1");
    }

    #[test]
    fn part1_test7() {
        let input = PART1_TEST_INPUT_7;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "-1");
    }
    
    #[test]
    fn part1_test8() {
        let input = PART1_TEST_INPUT_8;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "-3");
    }

    #[test]
    fn part1_test9() {
        let input = PART1_TEST_INPUT_9;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "-3");
    }

    const PART2_TEST_INPUT_1: &str = ")";
    const PART2_TEST_INPUT_2: &str = "()())";

    #[test]
    fn part2_test1() {
        let input = PART2_TEST_INPUT_1;
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "1");
    }
    #[test]
    fn part2_test2() {
        let input = PART2_TEST_INPUT_2;
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "5");
    }
}
