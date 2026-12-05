use std::collections::HashMap;

enum SortDir {
    Ascending,
    Descending  
}

fn do_puzzle(input: &str, sort_dir: SortDir) -> i64 {
    let mut common_map: HashMap<i64, i64> = HashMap::new();

    input.lines().for_each(|line| {
        let current_num: i64 = line.parse::<i64>().unwrap();

        *common_map.entry(current_num).or_insert(0) += 1;
    });
    let mut common_vec: Vec<(i64, i64)> = common_map.into_iter().collect();

    match sort_dir {
        SortDir::Ascending => common_vec.sort_by(|a, b| a.1.cmp(&b.1)),
        SortDir::Descending => common_vec.sort_by(|a, b| b.1.cmp(&a.1))
    }
    

    common_vec[0].0 * common_vec[1].0 * common_vec[2].0
}

pub fn puzzle1(input: &str) -> i64 {
    do_puzzle(input, SortDir::Descending)
}

pub fn puzzle2(input: &str) -> i64 {
    do_puzzle(input, SortDir::Ascending)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");
    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_day_01_puzzle1_example() {
        assert_eq!(puzzle1(EXAMPLE), 186276);
    }

    #[test]
    fn test_day_01_puzzle1_input() {
        assert_eq!(puzzle1(INPUT), 369234600);
    }

    #[test]
    fn test_day_01_puzzle2_example() {
        assert_eq!(puzzle2(EXAMPLE), 193050);
    }

    #[test]
    fn test_day_01_puzzle2_input() {
        assert_eq!(puzzle2(INPUT), 449414595);
    }
}
