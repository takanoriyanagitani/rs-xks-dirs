use std::io;
use std::process::ExitCode;

use rs_xks_dirs::write_all;

fn sub() -> Result<(), io::Error> {
    write_all()
}

fn main() -> ExitCode {
    sub().map(|_| ExitCode::SUCCESS).unwrap_or_else(|e| {
        eprintln!("{e}");
        ExitCode::FAILURE
    })
}
