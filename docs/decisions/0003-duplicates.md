# 0003: Duplicate diagnostics

Date: 2026-12-25
Status: accepted

## Context
The same error often appears many times in one build, for example when several files include a broken header. The spec originally grouped diagnostics with the same message and location.

That is too broad for template errors. If two files misuse `std::sort` in the same way, both errors have the same message and the same location in `stl_algo.h`. Grouping them would hide one of the two calls that need fixing.

## Decision
Group diagnostics only when the severity, the message, the location and the line to open all match. Severity is included so that an error is never hidden behind a warning.

## Alternatives
- **Message and location only:** hides calls that need fixing, as above.
- **Compare the full include and template chains:** a broken header included by several files would be listed once per file, although there is only one line to fix.

## Consequences
- The line to open has to be chosen before grouping.
- One mistake in a template can appear several times, once for each call that triggers it, when the line to open differs.
