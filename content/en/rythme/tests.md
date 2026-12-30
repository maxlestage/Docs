# Testing your code

A test is a small piece of code that checks that a function gives the right result: in Rythme, you write it next to the function, and `rythme test` runs them all at once.

> **Goals:**
>
> - write a test with `test "name" = ...` and `assert_eq`;
> - write a test of several lines, with `assert`;
> - run the tests with `rythme test`, and read the message of a failing test;
> - test a function that returns a `Result`.

## Why test

You write a function, you try it with a `print`, it works.
A week later, you change it... and without noticing, you break a case that
used to work.

A **test** keeps track of what must work: "double of 21 is 42". Instead of
trying everything again by hand, you run one command, and Rythme checks each
test for you, in a fraction of a second.

## A first test

A test starts with the word `test`, then its **name** between quotes, then
`=` and the check:

```rythme
fn double(x) = x * 2

test "double of 21 is 42" = assert_eq(double(21) 42)

print(double(5))
```

```sortie
10
```

`assert_eq(actual expected)` checks that two values are equal. Here, the
test says: "`double(21)` must give `42`".

Run with `rythme run`, as usual, the program **ignores the tests**: only the
`print` runs. So tests can live in the same file as the code, without
changing anything about what it does.

> **Remember:** the name of a test is a sentence that says what you check.
> When a test fails, this name is what gets shown: it must be clear.

## Several checks in a block

A test can be written on several lines, without `=`, and ends with `end`.
It can then contain several checks:

```rythme
fn double(x) = x * 2

test "double keeps the sign"
  assert(double(-3) < 0 "double of -3 should be negative")
  assert_eq(double(0) 0)
  assert_eq(double(4) 8)
end

print(double(-3))
```

```sortie
-6
```

`assert(condition message)` checks that a condition is true. If it is
false, the message is shown.

| Function | Checks that |
|----------|-------------|
| `assert_eq(actual expected)` | the two values are equal |
| `assert(condition message)` | the condition is true |

> **Tip:** prefer `assert_eq` when you compare two values: if it fails, it
> shows what it got and what it expected.

## Running the tests with rythme test

Here is a file `calculations.ry`, with two functions and three tests:

```rythme
fn double(x) = x * 2

fn average(grades) = sum(grades) / len(grades)

test "double of 21 is 42" = assert_eq(double(21) 42)

test "double keeps the sign"
  assert(double(-3) < 0 "double of -3 should be negative")
  assert_eq(double(0) 0)
end

test "average of 10, 12 and 14" = assert_eq(average([10 12 14]) 12.0)

print(double(5))
```

```sortie
10
```

To run its tests, use `rythme test` instead of `rythme run`:

```sh
rythme test calculations.ry
```

```text
Running 3 test(s)
  ✓ double of 21 is 42
  ✓ double keeps the sign
  ✓ average of 10, 12 and 14
3 test(s): 3 passed, 0 failed (0 ms)
```

Each `✓` is a passing test. The last line sums it up, with the time taken
between parentheses (it changes a little from one run to the next).

During `rythme test`, the top-level lines like `print(double(5))` are
**skipped**: only the tests are shown. The names you define at the top level
(`rate = 20`) do exist in the tests.

## When a test fails

Let's add a wrong test to `calculations.ry`, on purpose:

```rythme norun
test "a deliberate mistake" = assert_eq(double(3) 7)
```

```text
Running 4 test(s)
  ✓ double of 21 is 42
  ✓ double keeps the sign
  ✓ average of 10, 12 and 14
  ✗ a deliberate mistake
error[E015]: assertion failed: the values are different
  --> calculations.ry:16:31
   |
16 | test "a deliberate mistake" = assert_eq(double(3) 7)
   |                               ^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: got:      6
       expected: 7
   = more about this error: `rythme explain E015`

4 test(s): 3 passed, 1 failed (0 ms)
```

Read it from top to bottom:

