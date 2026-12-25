# Plan

5. **Enter.** Open nvim at the chosen line and copy the error with its context to the clipboard. The spec describes what happens after nvim closes, how much file context to copy, and what to do without a clipboard program.
   1. **Try more build systems first.** CMake with Makefiles and with Ninja, `ninja -C`, Meson, and GCC 16 if it can be installed. Add a fixture for any output that differs from what we have.
6. **Finish.** Check speed with 1,000 diagnostics and write the README.

## Open items
- Capture fixtures from a real GCC 16. It isn't installed here, so `nested.txt` uses GCC 15's experimental nesting option as a stand-in.
- Capture a real `ninja -C` build. Ninja isn't installed here, so its `Entering directory` line is only tested with handwritten text.
