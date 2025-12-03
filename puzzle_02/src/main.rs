use std::fs::File;
use std::io::{BufReader, Read};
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
    let mut buffer = String::new();
    reader.read_to_string(&mut buffer);

    let ranges = buffer.split(',').map(|instruction| {
        instruction.split('-').collect::<Vec<&str>>()
    }).collect::<Vec<_>>();

    let mut sum: u64 = 0;

    ranges.iter().for_each(|range| {
        let range_start = range[0].parse::<u64>().expect("Failed to parse range start");
        let range_end = range[1].parse::<u64>().expect("Failed to parse range end");
        println!("Range: {}-{}", range_start, range_end);
        for num in range_start..=range_end {
            let num_str = num.to_string();
            if find_repeating_pattern(&num_str) {
                println!("  Found repeating pattern: {}", num);
                sum += num as u64;
            }
        }
    });

    println!("Answer: {}", sum);

    Ok(())
}

fn split_by_len(s: &str, len: usize) -> Vec<&str> {
    let (a, b) = s.split_at(len);
    let mut parts = vec![a];
    if b.len() > len {
        let mut more_parts = split_by_len(b, len);
        parts.append(more_parts.as_mut());
    } else {
        parts.push(b);
    }
    parts
}

fn find_repeating_pattern(s: &str) -> bool {
    for pattern_len in 1..=(s.len() / 2) {
        let result = split_by_len(s, pattern_len);
        let Some(pattern) = result.first() else {
            continue;
        };

        if result.iter().find(|x| *x != pattern).is_none() {
            return true;
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_repeating_pattern() {
        assert!(find_repeating_pattern("1212"));
        assert!(!find_repeating_pattern("1234"));
        assert!(find_repeating_pattern("9999"));
        assert!(!find_repeating_pattern("1231234"));
        assert!(find_repeating_pattern("999"));
    }

    #[test]
    fn test_split_by_len() {
        let result = split_by_len("12345678", 2);
        assert_eq!(result, vec!["12", "34", "56", "78"]);

        let result = split_by_len("abcdef", 3);
        assert_eq!(result, vec!["abc", "def"]);
    }
}