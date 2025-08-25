# 📂 Sarvil CLI

A simple and elegant **Rust CLI tool** to list files and directories in a given path with:

- ✅ Pretty **tables** using [tabled](https://crates.io/crates/tabled)  
- 🎨 Colored output with [owo-colors](https://crates.io/crates/owo-colors)  
- 📅 Human-readable **last modified date** with [chrono](https://crates.io/crates/chrono)  
- ⚡ Built with [clap](https://crates.io/crates/clap) for argument parsing  

---

## 🚀 Features
- Show file name, type, size, and modified date
- Colorful & styled table output
- Pass a directory path as an argument (defaults to `.` if not given)
- Works on Linux, macOS, and Windows

---

## 📦 Installation

Clone the repository and build:

```bash
git clone https://github.com/ken-kaneki-9/sarvil-cli.git
cd sarvil-cli
cargo build --release

## Run With
cargo run -- <path>
Example--cargo run -- target


## 📸 Screenshot

![Sarvil CLI Screenshot](assets/CLI.png)


