# dep_clean

[![Rust](https://github.com/Luminaw/dep_clean/actions/workflows/rust.yml/badge.svg)](https://github.com/Luminaw/dep_clean/actions/workflows/rust.yml)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)

`dep_clean` is a simple, surgical CLI tool written in Rust to help you reclaim disk space by recursively deleting unnecessary dependency folders and files based on glob patterns, while respecting ignore rules and file age.

## Features

- **Glob Pattern Matching**: Delete specific folders like `target/` or `node_modules/` across your entire projects directory.
- **Ignore File Support**: Respects `.depcleanignore` files (similar to `.gitignore`) to prevent accidental deletion of important binaries or configurations.
- **Age-Based Deletion**: Only delete files that haven't been modified for a certain period (e.g., `7d`, `24h`).
- **Configurable**: Define global defaults in a TOML configuration file.
- **Recursive Scan**: Control the depth of the scan to keep it fast and safe.

## Installation

### Binary Releases

You can download pre-built binaries for Windows, macOS, and Linux from the [GitHub Releases](https://github.com/Luminaw/dep_clean/releases) page.

1. Download the executable for your platform.
2. (Optional) Move it to a directory in your `PATH` for easy access.

### From Source

Ensure you have [Rust and Cargo](https://rustup.rs/) installed, then:

```bash
git clone https://github.com/Luminaw/dep_clean.git
cd dep_clean
cargo install --path .
```

## Usage

Run `dep_clean` in any directory to start cleaning based on your configuration.

```bash
dep_clean [OPTIONS]
```

### Options

- `-p, --path <PATH>`: The directory to scan (defaults to the current directory).
- `-c, --config <CONFIG>`: Path to a custom TOML configuration file.
- `-i, --ignore-file <IGNORE_FILE>`: Path to a custom ignore file.
- `-h, --help`: Print help information.
- `-V, --version`: Print version information.

## Configuration

On first run, `dep_clean` creates a default configuration at `~/.config/depclean/depclean.toml` (or `$DEPCLEAN_HOME/.config/depclean/depclean.toml`).

### Example `depclean.toml`

```toml
# Path to global ignore file (supports ~)
ignore_file = "~/.config/depclean/ignore"

# Maximum recursion depth
max_depth = 10

# Minimum age of files to delete (e.g., "7d", "24h", "60m")
# Only deletes files modified longer ago than this duration.
# min_age = "7d"

# List of glob patterns to delete
delete_paths = [
    "**/target/**",
    "node_modules",
    "**/*.tmp"
]
```

### Ignore Rules

`dep_clean` looks for ignore rules in several places:
1.  **Local**: `.depcleanignore` files in any directory being scanned.
2.  **Explicit**: An ignore file passed via the `--ignore-file` flag.
3.  **Global**: The ignore file defined in your `depclean.toml` (defaulting to `~/.config/depclean/ignore`).

By default, the global ignore file is seeded with:
```text
target/release/*.exe
.git
```

## Development

### Running Tests

```bash
cargo test
```

## License

This project is licensed under the **GNU General Public License v3.0**. See the [LICENSE](LICENSE) file for details.
