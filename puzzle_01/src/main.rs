use std::fs::{read_to_string, File};
use std::io::{BufRead, BufReader, Seek};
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

    let mut dial_position = 50;
    let mut zero_count = 0;

    let mut line = String::new();
    while let len = reader.read_line(&mut line)? && len > 0 {;
        let instruction = line.trim_end();
        let (direction, value) = instruction.split_at(1);

        println!("Instruction: turn {:?} for {:?}", direction, value);
        dial_position = change_dial_position(dial_position, direction, value.parse()?);
        println!("Dial position: {:?}", dial_position);

        if dial_position == 0 {
            zero_count += 1;
            println!("Dial hit zero! Total zero hits: {:?}", zero_count);
        }
        line.clear();
    }

    println!("Dial hit zero {:?} times", zero_count);

    Ok(())
}

fn change_dial_position(current: i32, direction: &str, value: i32) -> i32 {
    if direction == "L" {
        let res = (current - value) % 100;
        if res < 0 {
            100 + res
        } else {
            res
        }
    } else {
        (current + value) % 100
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rotate_left() {
        let actual = change_dial_position(50, "L", 10);
        let expected = 40;
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_rotate_right() {
        let actual = change_dial_position(50, "R", 10);
        let expected = 60;
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_rotate_multiple_left() {
        let actual = change_dial_position(50, "L", 210);
        let expected = 40;
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_rotate_multiple_right() {
        let actual = change_dial_position(50, "R", 210);
        let expected = 60;
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_rotate_past_zero_left() {
        let actual = change_dial_position(10, "L", 20);
        let expected = 90;
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_rotate_past_zero_right() {
        let actual = change_dial_position(90, "R", 20);
        let expected = 10;
        assert_eq!(actual, expected);
    }

}
