use std::collections::{BTreeSet, HashMap};

use super::*;

pub fn run() {
    let mut it = FileLineIterator::new("d01_01.txt");
    println!("{}", run_with_lines(&mut it));
}

pub fn run_with_lines(lines: &mut FileLineIterator) -> u32 {
    let mut counts: HashMap<u32, usize> = HashMap::new();
    let mut by_count: BTreeSet<(usize, u32)> = BTreeSet::new();

    for line in lines {
        let ref_nb = line.parse::<u32>().unwrap();

        let c = counts.entry(ref_nb).or_insert(0);
        by_count.remove(&(*c, ref_nb)); // drop the old position
        *c += 1;
        by_count.insert((*c, ref_nb));
    }

    by_count.iter().take(3).fold(1, |acc, v| acc * v.1)
}

#[cfg(test)]
mod tests {
    use crate::puzzle::{FileLineIterator, d01::run_with_lines};

    #[test]
    fn test_example() -> Result<(), Box<dyn std::error::Error>> {
        let mut it = FileLineIterator::new("d01_01-example.txt");

        assert_eq!(186276, run_with_lines(&mut it));

        Ok(())
    }
}
