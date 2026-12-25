# 0005: What counts as the user's code

Date: 2026-12-25
Status: accepted

## Context
Enter opens the first line in an error's chain that is in the user's code. The spec originally counted everything outside the compiler's system header directories. That includes libraries downloaded into the project, so misusing one would open the library's header instead of the user's call.

## Decision
The user's code is anything inside the project folder, except dependency and build folders. The spec lists how each is recognized.

## Alternatives
- **Outside system headers:** treats downloaded libraries as the user's code, as above.
- **Only `src/` and `include/`:** misses code in `tests/`, `app/` or the project root, and matches the `src/` and `include/` folders inside libraries.
- **Treat the directory the build ran in as the build folder:** `make -C src` would exclude the user's own `src/`.

## Consequences
- System headers need no special handling, because they are outside the project.
- A dependency in a folder with another name, such as `libs/`, counts as the user's code until there is a setting for it.
- The user's own libraries outside the project folder don't count.
- Generated code in a build folder doesn't count.
- Paths are compared as text, so the model stays pure. Symbolic links aren't followed.
