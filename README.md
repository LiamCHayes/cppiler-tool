# cppiler

A terminal tool that makes C++ compile errors easier to work through.

It lists each error once, errors before warnings, and shows the line in your own code
that caused it:

```
error: no match for ‘operator-’ (operand types are ‘std::_List_iterator<int>’ and ‘std::_List_iterator<int>’)
  std_sort.cpp:6:14
  reported in /usr/include/c++/15/bits/stl_algo.h:1907:50
  7 notes

1 error, 0 warnings
```

Press Enter to open that line in nvim and copy the error to the clipboard.

## Install

You need Linux and Rust 1.88 or newer. From the root of this repository:

```sh
cargo install --path .
```

This installs the `cppiler` command to `~/.cargo/bin`, which needs to be on your
`PATH`.

Opening errors needs `nvim`. Copying them needs `wl-copy` (from `wl-clipboard`) on
Wayland or `xclip` on X11.

## Usage

Pipe your build's output into `cppiler`:

```sh
cmake --build build 2>&1 | cppiler
```

Include `2>&1`, because compilers write their errors to stderr. Other build tools
work the same way:

```sh
make 2>&1 | cppiler
ninja -C build 2>&1 | cppiler
g++ -c main.cpp 2>&1 | cppiler
```

When the build finishes, the errors open in an interactive list:

| Key | Action |
|---|---|
| `j` / `k`, down / up | Next / previous error |
| `g` / `G` | First / last error |
| `Enter` | Open the line in nvim, and copy the error, its chains and the code around it |
| `Space` | Show or hide the details: full message, include and template chains, notes |
| `Ctrl-d` / `Ctrl-u` | Scroll half a screen |
| `f` | Show everything, only errors or only warnings |
| `q`, `Ctrl-c` | Quit |

When you close nvim, you return to the list at the same error.

To get plain text instead, pipe or redirect the output:

```sh
cmake --build build 2>&1 | cppiler | less
cmake --build build 2>&1 | cppiler > errors.txt
```

You can also read a saved build log:

```sh
cppiler < build.log
```

For parallel Make builds, add `-O` so that errors from different files don't get
mixed together:

```sh
make -j8 -O 2>&1 | cppiler
cmake --build build -j8 -- -O 2>&1 | cppiler   # CMake with Makefiles
```

Linker errors and CMake's own errors are not listed, but you can still see them in the
build's original output. cppiler prints it after you quit the interactive list, and
before the plain text list if there are no compile errors.

The exit status is 1 if there are compile errors and 0 otherwise, even if linking
failed. To run your program only after a successful build, set `pipefail`:

```sh
set -o pipefail
cmake --build build 2>&1 | cppiler && ./build/app
```

## Supported compilers

| Compiler | Status |
|---|---|
| GCC 15 | Supported |
| GCC 16 | Supported, tested with a pre-release version |
| Other GCC versions | Not tested |
| Clang, MSVC | Not supported |

GCC's messages must be in English. If yours aren't, set `LC_ALL=C.UTF-8` for the
build:

```sh
LC_ALL=C.UTF-8 cmake --build build 2>&1 | cppiler
```
