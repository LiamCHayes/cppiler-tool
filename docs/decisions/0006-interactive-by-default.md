# 0006: Interactive by default

Date: 2026-12-25
Status: accepted

## Context
cppiler has a plain list and will have an interactive one. Something has to choose between them.

## Decision
Open the interactive list when stdout is a terminal and there is something to show. Otherwise print the plain list.

## Alternatives
- **An option for the interactive list:** the main use would need extra typing on every run.
- **An option for the plain list only:** scripts that forget it would hang waiting for a key.

## Consequences
- `cppiler | less` and `cppiler > errors.txt` give the plain list.
- stdin is the build's output, so keys have to come from `/dev/tty`.
- The exit status is the same in both, so `cppiler && ./app` waits until the user quits the list.