1. `✗` marks the test that failed, with its name;
2. the line and the column of the problem: `calculations.ry:16:31`;
3. what the function **got** (`6`) and what was **expected** (`7`);
4. the summary: 3 passed, 1 failed.

Here, the test is the one that is wrong: double of 3 really is 6. Sometimes,
it's the function: the test then saved you from a bug.

With `assert`, the message you wrote is shown. This test is wrong too: it
should have checked `not adult?(17)`.

```rythme
fn adult?(age) = age >= 18

test "18 years old is an adult" = assert(adult?(18) "18 years old should be an adult")
test "17 years old is a minor" = assert(adult?(17) "17 years old should be a minor")
```

```text
Running 2 test(s)
  ✓ 18 years old is an adult
  ✗ 17 years old is a minor
error[E015]: assertion failed: 17 years old should be a minor
 --> age.ry:4:34
  |
4 | test "17 years old is a minor" = assert(adult?(17) "17 years old should be a minor")
  |                                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this condition is false
  |
  = more about this error: `rythme explain E015`

2 test(s): 1 passed, 1 failed (0 ms)
```

> **Note:** when all the tests pass, `rythme test` ends with code 0;
> otherwise with code 1. Continuous integration tools (which run the tests
> on every change) rely on it.

## Choosing tests with --filter

When a file has many tests, `--filter` runs only those whose name contains a
word (ignoring upper and lower case):

```sh
rythme test calculations.ry --filter double
```

```text
Running 2 of 4 test(s)
  ✓ double of 21 is 42
  ✓ double keeps the sign
2 test(s): 2 passed, 0 failed, 2 left out by the filter (0 ms)
```

One more reason to give your tests clear names.

## Running again on every change with --watch

```sh
rythme test calculations.ry --watch
```

`--watch` runs the tests, then **waits**. Each time you save the file, the
tests run again on their own:

```text
Watching 1 file(s): the tests run again when one changes (Ctrl+C to stop).
```

Keep the terminal open next to your editor: you see the result every time
you save. `Ctrl+C` stops watching.

The same option runs the program itself again: `rythme run --watch calculations.ry`.

## Testing errors and Results

A function that can fail returns a `Result` (see
[handling errors](erreurs.md)). You test both cases with `assert_eq`, by
writing the expected `Ok(...)` or `Err(...)`:

```rythme
fn divide(a b) = if b == 0 then Err("division by zero") else Ok(a / b)

test "divide 10 by 4" = assert_eq(divide(10 4) Ok(2.5))

test "dividing by zero gives an error" = assert_eq(divide(1 0) Err("division by zero"))

test "two divisions in a row"
  half = divide(100 2)?
  tenth = divide(half 5)?
  assert_eq(tenth 10.0)
end

print(divide(10 4) divide(1 0))
```

```sortie
Ok(2.5) Err("division by zero")
```

The third test uses `?`, as in a function: if a step gives `Err(...)`, the
test stops and **fails**, showing the error. For example, with this test, on
line 13 of the file `bank.ry`:

```rythme norun
test "a failed division"
  x = divide(100 0)?
  assert_eq(x 1)
end
```

```text
  ✗ a failed division
error[E015]: the test ended with Err("division by zero")
  --> bank.ry:13:1
   |
13 | test "a failed division"
   | ^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = help: a test passes when it ends without error, and its value is not `false`, `Err(...)` or `None`
   = more about this error: `rythme explain E015`
```

The rule is simple: a test **passes** if it ends without error, and its
result is not `false`, `Err(...)` or `None`.

## Promises: requires and ensures

A test checks **one** example. A promise is checked at **every** call. It is
written at the top of the function:

- `requires` says what the function needs from its caller;
- `ensures` says what it guarantees. There, `result` is the result.

```rythme norun
fn share(sweets: Int children: Int) -> Int
  requires children > 0
  ensures result * children <= sweets
  sweets // children
end

print(share(12 4))
print(share(12 0))
```

The first call shows `3`. The second one breaks the promise: the program stops,
and the message shows the call at fault.

