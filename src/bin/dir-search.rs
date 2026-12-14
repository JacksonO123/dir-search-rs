use dir_search_rs::{ParseConfig, SearchContents, search_with_config};
use std::{
    env,
    io::{self, Write},
    os::unix::ffi::OsStrExt,
    path::PathBuf,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1).peekable();
    let mut separator = b'\n';
    let mut contents = SearchContents::FileName(false);

    loop {
        match args.peek().and_then(|arg| arg.to_str()) {
            Some("--null") => separator = 0,
            Some("--contents") => contents = SearchContents::FileContents(None, false),
            Some("--") => {
                args.next();
                break;
            }
            Some("--help") => {
                println!("Usage: dir-search [--null] [--contents] [--] QUERY DIRECTORY...");
                return Ok(());
            }
            _ => break,
        }
        args.next();
    }

    let query = args
        .next()
        .ok_or("Missing query")?
        .into_string()
        .map_err(|_| "Invalid query")?;
    let dirs: Vec<PathBuf> = args.map(PathBuf::from).collect();
    let config = ParseConfig {
        search_dirs: dirs,
        search_strs: vec!["{search}".into()],
        search_contents: contents,
        parallel_preference: None,
    };

    let mut out = io::BufWriter::new(io::stdout().lock());
    for entry in search_with_config(&config, &query, None)? {
        out.write_all(entry.path().as_os_str().as_bytes())?;
        out.write_all(&[separator])?;
    }
    out.flush()?;

    Ok(())
}
