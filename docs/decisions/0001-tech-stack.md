# 0001: Tech stack

Date: 2026-12-24
Status: accepted

## Context
cppiler reads compiler output from a pipe, shows an interactive list in the terminal, and launches nvim and a clipboard program. It must stay responsive with 1,000 diagnostics and return an error on malformed data instead of crashing.

## Decision
Rust with Cargo, using `ratatui` and `crossterm` for the terminal UI. The input format is covered in `0002-input-format.md`.

## Reasons
- `Result` makes failures explicit in function signatures, which fits the malformed data rule.
- Parsing is fast and the tool ships as a single binary.
- Cargo covers build, test, format, lint and run.

## Alternatives
- **Go with Bubble Tea:** simpler language and quicker builds, but the compiler does less to enforce error handling.
- **C++ with FTXUI:** same language as the users, but needs the most tooling setup.
- **Python with Textual:** fastest to iterate on, but slower to start and harder to distribute as a single command.

## Consequences
- Compile times are longer and the learning curve is steeper than with Go.
- Any library beyond the two above still needs approval.