```text
error[E029]: `share` requires `children > 0`
 --> sweets.ry:8:7
  |
8 | print(share(12 0))
  |       ^^^^^^^^^^^ called here, with children = 0
  |
2 |   requires children > 0
  |            ------------ this promise is broken
  |
  = help: change what this call gives, or the promise
  = more about this error: `rythme explain E029`
```

`invariant condition`, at the top of a loop, is checked at each turn. And
`type Age = Age(years: Int) where years >= 0` refuses a negative age as soon as it
is built.

### Proving without running: rythme verify

Without running the program, Rythme finds the same mistake, and proves the rest:

```sh
rythme verify sweets.ry
```

```text
rythme verify sweets.ry        rythme 5.5.0 · sha256:9936f852c9b3

Contracts           BROKEN       2 PROVED, 1 BROKEN
Division by zero    PROVED       1 PROVED
Index in range      NONE
Value to unwrap     NONE
Termination         PROVED

sweets.ry:3  ensures result * children <= sweets  PROVED   by the integer rules
    relying on: children: Int; requires children > 0; sweets: Int
sweets.ry:7  requires children > 0                PROVED   by the integer rules
sweets.ry:8  requires children > 0                BROKEN   false with children = 0

Relies on, not proved: the integer rules, the compiler, the virtual machine (TESTED); the types written in the code
Leaves out: the other errors that stop a program, its time and its memory

Overall: BROKEN
```

`PROVED` means: true for **every** value, not only for those that were tried.
`CHECKED` means that Rythme could not prove it: the promise is then checked while
the program runs. `BROKEN` shows a case where it is false.

For a list, `all` says what is true of each element:
`requires all(marks fn(n) = n >= 0)`. Rythme follows it through `map`, `filter`,
`push` and loops. It also follows the fields of records and the keys of
dictionaries: after `if contains(ages name)`, it knows that `ages[name]` is
there. And it follows the length of texts, and Options: after `if is_some(x)`,
`unwrap(x)` has a value. Last, `Termination` is `PROVED` when Rythme knows that the
program always ends: each `while`, and each function that calls itself, gets
nearer to its end every time.

Rythme also follows the types with several cases, and the functions given to
others, like `half` given to `map`:

```rythme
type Tree = Leaf | Node(left: Tree value: Int right: Tree)

fn height(Leaf) = 0
fn height(Node(left _ right)) = 1 + max(height(left) height(right))

fn half(sweets: Int) -> Int
  requires sweets > 0
  sweets // 2
end

print(height(Node(Node(Leaf 1 Leaf) 2 Leaf)))
print(map([12 8] half))
```

```sortie
2
[6 4]
```

```sh
rythme verify tree.ry
```

```text
rythme verify tree.ry        rythme 5.5.0 · sha256:2958336dfd58

Contracts           PROVED       1 PROVED
Division by zero    PROVED       1 PROVED
Index in range      NONE
Value to unwrap     NONE
Termination         PROVED

tree.ry:12  requires sweets > 0  PROVED   by the integer rules

Relies on, not proved: the integer rules, the compiler, the virtual machine (TESTED); the types written in the code
Leaves out: the other errors that stop a program, its time and its memory

Overall: FULLY VERIFIED
```

The promise of `half` holds for each number of the list. And `height` always
ends: it only calls itself on pieces of the tree, smaller than the tree.

And it follows decimal numbers, and finds by itself what a loop keeps true at each
turn. Here, no `invariant` is written:

```rythme
fn total(prices: List(Float) discount: Float) -> Float
  requires all(prices fn(p) = p >= 0.0)
  requires discount >= 0.0 and discount <= 1.0
  ensures result >= 0.0
  sum = 0.0
  for p in prices do sum += p
  sum * (1.0 - discount)
end

fn positives(xs: List(Int)) -> List(Int)
  ensures all(result fn(x) = x > 0) and len(result) <= len(xs)
  kept = []
  for x in xs do
    if x > 0 then kept = push(kept x)
  end
  kept
end

print(total([2.5 4.0] 0.5))
print(positives([3 -1 2]))
```

