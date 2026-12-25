# 0004: Finding the build directory

Date: 2026-12-25
Status: accepted

## Context
GCC can print paths relative to the directory it ran in, which may not be the directory cppiler runs in. Opening a file needs the right path.

## Decision
Use the `Entering directory` lines that `make` and `ninja -C` print. If there are none, use the current directory.

## Alternatives
- **Current directory only:** wrong whenever the build runs elsewhere.
- **A `--build-dir` option:** reliable, but the user has to type it on every run. It can be added later if needed.

## Consequences
- The parser has to report these lines, which it currently ignores. It must also handle `Leaving directory`, because recursive `make` returns to the previous directory.
- The current directory is passed into the model, which stays a pure function.
- Not every build prints these lines, so some relative paths may not resolve. The diagnostic is still listed.
- Parallel recursive `make` can interleave the lines and give the wrong directory.
