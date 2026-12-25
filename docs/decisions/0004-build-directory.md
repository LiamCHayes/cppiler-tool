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
- The parser records the directory on each diagnostic. It also handles `Leaving directory`, because recursive `make` returns to the previous directory.
- Ninja prints a path relative to where it was started, so that is resolved against the outer directory or the current one.
- The current directory is passed into the model, which stays a pure function.
- Not every build prints these lines, so some relative paths may not resolve. The diagnostic is still listed.
- Parallel recursive `make` can interleave the lines and give the wrong directory.
