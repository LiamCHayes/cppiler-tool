# Plan

2. **Model.** Decide what to show. Choosing the line to open and grouping duplicates are done.
   1. Sort errors first and filter by severity.
   2. Resolve relative paths when the build runs in another directory, and treat `inner.h` and `./inner.h` as the same file when grouping. The parser needs to report `Entering directory` lines. See `docs/decisions/0004-build-directory.md`.
3. **Plain list.** Print the diagnostics to stdout, so the tool is useful before the UI exists. `main.rs` finds the project and build folders and passes them to the model.
4. **Interactive list.** Move with j/k, expand notes, filter by severity.
5. **Enter.** Open nvim at the chosen line and copy the error with its context to the clipboard.
6. **Finish.** Check speed with 1,000 diagnostics and write the README.

## Open items
- Capture fixtures from a real GCC 16. It isn't installed here, so `nested.txt` uses GCC 15's experimental nesting option as a stand-in.
