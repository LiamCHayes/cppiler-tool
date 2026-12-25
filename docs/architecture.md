# Architecture

## Data flow
```
stdin -> parser -> model -> UI -> nvim, clipboard
```

## Components
| Component | Job | External state |
|---|---|---|
| `src/main.rs` | Read stdin and connect the other parts | stdin |
| `src/parser.rs` | Turn GCC text into a list of diagnostics | None |
| `src/diagnostic.rs` | Types shared by every component | None |
| `src/model.rs` | Resolve paths, choose the line to open, group duplicates, sort and filter | None |
| UI (planned) | Draw the list and handle keys | Terminal |
| Actions (planned) | Open nvim, copy to the clipboard | Processes, files |

## Boundaries
- The parser and model are pure functions. They never read files, so anything they need from the system is passed in.
- The parser reports what GCC said. Choosing which line to open belongs to the model.
- The parser accepts any text. Lines it doesn't recognize are ignored.
- stdin is the pipe, so the UI and nvim have to read keys from `/dev/tty`.
