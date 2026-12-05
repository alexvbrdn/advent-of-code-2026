use crate::puzzle::read_file_first_line;

pub fn run_01() {
    let program = read_file_first_line("d02.txt");
    println!("{}", run_01_with_program(&program));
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

fn run_01_with_program(program: &str) -> usize {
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

fn run_02_with_program(program: &str) -> usize {
    let mut instructions = vec![0; 6];

    let mut chars = program.chars();
    let first = color_to_indice(chars.next().unwrap());

    for char in chars {
        instructions[color_to_indice(char)] += 1;
    }

    let mut distance = if first == 0 { 6 } else { first };

    distance
}

#[cfg(test)]
mod tests {
    use crate::puzzle::d02::run_01_with_program;

    #[test]
    fn test_01_example() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(11, run_01_with_program("roygbv"));

        assert_eq!(30, run_01_with_program("vbgyor"));

        assert_eq!(35, run_01_with_program("vvvvvv"));

        Ok(())
    }
}
