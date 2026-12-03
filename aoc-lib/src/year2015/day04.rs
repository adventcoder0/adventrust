// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use crate::utils;
use anyhow::Result;
use md5;

// Example template.

pub fn solve() -> Result<()> {
    // Load your input file.
    let input = utils::load_input(2015, 4)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 4 / Year 2015");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    let mut num: u128 = 0;
    let value = String::from(_input.trim());
    while num < u128::MAX {
        let combined = value.clone() + &num.to_string();
        let digest = md5::compute(combined.as_bytes());
        let digest_string = format!("{:x}", digest);
        if digest_string.starts_with("00000") {
            return Ok(num);
        } else {
            num += 1;
        }
    }
    Err(anyhow::anyhow!("no matching number found"))
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    let mut num: u128 = 0;
    let value = String::from(_input.trim());
    while num < u128::MAX {
        let combined = value.clone() + &num.to_string();
        let digest = md5::compute(combined.as_bytes());
        let digest_string = format!("{:x}", digest);
        if digest_string.starts_with("000000") {
            return Ok(num);
        } else {
            num += 1;
        }
    }
    Err(anyhow::anyhow!("no matching number found"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_DATA_1: &str = "abcdef";
    const TEST_DATA_2: &str = "pqrstuv";

    #[test]
    fn part1_test1() {
        let input = TEST_DATA_1;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "609043");
    }

    #[test]
    fn part1_test2() {
        let input = TEST_DATA_2;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "1048970");
    }

}
