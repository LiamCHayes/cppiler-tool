# Plan

5. **Enter.** Open nvim at the chosen line and copy the error with its context to the clipboard. The spec describes what happens after nvim closes, how much file context to copy, and what to do without a clipboard program.
   1. **Try more build systems first.** Done, waiting for its commit: CMake with Makefiles and Ninja, `ninja -C`, Meson and GCC 16.
6. **Finish.** Check speed with 1,000 diagnostics and write the README.

## Open items
- Recapture the `gcc16_*.txt` fixtures with a released GCC 16. They come from a pre-release version (16.0.1, 2026-03-22).
- When a build fails only at linking or in CMake itself, the tool says there are no diagnostics and hides the reason. Decide what to show instead.
