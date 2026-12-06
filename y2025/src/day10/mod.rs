use std::thread::current;

use itertools::Itertools;

#[derive(Clone, Debug)]
struct Machine {
    indicators: u16,
    buttons: (Vec<u16>, Vec<Vec<usize>>),
    joltages: Vec<i64>,
}

fn parse_input(input: &str) -> Vec<Machine> {
    let machine_vec: Vec<Machine> = input
        .lines()
        .map(|line| {
            let split: Vec<&str> = line.split(" ").collect();

            let mut indicators: u16 = 0b0000_0000_0000_0000;

            for (i, character) in split
                .first()
                .unwrap()
                .trim_matches(|c| c == '[' || c == ']')
                .chars()
                .enumerate()
            {
                match character {
                    '#' => indicators = indicators | 1 << i,
                    _ => {}
                }
            }

            let mut buttons: Vec<u16> = vec![];

            let toggles_indexes: Vec<Vec<usize>> = split[1..split.len() - 1]
                .iter()
                .map(|button: &&str| {
                    button
                        .trim_matches(|c| c == '(' || c == ')')
                        .split(",")
                        .map(|item| item.parse::<usize>().unwrap())
                        .collect()
                })
                .collect();

            for toggle_vec in &toggles_indexes {
                let mut current_toggles: u16 = 0b0000_0000_0000_0000;

                for ele in toggle_vec {
                    current_toggles = current_toggles | 1 << ele;
                }

                buttons.push(current_toggles);
            }

            let joltages = split
                .last()
                .unwrap()
                .trim_matches(|c| c == '{' || c == '}')
                .split(",")
                .map(|ele| ele.parse::<i64>().unwrap())
                .collect();

            return Machine {
                indicators,
                buttons: (buttons, toggles_indexes),
                joltages,
            };
        })
        .collect();

    return machine_vec;
}

fn exceeds(state1: Vec<i64>, state2: Vec<i64>) -> bool {
    for i in 0..state1.len() {
        if (state1[i] > state2[i]) {
            return true;
        }
    }

    return false;
}

pub fn puzzle1(input: &str) -> i64 {
    let mut sum_presses: i64 = 0;

    let machine_vec = parse_input(input);

    for machine in machine_vec {
        let mut min_presses: i64 = 1000000000;

        for set in machine.buttons.0.iter().powerset() {
            let len = set.len() as i64;
            let mut mask: u16 = 0;
            for ele in set {
                mask = mask ^ ele;
            }

            if machine.indicators ^ mask == 0 && len < min_presses {
                min_presses = len;
            }
        }

        sum_presses += min_presses;
    }

    sum_presses
}

fn knapsack(capacity: i64, values: Vec<i64>, weights: Vec<i64>) -> i64 {
    let mut tabulation: Vec<Vec<i64>> = vec![vec![0; (capacity + 1) as usize]; values.len() + 1];

    dbg!(&tabulation);

    for i in (0..values.len()).rev() {
        for j in 1..capacity + 1 {
            let mut take = 0;
            if j - weights[i] >= 0 {
                take = values[i] + tabulation[i][(j - weights[i]) as usize];
            }
            let no_take = tabulation[i + 1][j as usize];

            tabulation[i][j as usize] = take.max(no_take)
        }
    }

    dbg!(&tabulation);

    return tabulation[0][capacity as usize];
}

pub fn puzzle2(input: &str) -> i64 {
    let mut sum_presses: i64 = 0;

    let values = vec![1, 1];
    let weights = vec![2, 1];
    let capacity = 3;

    sum_presses = knapsack(capacity, values, weights) as i64;

    // let machine_vec = parse_input(input);

    // for machine in machine_vec {
    //     let buttons = machine.buttons.1;
    // }

    sum_presses
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");
    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_day_10_puzzle1_example() {
        assert_eq!(puzzle1(EXAMPLE), 7);
    }

    #[test]
    fn test_day_10_puzzle1_input() {
        assert_eq!(puzzle1(INPUT), 532);
    }

    #[test]
    fn test_day_10_puzzle2_example() {
        assert_eq!(puzzle2(EXAMPLE), 0);
    }

    #[test]
    fn test_day_10_puzzle2_input() {
        assert_eq!(puzzle2(INPUT), 0);
    }
}
