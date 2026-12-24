use std::io::{self, Read};

use cppiler::diagnostic::Severity;
use cppiler::parser::parse;

fn main() -> io::Result<()> {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;
    let diagnostics = parse(&String::from_utf8_lossy(&input));

    // Temporary output until the list exists.
    if diagnostics.is_empty() {
        println!("No diagnostics found.");
        return Ok(());
    }
    let errors = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.severity == Severity::Error)
        .count();
    println!("Errors: {errors}, warnings: {}", diagnostics.len() - errors);
    Ok(())
}
