# Define words and loops

A named word lets you reuse a calculation. Put whitespace around the colon and semicolon. Save this program as `tickets.fs` and run it just as you ran `price.fs`.

```forth
: price 8 * 2 + ;
3 price .
4 price .
```

**Output**

```text
26
34
```

`price` expects the ticket count on the stack and leaves one total. In a word reference, that is written `( count -- total )`.

## Choose a branch

```forth
: category 30 >= if "group" else "standard" then ;
26 category .
34 category .
```

**Output**

```text
standard
group
```

The comparison consumes the price and 30. Then `if` consumes the flag, leaving only the string produced by the selected branch.

## Repeat a calculation

```forth
1 4 times 2 * repeat .
3 begin dup . 1 - dup 0 = until drop
```

**Output**

```text
16
3
2
1
```

The first line doubles 1 four times. The second prints the current count, subtracts one, then tests a copy against zero. The loop stops when the test succeeds. The final `drop` removes the zero.
