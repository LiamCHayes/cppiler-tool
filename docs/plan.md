# Plan

3. **Plain list.** Print the diagnostics to stdout, so the tool is useful before the UI exists. `main.rs` finds the project and build folders and passes them to the model.
4. **Interactive list.** Move with j/k, expand notes, filter by severity.
5. **Enter.** Open nvim at the chosen line and copy the error with its context to the clipboard.
6. **Finish.** Check speed with 1,000 diagnostics and write the README.

## Open items
- Capture fixtures from a real GCC 16. It isn't installed here, so `nested.txt` uses GCC 15's experimental nesting option as a stand-in.
- Capture a real `ninja -C` build. Ninja isn't installed here, so its `Entering directory` line is only tested with handwritten text.
