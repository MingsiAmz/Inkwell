use std::{env::args, error::Error, process::ExitCode};

use Inkwell::cli::run;

fn main() -> ExitCode {
    let args: Vec<String> = args().collect();
    match run(args) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error {e}");
            if let Some(source) = e.source() {
                eprintln!("{source}");
            }
            ExitCode::FAILURE
        }
    }
}
