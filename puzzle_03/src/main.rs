use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use clap::Parser;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// The input file with rotations
    #[arg(long)]
    input: PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let f = File::open(args.input)?;
    let mut reader = BufReader::new(f);

    let mut total_joltage = 0;

    let mut line = String::new();
    while let len = reader.read_line(&mut line)? && len > 0 {
        let joltage = find_highest_joltage(&line);
        total_joltage += joltage;
        println!("{} : {}", line.trim(), joltage);
        line.clear();
    }

    println!("The total joltage is {}", total_joltage);

    Ok(())
}

fn find_highest_joltage(input: &str) -> u32 {
    // let highest_joltage = 0;

    let mut highest_most_significant = 0;
    let mut highest_least_significant = 0;
    let mut index = 0;
    let mut position = 0;

    let line = input.trim();

    line.chars()
        .for_each(|c| {
            index = index + 1;
            let val = c.to_digit(10).unwrap() as u8;
            if val > highest_most_significant {
                if index != line.len() {
                    highest_most_significant = val;
                    position = index;
                }
            }
        });

    let(_, search) = line.split_at(position);
    search.chars()
        .for_each(|c| {
            let val = c.to_digit(10).unwrap() as u8;
            if val > highest_least_significant {
                highest_least_significant = val;
            }
        });

    highest_most_significant as u32 * 10 + highest_least_significant as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_highest_joltage_01() {
        let test_str = "987654321111111";
        let expected = 98;

        let actual = find_highest_joltage(test_str);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_find_highest_joltage_02() {
        let test_str = "811111111111119";
        let expected = 89;

        let actual = find_highest_joltage(test_str);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_find_highest_joltage_03() {
        let test_str = "234234234234278";
        let expected = 78;

        let actual = find_highest_joltage(test_str);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_find_highest_joltage_04() {
        let test_str = "818181911112111";
        let expected = 92;

        let actual = find_highest_joltage(test_str);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_find_highest_joltage_05() {
        let test_str = "8181816131962111";
        let expected = 69;

        let actual = find_highest_joltage(test_str);
        assert_eq!(actual, expected);
    }

}
