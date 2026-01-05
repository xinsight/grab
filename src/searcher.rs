use memmap2::Mmap;
use regex::bytes::Regex;
use std::fs::File;
use std::io;
use std::path::Path;

pub fn find_matches<'a>(data: &'a [u8], pattern: &Regex) -> Vec<&'a [u8]> {
    let has_capture_group = pattern.captures_len() > 1;

    pattern
        .captures_iter(data)
        .filter_map(|caps| {
            if has_capture_group {
                caps.get(1).map(|m| m.as_bytes())
            } else {
                caps.get(0).map(|m| m.as_bytes())
            }
        })
        .collect()
}

pub fn search_file(path: &Path, pattern: &Regex, show_filename: bool) -> io::Result<()> {
    let file = File::open(path)?;
    let mmap = unsafe { Mmap::map(&file)? };

    for matched in find_matches(&mmap, pattern) {
        let text = String::from_utf8_lossy(matched);
        if show_filename {
            println!("{}:{}", path.display(), text);
        } else {
            println!("{}", text);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_pattern_no_capture_group() {
        let pattern = Regex::new(r"\d+").unwrap();
        let data = b"This is 1, 12, 123.";
        let matches = find_matches(data, &pattern);

        assert_eq!(matches.len(), 3);
        assert_eq!(matches[0], b"1");
        assert_eq!(matches[1], b"12");
        assert_eq!(matches[2], b"123");
    }

    #[test]
    fn test_capture_group_extracts_inner() {
        let pattern = Regex::new(r"count: (\d+)").unwrap();
        let data = b"count: 5, count: 42, count: 100";
        let matches = find_matches(data, &pattern);

        assert_eq!(matches.len(), 3);
        assert_eq!(matches[0], b"5");
        assert_eq!(matches[1], b"42");
        assert_eq!(matches[2], b"100");
    }

    #[test]
    fn test_no_matches() {
        let pattern = Regex::new(r"\d+").unwrap();
        let data = b"no numbers here";
        let matches = find_matches(data, &pattern);

        assert!(matches.is_empty());
    }

    #[test]
    fn test_word_pattern() {
        let pattern = Regex::new(r"error: (\w+)").unwrap();
        let data = b"error: NotFound, error: Timeout";
        let matches = find_matches(data, &pattern);

        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0], b"NotFound");
        assert_eq!(matches[1], b"Timeout");
    }

    #[test]
    fn test_multiline_content() {
        let pattern = Regex::new(r"fn (\w+)").unwrap();
        let data = b"fn main() {\n    fn helper() {\n    }\n}";
        let matches = find_matches(data, &pattern);

        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0], b"main");
        assert_eq!(matches[1], b"helper");
    }

    #[test]
    fn test_empty_input() {
        let pattern = Regex::new(r"\d+").unwrap();
        let data = b"";
        let matches = find_matches(data, &pattern);

        assert!(matches.is_empty());
    }

    #[test]
    fn test_overlapping_patterns() {
        let pattern = Regex::new(r"\w+@\w+\.\w+").unwrap();
        let data = b"Contact: foo@bar.com and baz@qux.org";
        let matches = find_matches(data, &pattern);

        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0], b"foo@bar.com");
        assert_eq!(matches[1], b"baz@qux.org");
    }
}
