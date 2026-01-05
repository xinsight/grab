use memmap2::Mmap;
use regex::bytes::Regex;
use std::fs::File;
use std::io;
use std::path::Path;

pub fn search_file(path: &Path, pattern: &Regex, show_filename: bool) -> io::Result<()> {
    let file = File::open(path)?;
    let mmap = unsafe { Mmap::map(&file)? };

    let has_capture_group = pattern.captures_len() > 1;

    for caps in pattern.captures_iter(&mmap) {
        let matched = if has_capture_group {
            // Use first capture group if present
            caps.get(1).map(|m| m.as_bytes())
        } else {
            // Use full match
            caps.get(0).map(|m| m.as_bytes())
        };

        if let Some(bytes) = matched {
            let text = String::from_utf8_lossy(bytes);
            if show_filename {
                println!("{}:{}", path.display(), text);
            } else {
                println!("{}", text);
            }
        }
    }

    Ok(())
}
