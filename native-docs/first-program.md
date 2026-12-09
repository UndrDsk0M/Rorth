# Run your first file

Start with Cargo and a Rust toolchain installed. Download and extract the [Rorth source](https://github.com/UndrDsk0M/Rorth/archive/refs/heads/master.zip). Open a terminal in the folder containing `Cargo.toml` and build the executable.

```sh
cargo build --release --locked
```

The first build downloads dependencies. On macOS or Linux, the executable is `target/release/rorth`. On Windows it is `target\release\rorth.exe`.

## Calculate a price

Save the following as `price.fs` in the same folder. A backslash starts a comment at a token boundary.

```forth
\ Three tickets at 8 each, plus a booking fee of 2
3 8 * 2 + .
```

Run the file with the executable you built.

```sh
./target/release/rorth price.fs
```

In Windows PowerShell, use `.\target\release\rorth.exe price.fs`.

**Output**

```text
26
```

The stack starts empty. The literals push 3 and 8, and `*` replaces them with 24. Then `2 +` adds the fee. The final dot removes and prints 26. Try changing the ticket count to 4. You should get 34.

## Read an error

If you leave out the ticket count, the multiplication sees only one operand. Rorth reports the filename, line, and column of the failing word on standard error and exits with a failure status. Each invocation starts a fresh stack.
