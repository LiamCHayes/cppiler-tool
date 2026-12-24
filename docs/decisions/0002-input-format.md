# 0002: Input format

Date: 2026-12-24
Status: accepted

## Context
The priority is that Enter opens the line in the user's own code that caused the error, not a standard library header. The spec originally called for SARIF input.

Tests with GCC 15.2, using a `std::sort` call on a `std::list`:

| | SARIF | Plain text |
|---|---|---|
| "required from here" line pointing at the user's call | Missing | Present |
| Output for one template error | 348 KB | 2.8 KB |
| 40 failing files, 16 at a time, ungrouped, one pipe | 3-8 files unreadable per run | All 40 errors present, 4-16 files' output interleaved |
| Compiler flags | Needed | None |

## Decision
Parse GCC's plain text output.

## Alternatives
- **SARIF alone:** never names the user's line in template errors. The SARIF 2.2 preview in GCC 15 omits it too.
- **Text and SARIF together:** the user's line still comes from the text, so this adds a second parser and matching logic without avoiding text parsing.
- **GCC JSON:** removed in GCC 16.
- **Clang SARIF:** includes the user's line, but projects must also build with Clang, and it reports different errors from GCC.

## Consequences
- Text has no formal schema. Fixtures have to catch layout changes between GCC versions.
- GCC 16 shows C++ notes as nested bullets by default. `-fno-diagnostics-show-nesting` restores the old layout.
- Interleaved parallel output can attach a chain or note to the wrong error. `make -O` avoids this.
- Messages translated into other languages aren't supported.
