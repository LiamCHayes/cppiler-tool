# CLAUDE.md

## Project
A terminal tool that makes C++ compile errors easier to work through.
- `docs/spec.md` describes the problem, scope, and features.
- `docs/plan.md` describes the next steps we have to take.
- `docs/completed.md` describes the work that we have already done.
- `docs/architecture.md` describes the components, data flow, and boundaries.
- `docs/decisions/` is a place to think through and document engineering decisions.

## Stack
- Language and build: Rust (edition 2024), Cargo.
- Terminal UI: `ratatui` with `crossterm`.
- Parsing GCC output: hand-written, no library.
- Tests: built-in `cargo test`. Format: `rustfmt`. Lint: `clippy`.
- External programs used at runtime: `nvim`, plus `wl-copy` (Wayland) or `xclip` (X11) for the clipboard.

These libraries are approved. Add each to `Cargo.toml` when the first code that uses it is written. See `docs/decisions/0001-tech-stack.md`.

## Commands
- Build: `cargo build`
- Test: `cargo test` (one test: `cargo test <name>`)
- Format: `cargo fmt` (check only: `cargo fmt --check`)
- Lint: `cargo clippy --all-targets -- -D warnings`
- Run: `cargo run -- < path/to/build.log`

## Workflow
- For anything beyond a small fix, propose a plan and wait for approval.
- Work in small steps. Add or update tests with each behavior change.
- When a task is finished, move it from `docs/plan.md` to `docs/completed.md` with a corresponding git commit hash.
- Don't make any commits, I'll handle the git workflow

## Rules
- Never weaken, skip or delete a test to make it pass.
- Don't add dependencies without asking.
- Don't silence warnings or lint checks without explaining why.
- If the spec is unclear or seems wrong, ask. Don't guess.

## Code conventions
- Try to push parts of code that depend on external state to the edges of the program. Most functions should be pure functions.
- Malformed data must return an error, not crash.
