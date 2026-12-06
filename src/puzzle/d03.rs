use std::cmp::max;

use crate::puzzle::FileLineIterator;

pub fn run_01() {
    println!("{}", count_squares("d03/d03.txt"));
}

pub fn run_02() {
    println!("{}", count_rotated_squares("d03/d03.txt"));
}

fn get_forest(lines: &mut FileLineIterator) -> Vec<Vec<bool>> {
    let first_line = lines.next().unwrap();

    let size = first_line.len();
    let mut forest = vec![vec![false; size]; size];

    fn populate_row(row: &mut Vec<bool>, line: &str) {
        for (i, char) in line.chars().enumerate() {
            if char == '#' {
                row[i] = true;
            }
        }
    }

    populate_row(&mut forest[0], &first_line);

    for (i, line) in lines.enumerate() {
        populate_row(&mut forest[i + 1], &line);
    }

    forest
}

fn count_squares(file: &str) -> usize {
    let mut it = FileLineIterator::new(file);
    let forest = get_forest(&mut it);
    count_squares_in_forest(forest)
}

fn count_squares_in_forest(forest: Vec<Vec<bool>>) -> usize {
    let size = forest.len();

    let mut count = 0;
    for i in 0..size - 1 {
        for j in 0..size - 1 {
            if !forest[i][j] {
                continue;
            }

            for k in 1..size - max(i, j) {
                if forest[i + k][j] && forest[i][j + k] && forest[i + k][j + k] {
                    count += 1;
                }
            }
        }
    }

    count
}

fn count_rotated_squares(file: &str) -> usize {
    let mut it = FileLineIterator::new(file);
    let forest = get_forest(&mut it);
    count_rotated_squares_in_forest(forest)
}

fn count_rotated_squares_in_forest(forest: Vec<Vec<bool>>) -> usize {
    let size = forest.len();

    let mut count = 0;
    for i in 0..size - 1 {
        for j in 0..size - 1 {
            if !forest[i][j] {
                continue;
            }

            for l in i..size {
                for d in j + 1..size {
                    let l_k = l - i;
                    let d_k = d - j;

                    if !forest[l][d] || i + d_k >= size || j < l_k || l + d_k >= size || d < l_k {
                        continue;
                    }

                    if forest[i + d_k][j - l_k] && forest[l + d_k][d - l_k] {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use crate::puzzle::d03::{count_rotated_squares, count_squares};

    #[test]
    fn test_01_example() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(1, count_squares("d03/d03-1-example-1.txt"));
        assert_eq!(1, count_squares("d03/d03-1-example-2.txt"));
        assert_eq!(1, count_squares("d03/d03-1-example-3.txt"));
        assert_eq!(1, count_squares("d03/d03-1-example-4.txt"));

        assert_eq!(2, count_squares("d03/d03-1-example-5.txt"));
        assert_eq!(2, count_squares("d03/d03-1-example-6.txt"));
        assert_eq!(2, count_squares("d03/d03-1-example-7.txt"));
        assert_eq!(2, count_squares("d03/d03-1-example-8.txt"));

        assert_eq!(5, count_squares("d03/d03-1-example-9.txt"));

        assert_eq!(30, count_squares("d03/d03-1-example-10.txt"));

        Ok(())
    }

    #[test]
    fn test_02_example() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(1, count_rotated_squares("d03/d03-2-example-1.txt"));
        assert_eq!(1, count_rotated_squares("d03/d03-2-example-2.txt"));
        assert_eq!(1, count_rotated_squares("d03/d03-2-example-3.txt"));
        assert_eq!(1, count_rotated_squares("d03/d03-2-example-4.txt"));

        assert_eq!(6, count_rotated_squares("d03/d03-2-example-5.txt"));
        assert_eq!(6, count_rotated_squares("d03/d03-2-example-6.txt"));

        assert_eq!(5, count_rotated_squares("d03/d03-2-example-7.txt"));

        assert_eq!(196, count_rotated_squares("d03/d03-2-example-8.txt"));

        Ok(())
    }
}
