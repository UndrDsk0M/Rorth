# Language and CLI reference

## Invoking Rorth

`rorth FILE.fs` reads one UTF-8 source file, checks definitions and references, and executes the top-level words. Output goes to standard output. Diagnostics go to standard error. Successful execution returns exit status 0.

## Values and names

- Integers range from −9223372036854775808 to 9223372036854775807. Overflow and division by zero fail.
- Strings are double-quoted Unicode text with JSON escapes. Flat records use JSON syntax and unique string keys. Field values can be strings or integers.
- Flags are integers: `true` is 1 and `false` is 0. Zero, an empty string, and an empty record are false in a condition.
- Word names are case-insensitive ASCII identifiers. Start with a letter or underscore, then use letters, digits, or underscores. Separate words and literals with whitespace.

## Built-in words

The rightmost item is the top of the stack.

| Words | Stack effect | Behavior |
| --- | --- | --- |
| `+` `-` `*` | `( a b -- n )` | Integer sum, difference, product |
| `//` `mod` | `( a b -- n )` | Floor quotient or remainder. For −7 and 3, the results are −3 and 2. |
| `<` `>` `<=` `>=` | `( a b -- flag )` | Integer comparison |
| `=` | `( a b -- flag )` | Value equality |
| `dup` | `( a -- a a )` | Duplicate the top |
| `swap` | `( a b -- b a )` | Exchange the top two |
| `drop` | `( a -- )` | Discard the top |
| `get` | `( record key -- value )` | Read an existing field |
| `put` | `( record key value -- updated )` | Return a record with the field inserted or replaced |
| `.` | `( value -- )` | Print an integer or string on its own line |

## Definitions and control flow

| Form | Behavior |
| --- | --- |
| `: name ... ;` | Define a word. Recursion and calls to later definitions in the file are supported. |
| `if ... else ... then` | Consume a condition and select a branch. The else branch is optional. |
| `times ... repeat` | Consume a nonnegative integer and execute the body that many times. |
| `begin ... until` | Execute the body, consume its condition, and repeat while false. |

## Fixed limits

| Resource | Limit |
| --- | ---: |
| Source file | 262,144 bytes |
| Instructions per run | 100,000 |
| Stack slots | 4,096 |
| Nested word calls | 128 |
| Individual value or final result list | 65,536 size units |

Size units count value nodes, UTF-8 text bytes, and integer magnitude bytes. The interpreter also checks the aggregate size of the final stack.

## Compatibility

The prototype implements the words above. Programs requiring floating-point arithmetic, lists, nested records, modules, a REPL, or Python callbacks currently use the [PyForth interpreter](https://undrdsk0m.github.io/PyForth/).
