use std::{
    fs::File,
    io::{BufRead, BufReader, Lines},
    path::PathBuf,
};

pub mod d01;
pub mod d02;
pub mod d03;

fn asset_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(name)
}

pub fn read_file_first_line(file_name: &str) -> String {
    let mut it = FileLineIterator::new(file_name);
    it.next().unwrap()
}

pub struct FileLineIterator(Lines<BufReader<File>>);

impl Iterator for FileLineIterator {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        self.0
            .next()
            .map(|line| line.expect("The line should be read"))
            .filter(|line| !line.is_empty())
    }
}

impl FileLineIterator {
    pub fn new(file_name: &str) -> Self {
        Self(
            BufReader::new(File::open(asset_path(file_name)).expect("Failed at opening file."))
                .lines(),
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::puzzle::FileLineIterator;

    #[test]
    fn test_file_line_iterator() -> Result<(), Box<dyn std::error::Error>> {
        let mut it = FileLineIterator::new("test-lines.txt");

        assert_eq!(1, it.next().unwrap().parse::<usize>()?);
        assert_eq!(2, it.next().unwrap().parse::<usize>()?);
        assert_eq!(3, it.next().unwrap().parse::<usize>()?);
        assert_eq!(4, it.next().unwrap().parse::<usize>()?);
        assert!(it.next().is_none());

        Ok(())
    }
}
