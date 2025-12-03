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

    println!("Starting dial position: {:?}\n", dial_position);

    let mut line = String::new();
    while let len = reader.read_line(&mut line)? && len > 0 {;
        let instruction = line.trim_end();
        let (direction, value) = instruction.split_at(1);
        let ticks = value.parse::<i32>()?;

        let next_dial_position = change_dial_position(dial_position, direction, ticks);
        let zero_hits = count_zero_hits(dial_position, next_dial_position, direction, ticks);
        dial_position = next_dial_position;

        print!("Dial is rotated {}{} to position {:?}", direction, ticks, dial_position);
        if zero_hits > 0 {
            println!("; Dial passed zero {:?} times", zero_hits);
            zero_count += zero_hits;
        } else {
            println!()
        }

        if dial_position == 0 {
            zero_count += 1;
            println!("Dial hit zero! Total zero hits: {:?}", zero_count);
        }
        line.clear();
    }

    println!("Dial hit zero {:?} times", zero_count);

    Ok(())
}

fn count_zero_hits(current: i32, next: i32, direction: &str, value: i32) -> i32 {
    let mut hit_count = value / 100;

    if current == 0 || next == 0 {
        return  hit_count;
    }

    if direction == "L" && current < next {
            hit_count += 1;
    };

    if direction == "R" && current > next {
        hit_count += 1;
    }

    hit_count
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

    #[test]
    fn test_count_zero_hits_right() {
        let next = change_dial_position(52, "R", 48);
        let actual = count_zero_hits(52, next, "R", 48);
        let expected = 0;
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_count_zero_hits_left() {
        let next = change_dial_position(90, "L", 10);
        let actual = count_zero_hits(90, next,"L", 10);
        let expected = 0;
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_count_zero_hits_from_zero_right() {
        let next = change_dial_position(0, "R", 48);
        let actual = count_zero_hits(0, next, "R", 48);
        let expected = 0;
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_count_zero_hits_from_zero_left() {
        let next = change_dial_position(0, "L", 10);
        let actual = count_zero_hits(0, next, "L", 10);
        let expected = 0;
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_count_zero_hits_once_right() {
        let next = change_dial_position(95, "R", 10);
        let actual = count_zero_hits(95, next, "R", 10);
        let expected = 1;
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_count_zero_hits_once_left() {
        let next = change_dial_position(50, "L", 68);
        let actual = count_zero_hits(50, next,"L", 68);
        let expected = 1;
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_count_zero_hits_multiple_right() {
        let next = change_dial_position(95, "R", 210);
        let actual = count_zero_hits(95, next, "R", 210);
        let expected = 3;
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_count_zero_hits_multiple_left() {
        let next = change_dial_position(5, "L", 210);
        let actual = count_zero_hits(5, next, "L", 210);
        let expected = 3;
        assert_eq!(actual, expected);
    }

}
