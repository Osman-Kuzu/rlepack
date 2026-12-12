use std::env;
use std::fs;
use std::process;

pub fn encode(input: &str) -> String {
    let mut encoded = String::new();
    let mut chars = input.chars();

    let Some(mut current) = chars.next() else {
        return encoded;
    };

    let mut count = 1usize;
    for next in chars {
        if next == current {
            count += 1;
        } else {
            encoded.push_str(&count.to_string());
            encoded.push(current);
            current = next;
            count = 1;
        }
    }

    encoded.push_str(&count.to_string());
    encoded.push(current);
    encoded
}

pub fn decode(input: &str) -> Result<String, String> {
    let mut chars = input.chars().peekable();
    let mut decoded = String::new();

    while chars.peek().is_some() {
        let mut digits = String::new();
        while matches!(chars.peek(), Some(c) if c.is_ascii_digit()) {
            digits.push(chars.next().expect("peeked digit"));
        }

        if digits.is_empty() {
            return Err("malformed input: expected a run length".to_owned());
        }

        let count = digits
            .parse::<usize>()
            .map_err(|_| "malformed input: run length is too large".to_owned())?;
        if count == 0 {
            return Err("malformed input: run length must be positive".to_owned());
        }

        let character = chars
            .next()
            .ok_or_else(|| "malformed input: missing character after run length".to_owned())?;
        decoded.extend(std::iter::repeat_n(character, count));
    }

    Ok(decoded)
}

fn usage(program: &str) -> String {
    format!("usage: {program} encode <file> | decode <encoded>")
}

fn run() -> Result<(), (i32, String)> {
    let mut args = env::args();
    let program = args.next().unwrap_or_else(|| "rlepack".to_owned());
    let command = args.next();
    let value = args.next();

    if command.is_none() || value.is_none() || args.next().is_some() {
        return Err((2, usage(&program)));
    }

    match (command.as_deref(), value.as_deref()) {
        (Some("encode"), Some(path)) => {
            let input = fs::read_to_string(path)
                .map_err(|error| (1, format!("could not read {path}: {error}")))?;
            println!("{}", encode(&input));
            Ok(())
        }
        (Some("decode"), Some(encoded)) => {
            let decoded = decode(encoded).map_err(|error| (1, error))?;
            println!("{decoded}");
            Ok(())
        }
        _ => Err((2, usage(&program))),
    }
}

fn main() {
    if let Err((code, message)) = run() {
        eprintln!("{message}");
        process::exit(code);
    }
}

#[cfg(test)]
mod tests {
    use super::{decode, encode};

    #[test]
    fn encodes_repeated_characters() {
        assert_eq!(encode("aaabbc"), "3a2b1c");
    }

    #[test]
    fn decode_round_trip() {
        let input = "mississippi";
        assert_eq!(decode(&encode(input)).unwrap(), input);
    }

    #[test]
    fn handles_empty_input() {
        assert_eq!(encode(""), "");
        assert_eq!(decode("").unwrap(), "");
    }

    #[test]
    fn rejects_malformed_input() {
        assert!(decode("2").is_err());
        assert!(decode("0a").is_err());
        assert!(decode("xq").is_err());
    }
}
