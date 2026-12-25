# Plan

2. **Model.** Decide what to show and which line to open.
   1. Choose the line to open. See `docs/decisions/0005-users-code.md`.
   2. Group duplicates with a count. Needs a fixture where two files include the same broken header. See `docs/decisions/0003-duplicates.md`.
   3. Sort errors first and filter by severity.
   4. Resolve relative paths when the build runs in another directory. The parser needs to report `Entering directory` lines. See `docs/decisions/0004-build-directory.md`.
3. **Plain list.** Print the diagnostics to stdout, so the tool is useful before the UI exists. `main.rs` finds the project and build folders and passes them to the model.
4. **Interactive list.** Move with j/k, expand notes, filter by severity.
5. **Enter.** Open nvim at the chosen line and copy the error with its context to the clipboard.
6. **Finish.** Check speed with 1,000 diagnostics and write the README.

## Open items
- Capture fixtures from a real GCC 16. It isn't installed here, so `nested.txt` uses GCC 15's experimental nesting option as a stand-in.
