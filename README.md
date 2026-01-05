# grab

A fast grep-like tool that extracts regex matches from text files using memory-mapped I/O.

Unlike traditional grep which outputs entire matching lines, `grab` outputs only the matched patterns themselves.

## Features

- **Fast**: Uses memory-mapped I/O for efficient file reading
- **Pattern extraction**: Outputs only matched text, not entire lines
- **Capture group support**: When using `()`, outputs only the captured portion
- **Multi-file support**: Search across multiple files with filename prefixes

## Usage

```bash
grab <pattern> <files...>
```

### Examples

```bash
# Extract all numbers from a file
grab '\d+' data.txt
# Output: 1, 42, 100 (one per line)

# Extract values using capture groups
grab 'count: (\d+)' log.txt
# Input:  "count: 5, count: 42"
# Output: 5
#         42

# Search multiple files (outputs filename:match)
grab 'TODO' src/*.rs

# Extract email addresses
grab '\w+@\w+\.\w+' contacts.txt

# Extract function names from Rust code
grab 'fn (\w+)' src/*.rs
```

## Installation

### From source (any platform)

Requires [Rust](https://rustup.rs/) 1.70+:

```bash
git clone <repo-url>
cd grab
cargo build --release
# Binary will be at ./target/release/grab
```

Optionally install to your PATH:

```bash
cargo install --path .
```

### Cross-compilation

#### Linux (x86_64) from macOS

```bash
# Install target
rustup target add x86_64-unknown-linux-gnu

# Install linker (macOS with Homebrew)
brew install filosottile/musl-cross/musl-cross

# Build for Linux (static binary)
rustup target add x86_64-unknown-linux-musl
CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=x86_64-linux-musl-gcc \
  cargo build --release --target x86_64-unknown-linux-musl

# Binary at: target/x86_64-unknown-linux-musl/release/grab
```

#### Linux (ARM64/aarch64)

```bash
rustup target add aarch64-unknown-linux-musl
cargo build --release --target aarch64-unknown-linux-musl
```

#### Windows

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
# Binary at: target/x86_64-pc-windows-gnu/release/grab.exe
```

### Pre-built binaries

Copy the appropriate binary to a Linux server:

```bash
scp target/x86_64-unknown-linux-musl/release/grab user@server:/usr/local/bin/
```

## Building

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Run tests
cargo test
```

## How it works

1. Files are memory-mapped using `mmap` for zero-copy reading
2. The `regex` crate scans the byte buffer directly
3. If capture groups exist, only the first group is extracted
4. Otherwise, the full match is returned

## License

MIT
