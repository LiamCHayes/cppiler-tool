# Plan

1. **Parser and fixtures.** Turn GCC text into diagnostics with include chains, template chains and notes.
2. **Model.** Choose the line to open, group duplicates with a count, sort errors first, filter by severity, and resolve relative paths when the build runs in another directory.
3. **Plain list.** Print the diagnostics to stdout, so the tool is useful before the UI exists.
4. **Interactive list.** Move with j/k, expand notes, filter by severity.
5. **Enter.** Open nvim at the chosen line and copy the error with its context to the clipboard.
6. **Finish.** Check speed with 1,000 diagnostics and write the README.

## Open items
- Capture fixtures from a real GCC 16. It isn't installed here, so `nested.txt` uses GCC 15's experimental nesting option as a stand-in.
