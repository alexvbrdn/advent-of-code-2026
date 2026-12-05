use crate::puzzle::read_file_first_line;

pub fn run_01() {
    let program = read_file_first_line("d02.txt");
    println!("{}", run_with_program(&program));
}

pub fn run_02() {
    let program = read_file_first_line("d02.txt");
    println!("{}", run_with_rearranged_program(&program));
}

fn color_to_indice(color: char) -> usize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        c => panic!("Unknown color {}", c),
    }
}

fn run_with_program(program: &str) -> usize {
    let mut distance = 0;
    let mut pos = 0;

    fn update_distance_and_pos(idx: usize, distance: &mut usize, pos: &mut usize) {
        if idx > *pos {
            *distance += idx - *pos;
        } else {
            *distance += idx + 6 - *pos;
        }

        *pos = idx;
    }

    for char in program.chars() {
        update_distance_and_pos(color_to_indice(char), &mut distance, &mut pos);
    }

    distance
}

fn run_with_rearranged_program(program: &str) -> usize {
    let mut instructions = vec![0; 6];

    for char in program.chars() {
        instructions[color_to_indice(char)] += 1;
    }

    let mut distance = instructions[0] * 6;

    let mut last_pos = 6;
    for i in (1..=5).rev() {
        if instructions[i] == 0 {
            continue;
        }
        distance += (instructions[i] - 1) * 6 + 6 - (last_pos - i);
        last_pos = i;
    }

    distance
}

#[cfg(test)]
mod tests {
    use crate::puzzle::d02::{run_with_program, run_with_rearranged_program};

    #[test]
    fn test_01_example() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(11, run_with_program("roygbv"));

        assert_eq!(30, run_with_program("vbgyor"));

        assert_eq!(35, run_with_program("vvvvvv"));

        Ok(())
    }

    #[test]
    fn test_02_example() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(33, run_with_rearranged_program("vrvbvg"));

        assert_eq!(55, run_with_rearranged_program("groovyyoyo"));

        assert_eq!(103, run_with_rearranged_program("roygbvroygbvroygbv"));

        Ok(())
    }
}
