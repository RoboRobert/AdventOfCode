pub fn puzzle1(input: &str) -> i64 {
    let mut distance: i64 = 0;
    let char_vec: Vec<char> = input.chars().collect();

    let mut current_char = 'r';

    for char in char_vec {
        
    }

    0
}

pub fn puzzle2(input: &str) -> i64 {
    0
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
