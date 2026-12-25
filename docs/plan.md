# Plan

5. **Enter.** Open nvim at the chosen line and copy the error with its context to the clipboard. The spec describes what happens after nvim closes, how much file context to copy, and what to do without a clipboard program.
   1. **Clipboard text** (`src/report.rs`). A pure function from a diagnostic and the text of the file that opens to the text to copy.
   2. **Actions** (`src/actions.rs`, `src/terminal.rs`). On `Enter`, read the file, copy with `wl-copy` on Wayland or `xclip` on X11, leave the list, run nvim with its input from `/dev/tty`, and return to the same entry. GCC counts columns as they look on screen, with tabs 8 wide, so check that nvim lands on the right character in a file indented with tabs. Then update the README.
6. **Finish.** Check speed with 1,000 diagnostics and write the README.

## Open items
- Recapture the `gcc16_*.txt` fixtures with a released GCC 16. They come from a pre-release version (16.0.1, 2026-03-22).
