pub fn puzzle1(input: &str) -> i64 {
    let mut distance: i64 = 0;

    distance
}

pub fn puzzle2(input: &str) -> i64 {
    let mut distance: i64 = 0;

    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");
    const EXAMPLE2: &str = include_str!("example2.txt");
    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_day_03_puzzle1_example() {
        assert_eq!(puzzle1(EXAMPLE), 5);
    }

    #[test]
    fn test_day_03_puzzle1_input() {
        assert_eq!(puzzle1(INPUT), 3564);
    }

    #[test]
    fn test_day_03_puzzle2_example() {
        assert_eq!(puzzle2(EXAMPLE2), 32);
    }

    #[test]
    fn test_day_03_puzzle2_input() {
        assert_eq!(puzzle2(INPUT), 5713);
    }
}
