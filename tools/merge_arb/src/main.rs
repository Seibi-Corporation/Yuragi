//! `cargo run -p merge_arb`: run it after editing any file in `arb/`.

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let folder = Path::new("src/core/l10n");
    let result = merge_arb::merge(&folder.join("arb")).and_then(|merged| merged.write_to(folder));
    match result {
        Ok(()) => {
            println!("Texts are up to date.");
            ExitCode::SUCCESS
        }
        Err(problems) => {
            for problem in problems {
                eprintln!("error: {problem}");
            }
            ExitCode::FAILURE
        }
    }
}