```sortie
3.25
[3 2]
```

```sh
rythme verify cart.ry
```

```text
rythme verify cart.ry        rythme 5.5.0 · sha256:7073c6d671d8

Contracts           PROVED       4 PROVED
Division by zero    NONE
Index in range      NONE
Value to unwrap     NONE
Termination         PROVED

cart.ry:4  ensures result >= 0.0                                          PROVED   by the rules of numbers
    relying on: an element: Float; discount: Float; prices: List(Float); requires all(prices fn(p) = p >= 0.0); requires discount >= 0.0 and discount <= 1.0
cart.ry:11  ensures all(result fn(x) = x > 0) and len(result) <= len(xs)  PROVED   by the integer rules
    relying on: an element: Int; xs: List(Int)
cart.ry:19  requires all(prices fn(p) = p >= 0.0)                         PROVED   by the integer rules
cart.ry:19  requires discount >= 0.0 and discount <= 1.0                  PROVED   by the integer rules

Relies on, not proved: the rules of numbers, the compiler, the virtual machine (TESTED); the types written in the code
Leaves out: the other errors that stop a program, its time and its memory

Overall: FULLY VERIFIED
```

`sum` never goes below 0, and `kept` has only positive numbers: Rythme saw it in
the loops. When it does not find it, it says `CHECKED`: write an `invariant`
then.

## Finding what is slow: rythme profile

The program is right, but slow. Where does its time go? Here is `primes.ry`,
which counts the prime numbers up to 5000:

```rythme
fn is_prime(n)
  for d in 2..n - 1 do
    if n % d == 0 then return false
  end
  true
end

fn primes(limit)
  found = []
  for n in 2..limit do
    if is_prime(n) then found = push(found n)
  end
  found
end

print(len(primes(5000)))
```

```sh
rythme profile primes.ry
```

```text
669

Time of the program: 58.92 ms

  function  calls  its own time        with its calls
  is_prime  4 999      58.12 ms  99 %        58.12 ms   99 %  primes.ry:1
  primes        1       0.56 ms   1 %        58.81 ms  100 %  primes.ry:8

  line          calls      time
  primes.ry:16      3  58.92 ms  100 %  print(len(primes(5000)))
  primes.ry:11  5 668  58.60 ms   99 %  if is_prime(n) then found = push(found n)
  primes.ry:2       0  57.81 ms   98 %  for d in 2..n - 1 do
```

**its own time** is the time spent in the function itself; **with its calls**
adds that of the functions it calls. The first line is the one to improve:
here, `is_prime`. It tries every divisor, when it could stop at the square root
of `n`. One more line, at the top of its loop, makes this program more than ten
times faster:

```rythme norun
    if d * d > n then return true
```

Measure first, change after: the slow place is seldom the one you think.

## Comparing two ways: rythme bench

Two programs give the same answer. Which one is faster? Here is `loop.ry`:

```rythme
total = 0
for n in 1..200000 do total += n
print(total)
```

and `formula.ry`:

```rythme
n = 200000
print(n * (n + 1) // 2)
```

```sh
rythme bench loop.ry formula.ry
```

```text
  program        time             between
  loop.ry     9.94 ms  9.88 ms – 10.16 ms
  formula.ry  2.24 ms   2.12 ms – 2.39 ms  4.4 times as fast

30 runs of each, start included. The time is the median; 8 runs in 10 are in between.
```

Rythme runs each program several times, because a single run may come at a bad
moment. It speaks of a difference only when it is certain. Your times will be
different: what matters is the gap between the two.

## Where to put your tests

**Next to the code.** It's the simplest way: the tests of a function sit
right below it, in the same file. When you change the function, its tests
are right in front of you.

**In a separate file.** For a module (see [modules](modules.md)), you can
also write the tests in another file, which uses it with `use`. Here is
`geometry_test.ry`, next to `geometry.ry`:

