pub fn puzzle1(input: &str) -> i64 {
    let mut num_squares = 0;

    let char_vec: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    for square_size in 2..char_vec.len() + 1 {
        for i in 0..char_vec.len() {
            for j in 0..char_vec[i].len() {
                let mut is_square = true;
                let corners = [
                    (i, j),
                    (i, j + square_size - 1),
                    (i + square_size - 1, j),
                    (i + square_size - 1, j + square_size - 1),
                ];
                for corner in corners {
                    if !char_vec
                        .get(corner.0)
                        .and_then(|row| row.get(corner.1))
                        .is_some_and(|value| *value == '#')
                    {
                        is_square = false;
                        break;
                    }
                }
                if is_square {
                    num_squares += 1;
                }
            }
        }
    }

    num_squares
}

fn generate_corners(cell: (usize, usize), square_size: usize) -> Vec<Vec<(usize, usize)>> {
    let mut corner_vec: Vec<Vec<(usize, usize)>> = Vec::new();
    for i in 0..square_size - 1 {
        if cell.1.checked_sub(i).is_none() {
            continue;
        }
        corner_vec.push(vec![
            (cell.0, cell.1),
            (cell.0 + i, cell.1 + square_size - 1 - i),
            (cell.0 + square_size - 1 - i, cell.1 - i),
            (cell.0 + square_size - 1, cell.1 + square_size - 1 - i),
        ])
    }

    corner_vec
}

pub fn puzzle2(input: &str) -> i64 {
    let mut num_squares = 0;

    let char_vec: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    for square_size in 2..char_vec.len() + 1 {
        for i in 0..char_vec.len() {
            for j in 0..char_vec[i].len() {
                let corners_vec = generate_corners((i, j), square_size);
                for corners in corners_vec {
                    let mut is_square = true;
                    for corner in corners {
                        if !char_vec
                            .get(corner.0)
                            .and_then(|row| row.get(corner.1))
                            .is_some_and(|value| *value == '#')
                        {
                            is_square = false;
                            break;
                        }
                    }
                    if is_square {
                        num_squares += 1;
                    }
                }
            }
        }
    }

    num_squares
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
        assert_eq!(puzzle1(INPUT), 405);
    }

    #[test]
    fn test_day_03_puzzle2_example() {
        assert_eq!(puzzle2(EXAMPLE2), 5);
    }

    #[test]
    fn test_day_03_puzzle2_input() {
        assert_eq!(puzzle2(INPUT), 5713);
    }
}
