mod cli;
mod colors;
mod io_mod;
mod ls;
mod utils;

use std::io;

fn main() -> io::Result<()> {
    let config = match cli::parse_args() { Some(c) => c, None => return Ok(()) };
    let colors = colors::parse_ls_colors();
    ls::run(&config, &colors)
}
