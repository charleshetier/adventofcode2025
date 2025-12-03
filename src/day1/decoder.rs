// https://adventofcode.com/2025/day/1
use std::io::BufRead;

pub fn resolve_password<R: BufRead>(reader: R) -> Result<(u32, u32), Box<dyn std::error::Error>> {
    let mut current_position = 50i32;

    let mut count = 0u32;
    let mut zero_clicks = 0u32;

    // Processing instructions
    for line in reader.lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue
        }

        // Parsing current line
        let (direction, value) = line.split_at(1);

        // Applying instruction
        let raw_position = match direction {
            "L" => current_position - value.parse::<i32>()?,
            "R" => current_position + value.parse::<i32>()?,
            _ => return Err("Not a valid direction".into()),
        };

        // Stats + current position update
        zero_clicks += count_hundreds_crossed(current_position, raw_position);
        current_position = raw_position.rem_euclid(100);
        if current_position == 0 { count += 1; }
    }

    Ok((count, zero_clicks))
}

pub fn count_hundreds_crossed(from: i32, to: i32) -> u32 {
    let a = if from.rem_euclid(100) == 0 { from + (to - from).signum() } else { 0 };
    let b = if to.rem_euclid(100) == 0 { to - (to - from).signum() } else { to };

    ((b.div_euclid(100)) - (a.div_euclid(100))).abs() as u32
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_hundreds_crossed() {
        assert_eq!(count_hundreds_crossed(12, 350), 3);
        assert_eq!(count_hundreds_crossed(12, 100), 0);
        assert_eq!(count_hundreds_crossed(12, 101), 1);
        assert_eq!(count_hundreds_crossed(100, 350), 2);
        assert_eq!(count_hundreds_crossed(100, 200), 0);
        assert_eq!(count_hundreds_crossed(200, 100), 0);
        assert_eq!(count_hundreds_crossed(250, 100), 1);
        assert_eq!(count_hundreds_crossed(100, 99), 0);
        assert_eq!(count_hundreds_crossed(100, -50), 1);
        assert_eq!(count_hundreds_crossed(12, -50), 1);
        assert_eq!(count_hundreds_crossed(12, -150), 2);
        assert_eq!(count_hundreds_crossed(12, -200), 2);
        assert_eq!(count_hundreds_crossed(0, -200), 1);
        assert_eq!(count_hundreds_crossed(0, 0), 0);
        assert_eq!(count_hundreds_crossed(100, 100), 0);
        assert_eq!(count_hundreds_crossed(-200, -200), 0);
    }

    #[test]
    fn test_resolve_password() {
        let input = b"L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

        assert_eq!(resolve_password(&input[..]).unwrap(), (3u32, 3u32));
    }
}