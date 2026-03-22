use std::env;

/// Simple CLI configuration
pub struct Config {
    pub dirs_only: bool,
    pub files_only: bool,
    pub long: bool,
    pub reverse: bool,
    pub group_dirs_first: bool,
    pub locale: bool,
    pub paths: Vec<String>,
}

/// Parse arguments. Returns None if help was printed or invalid args encountered.
pub fn parse_args() -> Option<Config> {
    let mut dirs_only = false;
    let mut files_only = false;
    let mut long = false;
    let mut reverse = false;
    let mut group_dirs_first = false;
    let mut locale = false;
    let mut paths: Vec<String> = Vec::new();

    for arg in env::args().skip(1) {
        match arg.as_str() {
            "-d" | "--dirs" | "--dirs-only" => dirs_only = true,
            "-f" | "--files" | "--files-only" => files_only = true,
            "-l" | "--long" => long = true,
            "-r" | "--reverse" => reverse = true,
            "-G" | "--group-directories-first" => group_dirs_first = true,
            "--locale" => locale = true,
            "-h" | "--help" => {
                print_usage();
                return None;
            }
            other if other.starts_with('-') => {
                eprintln!("Unknown option: {}", other);
                print_usage();
                return None;
            }
            other => paths.push(other.to_string()),
        }
    }

    if dirs_only && files_only {
        eprintln!("Cannot use --dirs-only and --files-only together");
        return None;
    }

    if reverse && group_dirs_first {
        // allowed together; reverse will invert the final order
    }

    if paths.is_empty() {
        paths.push(".".to_string());
    }

    Some(Config { dirs_only, files_only, long, reverse, group_dirs_first, locale, paths })
}

fn print_usage() {
    eprintln!("Usage: my_ls [OPTIONS] [PATHS]");
    eprintln!("Options:");
    eprintln!("  -d, --dirs-only        Show only directories");
    eprintln!("  -f, --files-only       Show only files");
    eprintln!("  -l, --long             Long (verbose) listing, like ls -l");
    eprintln!("  -r, --reverse          Reverse order");
    eprintln!("  -G, --group-directories-first  Show directories before files");
    eprintln!("      --locale           Use locale-aware collation for sorting (may be slower)");
    eprintln!("  -h, --help             Show this help message");
}
