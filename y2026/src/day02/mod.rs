use std::collections::HashMap;

fn find_distance(current_waypoint: char, next_waypoint: char) -> i64 {
    let mut distance: i64 = 0;
    let char_order = ['r', 'o', 'y', 'g', 'b', 'v'];
    let current_waypoint_index = char_order
        .iter()
        .position(|e| *e == current_waypoint)
        .unwrap() as i64;
    let next_waypoint_index = char_order.iter().position(|e| *e == next_waypoint).unwrap() as i64;

    let difference = next_waypoint_index - current_waypoint_index;

    if difference > 0 {
        distance += difference
    } else {
        distance += char_order.len() as i64 + difference;
    }

    return distance;
}

pub fn puzzle1(input: &str) -> i64 {
    let mut distance: i64 = 0;
    let char_vec: Vec<char> = input.trim().chars().collect();

    let mut current_waypoint = 'r';

    for next_waypoint in char_vec {
        distance += find_distance(current_waypoint, next_waypoint);

        current_waypoint = next_waypoint;
    }

    distance
}

pub fn puzzle2(input: &str) -> i64 {
    let mut distance: i64 = 0;
    let char_vec: Vec<char> = input.trim().chars().collect();

    let waypoint_order = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut waypoint_map: HashMap<char, i64> = HashMap::new();

    for waypoint in &char_vec {
        *waypoint_map.entry(*waypoint).or_insert(0) += 1;
    }

    let mut current_waypoint = 'r';

    for _ in char_vec {
        let mut test_waypoint = current_waypoint;
        loop {
            let remaining_furthest_waypoint = waypoint_map.get(&test_waypoint);
            if remaining_furthest_waypoint.is_some_and(|value| *value > 0) {
                waypoint_map.insert(test_waypoint, remaining_furthest_waypoint.unwrap() - 1);

                distance += find_distance(current_waypoint, test_waypoint);
                current_waypoint = test_waypoint;
                break;
            }

            let mut test_waypoint_index = waypoint_order
                .iter()
                .position(|e| *e == test_waypoint)
                .unwrap();

            if test_waypoint_index == 0 {
                test_waypoint_index = waypoint_order.len() - 1;
            } else {
                test_waypoint_index -= 1;
            }

            test_waypoint = waypoint_order[test_waypoint_index];
        }
    }

    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");
    const EXAMPLE2: &str = include_str!("example2.txt");
    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_day_02_puzzle1_example() {
        assert_eq!(puzzle1(EXAMPLE), 16);
    }

    #[test]
    fn test_day_02_puzzle1_input() {
        assert_eq!(puzzle1(INPUT), 3564);
    }

    #[test]
    fn test_day_02_puzzle2_example() {
        assert_eq!(puzzle2(EXAMPLE2), 32);
    }

    #[test]
    fn test_day_02_puzzle2_input() {
        assert_eq!(puzzle2(INPUT), 5713);
    }
}
