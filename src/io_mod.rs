use std::collections::HashMap;
use std::ffi::OsStr;
use std::io::Write;

pub fn write_name<W: Write>(w: &mut W, is_dir: bool, colors: &HashMap<String, String>, name: &OsStr) -> std::io::Result<()> {
    let reset = b"\x1b[0m";
    if is_dir {
        if let Some(seq) = colors.get("di") {
            w.write_all(seq.as_bytes())?;
            #[cfg(unix)] { use std::os::unix::ffi::OsStrExt; w.write_all(name.as_bytes())?; }
            #[cfg(not(unix))] { w.write_all(name.to_string_lossy().as_bytes())?; }
            w.write_all(reset)?;
            return Ok(());
        }
        w.write_all(b"\x1b[01;34m")?;
        #[cfg(unix)] { use std::os::unix::ffi::OsStrExt; w.write_all(name.as_bytes())?; }
        #[cfg(not(unix))] { w.write_all(name.to_string_lossy().as_bytes())?; }
        w.write_all(reset)?;
    } else {
        if let Some(seq) = colors.get("fi") {
            w.write_all(seq.as_bytes())?;
            #[cfg(unix)] { use std::os::unix::ffi::OsStrExt; w.write_all(name.as_bytes())?; }
            #[cfg(not(unix))] { w.write_all(name.to_string_lossy().as_bytes())?; }
            w.write_all(reset)?;
        } else {
            #[cfg(unix)] { use std::os::unix::ffi::OsStrExt; w.write_all(name.as_bytes())?; }
            #[cfg(not(unix))] { w.write_all(name.to_string_lossy().as_bytes())?; }
        }
    }
    Ok(())
}

#[cfg(unix)]
pub fn format_mode(mode: u32, is_dir: bool) -> [u8; 11] {
    let mut out = [b'-'; 11];
    out[0] = if is_dir { b'd' } else { b'-' };
    let masks = [0o400,0o200,0o100,0o040,0o020,0o010,0o004,0o002,0o001];
    let chars = [b'r',b'w',b'x',b'r',b'w',b'x',b'r',b'w',b'x'];
    for i in 0..9 {
        if (mode & masks[i]) != 0 { out[1+i] = chars[i]; } else { out[1+i] = b'-'; }
    }
    out[10] = b' ';
    out
}
