#!/usr/bin/env bash
# Recaptures the compiler output that the tests read. Needs g++ 15 and make.
# Review the diff afterwards: other GCC versions produce different text.
set -euo pipefail
export LC_ALL=C.UTF-8
cd "$(dirname "$0")/src"

# The sources are meant to fail, so a non-zero exit status is expected.
for source in *.cpp; do
    g++ -std=c++20 -Wall -fsyntax-only "$source" > "../${source%.cpp}.txt" 2>&1 || true
done

# Stand-in for GCC 16's default nested layout.
g++ -std=c++20 -Wall -fsyntax-only \
    -fdiagnostics-set-output=text:experimental-nesting=yes \
    std_sort.cpp > ../nested.txt 2>&1 || true

g++ -std=c++20 -Wall -fsyntax-only -fdiagnostics-color=always \
    std_sort.cpp > ../color.txt 2>&1 || true

# Inlining only happens when the optimizer runs.
g++ -std=c++20 -Wall -O2 -c -o /dev/null inlined.cpp > ../inlined.txt 2>&1 || true

make -k -j8 -O > ../parallel_build.txt 2>&1 || true

# Make prints absolute paths, so replace the ones from this computer.
make -k -C subdirs 2>&1 | sed "s|$PWD|/home/user/app|g" > ../subdirs.txt || true
