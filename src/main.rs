use clap::Parser;
use config::Config;
use globset::{Glob, GlobSetBuilder};
use ignore::WalkBuilder;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

mod config;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    path: Option<PathBuf>,

    #[arg(short, long)]
    ignore_file: Option<PathBuf>,

    #[arg(short, long)]
    config: Option<PathBuf>,
}

fn main() {
    let args: Args = Args::parse();

    let config: Config = Config::load(args.config).expect("Failed to load config");

    let path = args
        .path
        .unwrap_or_else(|| env::current_dir().expect("Failed to get current directory"));
    let ignore_file = args.ignore_file;

    let mut walker = WalkBuilder::new(&path);
    walker.git_ignore(false);

    if let Some(depth) = config.max_depth {
        walker.max_depth(Some(depth as usize));
    }

    // Always support local .depcleanignore searched in every directory
    walker.add_custom_ignore_filename(".depcleanignore");

    // Add specific ignore file (explicit or config default)
    if let Some(ignore_path) = find_ignore(ignore_file, &config) {
        // If it's a specific path, use add_ignore
        // But only if it's NOT the local .depcleanignore which is already handled above
        if !ignore_path.ends_with(".depcleanignore") {
            walker.add_ignore(ignore_path);
        }
    }

    let delete_patterns = config.delete_paths.as_ref().map(|paths| {
        let mut builder = GlobSetBuilder::new();
        for pattern in paths {
            builder.add(Glob::new(pattern).expect("Invalid glob pattern"));
        }
        builder.build().expect("Failed to build glob set")
    });

    for result in walker.build() {
        match result {
            Ok(entry) => {
                let entry_path = entry.path();
                if let Some(glob_set) = &delete_patterns {
                    let relative_path = entry_path.strip_prefix(&path).unwrap_or(entry_path);
                    let rel_path_str = relative_path.to_string_lossy().replace('\\', "/");
                    let is_match = glob_set.is_match(&rel_path_str)
                        || (entry_path.is_dir() && glob_set.is_match(format!("{}/", rel_path_str)));

                    if is_match {
                        if entry_path.is_file() {
                            // Check age if min_age is set
                            if let Some(min_age_str) = &config.min_age {
                                if let Some(duration) = parse_duration(min_age_str) {
                                    if let Ok(metadata) = entry_path.metadata() {
                                        if let Ok(modified) = metadata.modified() {
                                            if modified.elapsed().unwrap_or(Duration::ZERO) < duration {
                                                continue;
                                            }
                                        }
                                    }
                                } else {
                                    println!("Warning: Invalid age format '{}'. Skipping deletion of {:?}", min_age_str, entry_path);
                                    continue;
                                }
                            }

                            println!("Deleting file: {:?}", entry_path);
                            if let Err(e) = fs::remove_file(entry_path) {
                                println!("Failed to delete file {:?}: {}", entry_path, e);
                            }
                        }
                        continue;
                    }
                }
            }
            Err(err) => println!("ERROR: {}", err),
        }
    }
}

fn find_ignore(ignore_file_arg: Option<PathBuf>, config: &Config) -> Option<PathBuf> {
    if let Some(arg) = ignore_file_arg {
        return Some(arg);
    }

    if let Some(cfg_ignore) = &config.ignore_file {
        let path = if cfg_ignore.starts_with("~/") {
            dirs::home_dir()?.join(&cfg_ignore[2..])
        } else if cfg_ignore.starts_with("~") {
            dirs::home_dir()?.join(&cfg_ignore[1..])
        } else {
            PathBuf::from(cfg_ignore)
        };
        if path.exists() {
            return Some(path);
        }
    }

    if let Ok(path) = env::current_dir() {
        let local_ignore = path.join(".depcleanignore");
        if local_ignore.exists() {
            return Some(local_ignore);
        }
    }

    if let Some(home) = std::env::var("DEPCLEAN_HOME")
        .map(PathBuf::from)
        .ok()
        .or_else(|| dirs::home_dir())
    {
        let global_ignore = home.join(".config").join("depclean").join("ignore");
        if global_ignore.exists() {
            return Some(global_ignore);
        }
    }

    None
}

fn parse_duration(s: &str) -> Option<Duration> {
    if s.len() < 2 {
        return None;
    }
    let (num_str, unit) = s.split_at(s.len() - 1);
    let num: u64 = num_str.parse().ok()?;
    match unit {
        "d" => Some(Duration::from_secs(num * 24 * 3600)),
        "h" => Some(Duration::from_secs(num * 3600)),
        "m" => Some(Duration::from_secs(num * 60)),
        "s" => Some(Duration::from_secs(num)),
        _ => None,
    }
}
