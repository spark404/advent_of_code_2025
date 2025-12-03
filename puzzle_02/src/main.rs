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
    let _ = reader.read_to_string(&mut buffer);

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

fn find_repeating_pattern(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    // Duplicate the string and search for s inside the middle slice.
    // If s is made of a smaller repeating pattern, it will appear in (s + s)[1..(2*s.len()-1)].
    let ss = format!("{}{}", s, s);
    ss.get(1..ss.len().saturating_sub(1))
        .map_or(false, |inner| inner.contains(s))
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
}