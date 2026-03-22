use std::collections::HashMap;
use std::env;

/// Parse LS_COLORS into a map of key -> ANSI escape sequence like "\x1b[01;34m"
pub fn parse_ls_colors() -> HashMap<String, String> {
    let mut map = HashMap::new();

    if let Ok(ls) = env::var("LS_COLORS") {
        for part in ls.split(':') {
            if part.is_empty() {
                continue;
            }
            if let Some((k, v)) = part.split_once('=') {
                // v is like "01;34" or "0" etc. Prepend ESC and append "m" for terminal.
                let seq = format!("\x1b[{}m", v);
                map.insert(k.to_string(), seq);
            }
        }
    }

    map
}
