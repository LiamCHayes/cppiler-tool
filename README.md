# cppiler

A terminal tool that makes C++ compile errors easier to work through.

> **Early development:** cppiler currently prints only the number of errors and
> warnings in a build.

## Install

You need Linux and Rust 1.88 or newer. From the root of this repository:

```sh
cargo install --path .
```

This installs the `cppiler` command to `~/.cargo/bin`, which needs to be on your
`PATH`.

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

Linker errors and CMake's own errors are not reported, so check the build output
if a build fails but cppiler finds nothing.

## Supported compilers

| Compiler | Status |
|---|---|
| GCC 15 | Supported |
| GCC 16 | Not yet tested |
| Other GCC versions | Not tested |
| Clang, MSVC | Not supported |

GCC's messages must be in English. If yours aren't, set `LC_ALL=C.UTF-8` for the
build:

```sh
LC_ALL=C.UTF-8 cmake --build build 2>&1 | cppiler
```
