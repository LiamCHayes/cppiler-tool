# Spec: cppiler tool

## Problem
C++ compile errors are long and noisy. Goal is to reduce the amount of key strokes it takes to navigate to the location of the error in the source code, copy the error to the clipboard, and also copy the supporting context to debug.

## User
A C++ developer on Linux who works in the terminal with GCC.

## Features
1. Pipe GCC's plain text output to this tool from the terminal: `cmake --build build 2>&1 | cppiler`. Other build output is ignored, so this works whether the build tool prints diagnostics to stdout (Ninja) or stderr (Make).
2. Group diagnostics that have the same severity, message, location and line to open (see feature 4), with a count.
3. Collapse notes (template and include chains) under their parent.
4. Press Enter to open the line in the user's code that caused the error in nvim. This is the first of these that is in the user's code:
   1. The error location.
   2. The nearest "required from" line.
   3. The nearest include line.

   If none are, open the error location. "User's code" means inside the project folder, but not in a dependency or build folder:
   - The project folder is the nearest parent of the current directory that contains `.git`, or the current directory if there isn't one.
   - Dependency folders are named `_deps`, `vcpkg_installed`, `third_party`, `external` or `vendor`.
   - A build folder is a subfolder of the project that contains `CMakeCache.txt`.

   Also copy the error, its original location, the full include and template chains, and file context to the clipboard. The file context is the line that opens and 5 lines either side of it.

   When nvim closes, return to the list at the same entry. If there is no clipboard program, still open nvim, and show a message in the list afterwards.
5. Filter by severity.

## Non-goals
- Running or replacing the build system.
- Editing or auto-fixing code.
- Linker or CMake errors.
- Clang, for the first version. It lays out notes and template chains differently from GCC.
- MSVC, Windows or macOS.
- AI explanations of errors.

## Behavior
- Errors sort before warnings, otherwise keep compiler order.
- Input can hold output from many compiled files, mixed with other build output.
- Relative paths are resolved against the directory in the build output's most recent `Entering directory` line that it hasn't left, or the current directory if there isn't one.
- Unrecognized lines are ignored and invalid UTF-8 is replaced. Malformed input never crashes the tool.
- GCC messages are expected in English.
- A missing source file still lists the diagnostic.
- The interactive list opens when stdout is a terminal. Otherwise the plain list is printed, so piping and redirecting work.
- A build can fail without a compile error, for example at linking or in CMake, so its original output is printed to show why:
  - After the user quits the interactive list, always.
  - Before the plain list, if there are no errors. With errors, only the list is printed.
- No diagnostics: print the original output, say that no GCC errors or warnings were found, and exit cleanly without opening the interactive list.
- The exit status is 1 if there are errors and 0 otherwise, so `cppiler && ./app` doesn't run after a failed compile.

## Done means
- Works on fixtures from GCC, covering both the GCC 15 layout and GCC 16's nested layout.
- Misusing `std::sort` opens the user's call, not a standard library header.
- Handles 1,000 diagnostics without noticeable lag.
- Every error in the template fixture is readable without scrolling through its notes.
- README explains how to pipe a build into the tool, and recommends `make -O` for parallel Make builds so that output from different files isn't interleaved.

## Testing
- `tests/fixtures/` holds small C++ sources and the compiler output captured from them. `tests/fixtures/regenerate.sh` recaptures it.
- Tests run against the captured output, so they don't need a compiler.
- During development, run the tool on any fixture: `cargo run -- < tests/fixtures/<name>.txt`.

