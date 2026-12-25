# Plan

5. **Enter.** Open nvim at the chosen line and copy the error with its context to the clipboard. The spec describes what happens after nvim closes, how much file context to copy, and what to do without a clipboard program.
   1. **Actions** (`src/actions.rs`, `src/terminal.rs`). Done, waiting for its commit: open nvim, copy to the clipboard and return to the list.
6. **Finish.** Check speed with 1,000 diagnostics and write the README.

## Open items
- Recapture the `gcc16_*.txt` fixtures with a released GCC 16. They come from a pre-release version (16.0.1, 2026-03-22).
