mod searcher;

use clap::Parser;
use regex::bytes::Regex;
use std::path::PathBuf;
use std::process;

#[derive(Parser)]
#[command(name = "grab")]
#[command(version, about = "A fast grep-like tool using memory-mapped I/O", disable_version_flag = true)]
struct Cli {
    /// Print version
    #[arg(short = 'v', long = "version", action = clap::ArgAction::Version)]
    version: (),

    /// The regex pattern to search for
    pattern: String,

    /// Files to search
    #[arg(required = true)]
    files: Vec<PathBuf>,
}

fn main() {
    let cli = Cli::parse();

    let regex = match Regex::new(&cli.pattern) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Invalid regex pattern: {}", e);
            process::exit(1);
        }
    };

    let show_filename = cli.files.len() > 1;

    for path in &cli.files {
        if let Err(e) = searcher::search_file(path, &regex, show_filename) {
            eprintln!("Error searching {}: {}", path.display(), e);
        }
    }
}
