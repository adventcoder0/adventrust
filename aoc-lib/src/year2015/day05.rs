// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use crate::utils;
use anyhow::Result;

// Example template.

pub fn solve() -> Result<()> {
    // Load your input file.
    let input = utils::load_input(2015, 5)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 5 / Year 2015");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(input: &str) -> Result<impl std::fmt::Display> {
    let mut good_words = 0;
    for line in input.lines() {
        let mut vowels: usize = 0;
        let mut double = false;
        let mut badpair = false;
        let chars: Vec<char> = line.trim().chars().collect();
        let mut previous: Option<char> = None;
        for letter in chars {
            if letter == 'a'
                || letter == 'e'
                || letter == 'i'
                || letter == 'o'
                || letter == 'u'
            {
                vowels += 1;
            }
            if let Some(prev) = previous {
                if prev == letter {
                    double = true;
                }

                if matches!(
                    (prev, letter),
                    ('a', 'b') | ('c', 'd') | ('p', 'q') | ('x', 'y')
                ) {
                    badpair = true;
                }
            }
            previous = Some(letter);
        }
        if is_nice_string(vowels, double, badpair) {
            good_words += 1
        }
    }

    Ok(good_words)
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(input: &str) -> Result<impl std::fmt::Display> {
    let mut good_words = 0;
    for line in input.lines() {
        let chars: Vec<char> = line.trim().chars().collect();
        if has_repeating_pair(&chars) && has_sandwich(&chars) {
            good_words += 1;
        }
    }
    Ok(good_words)
}

fn has_repeating_pair(letters: &Vec<char>) -> bool {
    if letters.len() < 4 {
        return false
    }
    let mut index: usize = 0;
    while index < letters.len() - 3 {
        let compare_pair = (letters[index], letters[index + 1]);
        let mut next_index = index + 2;
        while next_index < letters.len() - 1 {
            let next_pair = (letters[next_index], letters[next_index + 1]);
            if compare_pair.0 == next_pair.0 && compare_pair.1 == next_pair.1 {
                return true
            }
            next_index += 1;
        }
        index += 1;
    }
    return false
}

fn has_sandwich(letters: &Vec<char>) -> bool {
    if letters.len() < 3 {
        return false
    }
    let mut index: usize = 0;
    while index < letters.len() - 2 {
        if letters[index] == letters[index + 2] {
            return true
        }
        index += 1;
    }
    return false
}

fn is_nice_string(vowels: usize, double: bool, badpair: bool) -> bool {
    if vowels < 3 {
        return false;
    }
    if !double {
    }
    if badpair {
    }
    return double && !badpair;
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_DATA_1: &str = "ugknbfddgicrmopn";
    const TEST_DATA_2: &str = "aaa";
    const TEST_DATA_3: &str = "jchzalrnumimnmhp";
    const TEST_DATA_4: &str = "haegwjzuvuyypxyu";
    const TEST_DATA_5: &str = "dvszwmarrgswjxmb";
    #[test]
    fn part1_test1() {
        let input = TEST_DATA_1;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "1");
    }
    #[test]
    fn part1_test2() {
        let input = TEST_DATA_2;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "1");
    }
    #[test]
    fn part1_test3() {
        let input = TEST_DATA_3;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "0");
    }
    #[test]
    fn part1_test4() {
        let input = TEST_DATA_4;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "0");
    }
    #[test]
    fn part1_test5() {
        let input = TEST_DATA_5;
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "0");
    }

    const PART2_DATA1: &str = "aaa";
    const PART2_DATA2: &str = "qjhvhtzxzqqjkmpb";
    const PART2_DATA3: &str = "xxyxx";
    const PART2_DATA4: &str = "uurcxstgmygtbstg";
    const PART2_DATA5: &str = "ieodomkazucvgmuy";
    #[test]
    fn part2_test1() {
        let input = PART2_DATA1;
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "0");
    }
    #[test]
    fn part2_test2() {
        let input = PART2_DATA2;
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "1");
    }
    #[test]
    fn part2_test3() {
        let input = PART2_DATA3;
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "1");
    }
    #[test]
    fn part2_test4() {
        let input = PART2_DATA4;
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "0");
    }
    #[test]
    fn part2_test5() {
        let input = PART2_DATA5;
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "0");
    }
}
