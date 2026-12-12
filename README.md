# rlepack
A small command-line tool that run-length encodes repeated text characters and decodes the result.
## What it does
`encode <file>` reads a local UTF-8 text file and prints each run as its character count followed by the character, while `decode <encoded>` expands that representation back to text. Malformed encoded input prints an error to stderr and exits with code 1; unreadable files also exit with code 1, and missing, extra, or invalid command arguments print usage to stderr and exit with code 2. The program uses local files and standard input arguments only.
## Quick start
```
cargo run --quiet -- encode sample.txt
```
```
3a2b1c
```
The sample contains three `a` characters, two `b` characters, and one `c` character in sequence.
## Tests
```
cargo test -j 1
```
Rust standard library only.
## Roadmap
Further work is tracked in [ROADMAP.md](ROADMAP.md), including a binary-safe mode for arbitrary byte streams.
