# Completed

Step numbers match the original order in `docs/plan.md`.

1. **Parser and fixtures.** Turn GCC text into diagnostics with include chains, template chains and notes. (`b27beaa`)
2. **Model.** Decide what to show and which line to open.
   - Choose the line to open: the first one in the user's code. (`e96c8f8`)
   - Group duplicates with a count. (`b903866`)
   - Sort errors first and filter by severity. (`9b7e3a1`)
   - Resolve relative paths when the build runs in another directory. (`7979545`)
3. **Plain list.** Print the diagnostics to stdout and exit with 1 if there are errors. (`d9f3c6c`)
4. **Interactive list.** Browse, expand and filter the diagnostics in the terminal.
   - State: the selection, expanded entries and filter. (`1b062d1`)
   - Drawing and scrolling, with `ratatui`. (`ac9c13e`)
   - Terminal: keys, choosing between the two lists, and restoring the terminal. (`2983197`)
   - Tried on a multi-file `make` build that uses `fmt`, and updated the README. (`9846278`)
   - Tested with CMake, Ninja, Meson and GCC 16. (`a376b9a`)
   - Show the original build output, so that a failed link isn't hidden. (`8a42f92`)
5. **Enter.** Open the chosen line in nvim and copy the error with its context.
   - Clipboard text: the error, its locations and chains, and the code around the line that opens. (`1cddab8`)
   - Actions: open nvim, copy to the clipboard and return to the list. (`5fe10da`)
