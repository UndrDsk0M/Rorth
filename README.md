# Rorth

Rorth is a standalone Rust interpreter derived from [PyForth](https://github.com/UndrDsk0M/PyForth). It executes a subset of the same Forth+ source files as the Python reference interpreter.

## Documentation and tutorial

Follow the three lessons in order, or use the [documentation home](https://undrdsk0m.github.io/Rorth/) to jump to a topic.

1. [Run your first file](https://undrdsk0m.github.io/Rorth/first-program/) — build Rorth, run a ticket-price calculation, and read a stack error.
2. [Define words and loops](https://undrdsk0m.github.io/Rorth/control-flow/) — reuse a calculation, choose a branch, and repeat an operation.
3. [Update a record](https://undrdsk0m.github.io/Rorth/records/) — read a field and return an updated record while preserving the original.

For a quick lookup, use the [language and CLI reference](https://undrdsk0m.github.io/Rorth/reference/). It lists operand order, supported words, and execution limits.

## Quick start

From the repository root, build the release binary and try the shared example.

```sh
cargo build --release --locked
target/release/rorth examples/squares.fs
```

Expected output is `25`. Cargo needs access to the dependency registry for the initial build. The built executable takes one UTF-8 source filename.

## Current language coverage

- Signed 64-bit integers, true/false flags, Unicode JSON strings, and flat JSON records with integer or string fields.
- Arithmetic and comparisons: `+`, `-`, `*`, `//`, `mod`, `=`, `<`, `>`, `<=`, and `>=`. Integer overflow produces an error. Floor division and remainder follow PyForth’s negative-operand rules.
- Stack and record operations: `dup`, `drop`, `swap`, `get`, `put`, and terminal `.` for strings and integers.
- Case-insensitive ASCII word names, forward calls, recursion, backslash comments, nested `if/else/then`, `begin/until`, and `times/repeat`.
- Fixed budgets of 262144 source bytes, 100000 instructions, 4096 stack slots, 128 nested calls, and 65536 units per value and final result list.

The Python implementation remains the language reference for larger integers, floats, lists, nested collections, the full word set, Unicode identifiers, modules, the REPL, and Python callbacks. The prototype has no Python extension or embedding API. Diagnostics include file, line, and column. Exact wording and limit locations can differ outside the comparison suite.

## Compare the interpreters

```sh
python native-tests/compare.py target/release/rorth --benchmark
```

The suite compares stdout, exit status, and selected diagnostics using the local Python checkout. Omitting `--benchmark` runs just the correctness checks. Timings are median elapsed milliseconds across seven fresh processes per workload, after one warm-up pair. The script alternates interpreter order, checks matching output, and includes startup, parsing and execution. The empty script measures startup separately. These timings describe the standalone CLI and do not measure a long-lived embedded VM.
