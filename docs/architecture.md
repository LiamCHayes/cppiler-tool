# Architecture

## Data flow
```
stdin -> parser -> model -> plain list -> stdout
                         -> interactive list -> nvim, clipboard
```

## Components
| Component | Job | External state |
|---|---|---|
| `src/main.rs` | Read stdin, connect the other parts, set the exit status | stdin, stdout, current directory, file existence |
| `src/parser.rs` | Turn GCC text into a list of diagnostics | None |
| `src/diagnostic.rs` | Types shared by every component | None |
| `src/model.rs` | Resolve paths, choose the line to open, group duplicates, sort and filter | None |
| `src/project.rs` | Find the project and build folders | None. `main.rs` passes in the file check |
| `src/list.rs` | Format the plain list | None |
| `src/app.rs` | Hold the interactive list's state and apply actions to it | None |
| `src/report.rs` | Describe one diagnostic in full, for the clipboard and the interactive list | None |
| `src/ui.rs` | Lay out, scroll and draw the interactive list | None. Draws to a `ratatui` frame |
| `src/terminal.rs` | Read keys, show the interactive list, read the file that opens, restore the terminal | Terminal, files |
| `src/actions.rs` | Open nvim, copy to the clipboard | Processes, `/dev/tty` |

## Boundaries
- The parser and model are pure functions. They never read files, so anything they need from the system is passed in.
- The parser reports what GCC said. Choosing which line to open belongs to the model.
- The parser accepts any text. Lines it doesn't recognize are ignored.
- stdin is the pipe, so the UI and nvim have to read keys from `/dev/tty`.
