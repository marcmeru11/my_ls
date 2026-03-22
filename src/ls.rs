use std::collections::HashMap;
use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::cmp::Ordering;

use crate::cli::Config;
use crate::io_mod as iow;
use crate::utils;

#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

/// Run the listing according to the provided config and colors.
pub fn run(config: &Config, colors: &HashMap<String, String>) -> io::Result<()> {
    let stdout = std::io::stdout();
    let mut buf = BufWriter::new(stdout.lock());

    for p in &config.paths {
        let path = Path::new(p);
        if !path.exists() {
            writeln!(buf, "{}: No such file or directory", p)?;
            continue;
        }

        if !config.long {
            if path.is_dir() {
                // Collect entries with is_dir flag. Optionally build a locale key for sorting.
                struct Entry { name: std::ffi::OsString, is_dir: bool, key: Option<String> }
                let mut vec: Vec<Entry> = fs::read_dir(path)?
                    .filter_map(Result::ok)
                    .filter_map(|e| {
                        let name = e.file_name();
                        let is_dir = e.file_type().ok().map(|t| t.is_dir()).unwrap_or(false);
                        let key = if config.locale { Some(name.to_string_lossy().into_owned()) } else { None };
                        Some(Entry { name, is_dir, key })
                    })
                    .collect();

                fn os_cmp(a: &std::ffi::OsStr, b: &std::ffi::OsStr) -> Ordering {
                    #[cfg(unix)] { a.as_bytes().cmp(b.as_bytes()) }
                    #[cfg(not(unix))] { a.to_string_lossy().cmp(&b.to_string_lossy()) }
                }

                let cfg_group_dirs_first = config.group_dirs_first;
                vec.sort_by(|a, b| {
                    // Grouping by directory/file first if requested (or default files-first behavior).
                    if a.is_dir != b.is_dir {
                        let ord = a.is_dir.cmp(&b.is_dir); // false < true => files first
                        return if cfg_group_dirs_first { ord.reverse() } else { ord };
                    }

                    // Same type (both files or both dirs): compare by locale key if requested, else by raw bytes.
                    match (&a.key, &b.key) {
                        (Some(ak), Some(bk)) => ak.cmp(bk),
                        _ => os_cmp(a.name.as_os_str(), b.name.as_os_str()),
                    }
                });

                if config.reverse { vec.reverse(); }

                for entry in vec {
                    if (config.dirs_only && !entry.is_dir) || (config.files_only && entry.is_dir) { continue; }
                    let _ = iow::write_name(&mut buf, entry.is_dir, colors, &entry.name);
                    let _ = buf.write_all(b"\n");
                }
            } else {
                // Single file path
                let is_dir = path.is_dir();
                if (config.dirs_only && !is_dir) || (config.files_only && is_dir) { /* skip */ }
                else {
                    let name = path.file_name().unwrap_or_else(|| std::ffi::OsStr::new(""));
                    let _ = iow::write_name(&mut buf, is_dir, colors, name);
                    let _ = buf.write_all(b"\n");
                }
            }
        } else {
            // Long mode: collect metadata and compute widths first.
            struct Item { name: std::ffi::OsString, is_dir: bool, nlink: u64, uid: u32, gid: u32, size: u64, mtime: i64, mode: u32, key: Option<String> }
            let mut items: Vec<Item> = Vec::new();
            for e in fs::read_dir(path)? {
                let e = match e { Ok(x) => x, Err(_) => continue };
                let is_dir = e.file_type().ok().map(|t| t.is_dir()).unwrap_or(false);
                if (config.dirs_only && !is_dir) || (config.files_only && is_dir) { continue; }
                let meta = match e.metadata() { Ok(m) => m, Err(_) => continue };
                #[cfg(unix)] let (nlink, uid, gid, size, mtime, mode) = (meta.nlink(), meta.uid(), meta.gid(), meta.size(), meta.mtime(), meta.mode());
                #[cfg(not(unix))] let (nlink, uid, gid, size, mtime, mode) = (1u64, 0u32, 0u32, meta.len(), meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0), 0u32);
                let key = if config.locale { Some(e.file_name().to_string_lossy().into_owned()) } else { None };
                items.push(Item { name: e.file_name(), is_dir, nlink, uid, gid, size, mtime, mode, key });
            }

            let mut w_nlink = 1usize; let mut w_uid = 1usize; let mut w_gid = 1usize; let mut w_size = 1usize;
            for it in &items {
                w_nlink = w_nlink.max(utils::digits(it.nlink));
                w_uid = w_uid.max(utils::digits(it.uid as u64));
                w_gid = w_gid.max(utils::digits(it.gid as u64));
                w_size = w_size.max(utils::digits(it.size));
            }

            // sort items similarly to the fast path
            let cfg_group_dirs_first = config.group_dirs_first;
            items.sort_by(|a, b| {
                if a.is_dir != b.is_dir {
                    let ord = a.is_dir.cmp(&b.is_dir);
                    return if cfg_group_dirs_first { ord.reverse() } else { ord };
                }
                match (&a.key, &b.key) {
                    (Some(ak), Some(bk)) => ak.cmp(bk),
                    _ => {
                        #[cfg(unix)] { a.name.as_bytes().cmp(b.name.as_bytes()) }
                        #[cfg(not(unix))] { a.name.to_string_lossy().cmp(&b.name.to_string_lossy()) }
                    }
                }
            });

            if config.reverse { items.reverse(); }

            for it in items {
                #[cfg(unix)] {
                    let mode_bytes = iow::format_mode(it.mode, it.is_dir);
                    let _ = buf.write_all(&mode_bytes);
                }
                write!(buf, "{:>width$} ", it.nlink, width = w_nlink)?;
                write!(buf, "{:>width$} ", it.uid, width = w_uid)?;
                write!(buf, "{:>width$} ", it.gid, width = w_gid)?;
                write!(buf, "{:>width$} ", it.size, width = w_size)?;
                let timestr = utils::format_time_simple(it.mtime);
                write!(buf, " {} ", timestr)?;
                let _ = iow::write_name(&mut buf, it.is_dir, colors, &it.name);
                buf.write_all(b"\n")?;
            }
        }
    }

    buf.flush()?;
    Ok(())
}
