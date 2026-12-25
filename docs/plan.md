# Plan

4. **Interactive list.** See `docs/decisions/0006-interactive-by-default.md`.
   1. **State** (`src/app.rs`). The groups, selected entry, expanded entries and filter, and a function that applies an action such as "next" to them. The selection stays on the same entry when the filter changes, or moves to the nearest one shown. Tests cover the ends of the list, an empty filter and every action.
   2. **Drawing** (`src/ui.rs`). A pure function from state to screen. Scrolling with `Ctrl-d` / `Ctrl-u` belongs here too, because it depends on how tall entries are. Adds `ratatui`. Tests draw to its in-memory `TestBackend`, including the `std_sort` fixture, a narrow terminal and an expanded entry taller than the screen.
   3. **Terminal** (`src/main.rs`, `src/terminal.rs`). Choose between the two lists, turn keys into actions, read them from `/dev/tty`, and restore the terminal on exit and on panic. Adds `crossterm`. Start by checking that keys work while stdin is a pipe, because everything else depends on it.
   4. **Try it on real builds**, then update the README.

   Layout: each entry is the message cut to one line, with its count, and the line to open below it. Expanding shows the full message, where it was reported, the include and template chains, and the notes. A bottom line shows the totals, filter and keys.

   | Key | Action |
   |---|---|
   | `j` / `k`, down / up | Next / previous entry |
   | `g` / `G` | First / last entry |
   | `Ctrl-d` / `Ctrl-u` | Scroll half a screen, for long expanded entries |
   | `Space` | Expand or collapse |
   | `f` | Switch filter: all, errors, warnings |
   | `q`, `Ctrl-c` | Quit |

   `Enter` does nothing until step 5.
5. **Enter.** Open nvim at the chosen line and copy the error with its context to the clipboard.
6. **Finish.** Check speed with 1,000 diagnostics and write the README.

## Open items
- Capture fixtures from a real GCC 16. It isn't installed here, so `nested.txt` uses GCC 15's experimental nesting option as a stand-in.
- Capture a real `ninja -C` build. Ninja isn't installed here, so its `Entering directory` line is only tested with handwritten text.
