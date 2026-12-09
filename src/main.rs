mod program;
mod runtime;

use std::{
    env,
    fs::File,
    io::{self, Read},
    process::ExitCode,
};

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let path = args.next().ok_or("usage: rorth FILE.fs")?;
    if args.next().is_some() {
        return Err("usage: rorth FILE.fs".into());
    }
    let mut source = String::new();
    File::open(&path)
        .and_then(|f| f.take(262_145).read_to_string(&mut source))
        .map_err(|e| format!("{}: {e}", path.to_string_lossy()))?;
    if source.len() > 262_144 {
        return Err("source size limit".into());
    }
    let mut stdout = io::stdout().lock();
    program::compile(&source)
        .and_then(|program| runtime::run(&program, &mut stdout))
        .map_err(|e| format!("{}:{e}", path.to_string_lossy()))
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
