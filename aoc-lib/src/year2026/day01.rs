// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use crate::utils;
use anyhow::Result;
use std::collections::HashMap;

// Example template.

pub fn solve() -> Result<()> {
    // Load your input file.
    let input = utils::load_input(2026, 1)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 1 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(input: &str) -> Result<impl std::fmt::Display> {
    let (num_map, max_count) = populate_num_map(&input);
    let mut buckets: HashMap<i32, Vec<i32>> = HashMap::new();
    for (num, count) in &num_map {
        buckets.entry(*count).or_default().push(*num);
    }

    let mut total = 1;
    let mut counted = 0;
    let mut top_three: Vec<i32> = Vec::new();
    for count in (0..=max_count).rev() {
        if counted > 2 {
            break;
        }
        match buckets.get(&count) {
            Some(list) => {
                for ele in list {
                    if counted > 2 {
                        break;
                    }
                    total *= ele;
                    counted += 1;
                    top_three.push(*ele);
                }
            }
            None => {
                // println!("continue to the next")
            }
        }
    }
    Ok(total)
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(input: &str) -> Result<impl std::fmt::Display> {
    let (num_map, max_count) = populate_num_map(&input);
    let mut buckets: HashMap<i32, Vec<i32>> = HashMap::new();
    for (num, count) in &num_map {
        buckets.entry(*count).or_default().push(*num);
    }

    let mut total = 1;
    let mut counted = 0;
    let mut bottom_three: Vec<i32> = Vec::new();
    for count in 0..=max_count {
        if counted > 2 {
            break;
        }
        match buckets.get(&count) {
            Some(list) => {
                for ele in list {
                    if counted > 2 {
                        break;
                    }
                    total *= ele;
                    counted += 1;
                    bottom_three.push(*ele);
                }
            }
            None => {
                // println!("continue to the next")
            }
        }
    }
    Ok(total)
}

fn populate_num_map(input: &str) -> (HashMap<i32, i32>,i32) {
    let mut num_map: HashMap<i32, i32> = HashMap::new();
    let mut max_count: i32 = 0;
    for line in input.lines() {
        let num: i32 = line.trim().parse().expect("not a valid integer");
        match num_map.get_mut(&num) {
            Some(count) => {
                *count += 1;
                // Do other work with `value` or `doubled` here
                if *count > max_count {
                    max_count = *count;
                }
            }
            None => {
                // println!("Key not found");
                num_map.insert(num, 1);
                if max_count == 0 {
                    max_count = 1
                }
            }
        }
    }
    return (num_map,max_count);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_returns_expected_answer_for_example() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
        let answer = solve_part1(input).unwrap();

        assert_eq!(answer.to_string(), "186276");
    }

    #[test]
    fn part2_returns_expected_answer_for_example() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
        let answer = solve_part2(input).unwrap();

        assert_eq!(answer.to_string(), "193050");
    }
}