```rythme norun
use geometry

test "area of a 2 by 3 rectangle" = assert_eq(geometry.rectangle_area(2 3) 6)

test "area of a square with side 4" = assert_eq(geometry.square_area(4) 16)
```

**A whole folder at once.** `rythme test .` runs the tests of all the `.ry`
files of the folder (and of its subfolders):

```sh
rythme test .
```

```text
Running 3 test(s) of ./calculations.ry
  ✓ double of 21 is 42
  ✓ double keeps the sign
  ✓ average of 10, 12 and 14
Running 2 test(s) of ./geometry_test.ry
  ✓ area of a 2 by 3 rectangle
  ✓ area of a square with side 4
2 file(s), 5 test(s): 5 passed, 0 failed (1 ms)
```

In a project created with `rythme new`, the tests go in the `tests/` folder,
and a plain `rythme test` runs them (see
[organizing a project](projet.md)).

## Common mistakes

### Forgetting the quotes around the name

```rythme norun
fn double(x) = x * 2

test double = assert_eq(double(21) 42)
```

```text
error[E001]: expected the name of the test, as a text, found the name `double`
 --> calculations.ry:3:6
  |
3 | test double = assert_eq(double(21) 42)
  |      ^^^^^^ expected the name of the test, as a text here
  |
  = help: example: `test "addition works" = assert_eq(1 + 1 2)`
  = more about this error: `rythme explain E001`
```

Fix: the name is a text, `test "double of 21" = ...`.

### Writing a test inside a function

```rythme norun
fn double(x)
  test "double" = assert_eq(x * 2 42)
  x * 2
end
```

```text
error[E001]: `test` can only be used at the top level of a file
 --> calculations.ry:2:3
  |
2 |   test "double" = assert_eq(x * 2 42)
  |   ^^^^
  |
  = help: move it outside of the function or block
  = more about this error: `rythme explain E001`
```

Fix: write the test **after** the function, at the top level, without
indentation: `test "double of 21" = assert_eq(double(21) 42)`.

### Comparing with == instead of assert_eq

A test that ends with `false` fails, but without saying why:

```rythme
fn double(x) = x * 2

test "double of 3" = double(3) == 7
```

```text
Running 1 test(s)
  ✗ double of 3
error[E015]: the test returned `false`
 --> calculations.ry:3:1
  |
3 | test "double of 3" = double(3) == 7
  | ^^^^^^^^^^^^^^^^^^
  |
  = help: use `assert_eq(actual expected)` to see the values
  = more about this error: `rythme explain E015`

1 test(s): 0 passed, 1 failed (0 ms)
```

Fix: `test "double of 3" = assert_eq(double(3) 6)`. If it fails,
`assert_eq` shows the actual value and the expected value.

## Test yourself

1. What does `rythme run` do with a file that contains tests?

> **Answer**
>
> It ignores the tests and runs the program normally. Only `rythme test`
> runs the tests (and then skips the other top-level lines, like the
> `print`s).

2. Write a test that checks that `upper("rythme")` gives `"RYTHME"`.

> **Answer**
>
> ```rythme
> test "upper capitalizes" = assert_eq(upper("rythme") "RYTHME")
> ```

3. How do you run only the tests whose name contains "average"?

> **Answer**
>
> `rythme test calculations.ry --filter average`.

## Summary

- `test "name" = assert_eq(actual expected)` writes a test on one line;
  `test "name"` ... `end` writes one of several lines.
- `assert_eq` compares two values, `assert(condition message)` checks a
  condition.
- `rythme test file.ry` runs the tests; `rythme run` ignores them.
- A failing test shows its name, the line, and what was got and expected.
- `--filter word` chooses tests, `--watch` runs them again on every change,
  `rythme test .` runs the whole folder.
- `requires` and `ensures` are checked at every call; `rythme verify` says which
  ones are true for every value.
- A test fails if it stops on an error or ends with `false`, `Err(...)` or
  `None`: `?` is allowed in it.

Next: [writing good Rythme](style.md)
