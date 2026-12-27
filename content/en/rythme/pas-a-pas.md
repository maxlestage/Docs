# Following a program step by step

This page teaches you to run a Rythme program "in your head", with a table that tracks the values at each step, on seven small programs that get richer and richer.

> **Goals:**
>
> - you will know how to fill in a trace table, one row per step;
> - you will know how to follow a condition, a loop, a function call and a recursive function;
> - you will know how to guess what a program prints **before** you run it;
> - you will know how to make a program show its steps, with `print`, `debug`, `rythme steps` and `rythme debug`.

## Why follow a program by hand

A computer follows instructions one by one, without ever skipping a
line. To understand a program, do the same: play the computer.

It's like following a cooking recipe with your finger: you read a line,
you do what it says, you note where you are, then you move on to the next one.

Your tool is a **trace table**: one column per name, one row per
step. You need a sheet of paper and a pencil.

```text
 ┌───────┬──────────────────────┬────────┬────────┐
 │ Line  │ What happens         │ name 1 │ name 2 │
 ├───────┼──────────────────────┼────────┼────────┤
 │   1   │ ...                  │  ...   │        │
 │   2   │ ...                  │  ...   │  ...   │
 └───────┴──────────────────────┴────────┴────────┘
```

Every example on this page follows the same method:

1. read the code;
2. **before running it, guess what it prints**, and write it down;
3. fill in the trace table;
4. run the program and compare.

> **Remember:** getting your guess wrong is not a problem. That is
> exactly where you learn: the table shows where your idea and the
> computer part ways.

## A name can change, a value does not

In Rythme, a name can be given a **new value** along the way:

```rythme
total = 10
total = total + 5
total += 1
print(total)
```

```sortie
16
```

On the second line, the computer **first** calculates what is to the right of
the `=`, with the old value: `10 + 5`. Then it gives the result to the name:
`total` is now 15. `total += 1` is the short way to write
`total = total + 1`.

A [value](../debuter/glossaire.md#value), however, is
[immutable](../debuter/glossaire.md#immutable). `push(xs 4)` gives a **new** list,
and `xs = push(xs 4)` gives it to the name `xs`. `xs[0] = 9` also gives a new list to the
name `xs`: another name that had the old one does not change (see
[the traps](pieges.md)).

In your table, never erase anything: when a name gets a new value, write it
**on a new row**, in the same column. The value of a name is always the last
one written in its column.

And when the program repeats something, with a loop or a recursive function,
you write one row per **round**.

## Program 1: names one after another

```rythme
price = 8
quantity = 3
total = price * quantity
discount = total // 4
to_pay = total - discount
print("To pay: €{to_pay}")
```

**Before running it, guess what it prints.** Reminder: `//` is
integer division, it keeps only the whole part.

The trace table, line by line:

| Line | What happens | price | quantity | total | discount | to_pay |
|------|--------------|-------|----------|-------|----------|--------|
| 1 | `price` receives 8 | 8 | | | | |
| 2 | `quantity` receives 3 | 8 | 3 | | | |
| 3 | `8 * 3` | 8 | 3 | 24 | | |
| 4 | `24 // 4` | 8 | 3 | 24 | 6 | |
| 5 | `24 - 6` | 8 | 3 | 24 | 6 | 18 |
| 6 | prints the text | 8 | 3 | 24 | 6 | 18 |

```sortie
To pay: €18
```

On line 6, Rythme replaces `{to_pay}` with the value in the `to_pay`
column: 18. Look at the staircase: here, each row gives a value to **one**
new name, and the other names keep theirs.

Try it: set `quantity = 5`. Fill in the table first: `total`
is 40, `discount` 10, and the program prints `To pay: €30`.

> **Remember:** one line of the program, one row of the table. To
> calculate, look for the value of a name in **its column**, higher up.

## Program 2: a condition

```rythme
temperature = 18
rain = true

outfit = if temperature >= 25 then "shorts"
  else if temperature >= 15 then "a sweater"
  else "a coat"

extra = if rain then " and an umbrella" else ""
print("Today: {outfit}{extra}")
```

**Before running it, guess what it prints.**

For a [condition](../debuter/glossaire.md#condition), add two
columns: the **question** asked, and the **answer**, `true` or `false`.

| Line | Question | Answer | What happens | outfit | extra |
|------|----------|--------|--------------|--------|-------|
| 1-2 | | | `temperature` = 18, `rain` = true | | |
| 4 | `18 >= 25`? | `false` | go to the `else` | | |
| 5 | `18 >= 15`? | `true` | take `"a sweater"` | `"a sweater"` | |
| 8 | `rain`? | `true` | take the text of the `then` | `"a sweater"` | `" and an umbrella"` |
| 9 | | | glue the two texts together | `"a sweater"` | `" and an umbrella"` |

```sortie
Today: a sweater and an umbrella
```

The questions are asked **from top to bottom**, and the first `true`
answer wins: line 6 (`"a coat"`) is never read. Blank lines count too, as
in your editor.

```text
 18 >= 25 ? ── no ──► 18 >= 15 ? ── yes ──► "a sweater"   (stop here)
     │
    yes
     ▼
 "shorts"
```

Try it: set `temperature = 30` and `rain = false`. The program
prints `Today: shorts`: the first question answers `true`, and
`extra` is the empty text `""`.

> **Remember:** for a condition, write the question and its answer
> in the table. Only the chosen branch is calculated.

## Program 3: adding up with a loop

A `for` [loop](../debuter/glossaire.md#loop) does the same lines again for
**each element** of a list. Here, `total` is like a basket you fill as you
walk through a shop.

```rythme
purchases = [4 10 3 7]
total = 0

for x in purchases do
  total += x
end

print("Total: {total}")
```

**Before running it, guess what it prints.**

The loop does one round **per element**. At each round, `x` takes the next
element, and `total` gets a new value:

| Round | total (before) | x | total (after) |
|-------|----------------|---|---------------|
| start | | | 0 |
| 1 | 0 | 4 | 4 |
| 2 | 4 | 10 | 14 |
| 3 | 14 | 3 | 17 |
| 4 | 17 | 7 | 24 |
| end | | | 24 |

```sortie
Total: 24
```

The secret of a good table for a loop: the **total (before)** of a round is
the **total (after)** of the previous round. Follow the arrow:

```text
 0 ──(+4)──► 4 ──(+10)──► 14 ──(+3)──► 17 ──(+7)──► 24
```

The `print` comes after `end`, so it is outside the loop: it runs only once,
at the end.

Once you understand the table, here is the short version. `sum` does the
same addition in one line:

```rythme
purchases = [4 10 3 7]
print(sum(purchases))
```

```sortie
24
```

Try it: replace `total = 0` with `total = 100`, like a wallet
that already holds €100. The table starts at 100, and the program
prints `Total: 124`.

> **Remember:** for a `for` loop, one row per element; the starting value
> of a round is always the result of the row above.

## Program 4: a function called twice

```rythme
fn with_tax(net) = net + net * 20 // 100

book = with_tax(15)
pen = with_tax(5)
print(book pen book + pen)
```

**Before running it, guess what it prints.** `with_tax` adds 20% to a price.

A [function](../debuter/glossaire.md#function) is a small machine:
you put a value in, another one comes out. At each call, its
[parameter](../debuter/glossaire.md#parameter) `net` takes the value given,
only for the duration of the call.

```text
 program                              function with_tax
 ───────                              ─────────────────
 book = with_tax(15)  ── net = 15 ──►   15 + 15 * 20 // 100
                                        = 15 + 300 // 100
                                        = 15 + 3
                      ◄── 18 ────────   = 18
 pen = with_tax(5)    ── net = 5 ───►   5 + 5 * 20 // 100
                                        = 5 + 100 // 100
                                        = 5 + 1
                      ◄── 6 ─────────   = 6
```

The trace table has a column for `net`. It only has a value
**during** a call:

| Step | Who is working | net | Calculation | book | pen |
|------|----------------|-----|-------------|------|-----|
| 1 | the program calls `with_tax(15)` | 15 | | | |
| 2 | `with_tax` | 15 | `15 + 300 // 100` = 18 | | |
| 3 | return: `book` receives 18 | | | 18 | |
| 4 | the program calls `with_tax(5)` | 5 | | 18 | |
| 5 | `with_tax` | 5 | `5 + 100 // 100` = 6 | 18 | |
| 6 | return: `pen` receives 6 | | | 18 | 6 |
| 7 | `print`, with `18 + 6` = 24 | | | 18 | 6 |

```sortie
18 6 24
```

The two calls are independent: the `net` of the first call is forgotten
before the second one. It's like a coffee machine: each cup is
made from scratch.

Try it: add `notebook = with_tax(with_tax(10))`. Follow the **inner**
call first: `with_tax(10)` gives 12, then `with_tax(12)` gives `12 + 240 // 100`,
that is 14.

> **Remember:** at each call, write down the value of the parameter, calculate,
> then bring the result back to where the call was written.

## Program 5: a list, with a condition inside

We count the students who passed (a grade of 10 or more):

```rythme
grades = [12 7 15 9 10]
passed = 0

for grade in grades do
  if grade >= 10 then passed += 1
end

print("{passed} passed out of {len(grades)}")
```

**Before running it, guess what it prints.** Watch out for the grade 10.

It's a loop (program 3) with a condition (program 2) at each round. Here,
the `if` has no `else`: when the answer is `false`, it does nothing. The
table combines the two:

| Round | passed (before) | grade | `grade >= 10`? | passed (after) |
|-------|-----------------|-------|----------------|----------------|
| start | | | | 0 |
| 1 | 0 | 12 | `true` | 1 |
| 2 | 1 | 7 | `false` | 1 |
| 3 | 1 | 15 | `true` | 2 |
| 4 | 2 | 9 | `false` | 2 |
| 5 | 2 | 10 | `true` | 3 |

```sortie
3 passed out of 5
```

In round 5, `10 >= 10` is true: `>=` means "greater than **or
equal to**". With `>`, the student who got 10 would not be counted.

Once you understand the table, here is the short version. `count` does
the same job in one line:

```rythme
grades = [12 7 15 9 10]
print(count(grades fn(g) = g >= 10))
```

```sortie
3
```

Try it: replace `>=` with `>` in the loop. Only the row of round 5 changes
in the table (`false`, `passed` stays at 2), and the program
prints `2 passed out of 5`.

> **Remember:** a condition inside a loop adds a "question?" column
> at each round. When the answer is `false`, the counter keeps its value.

## Program 6: a while loop

A `while` loop repeats its lines **as long as** its condition is true.
You save €30 each month for a bike that costs €100:

```rythme
savings = 0
months = 0

while savings < 100 do
  savings += 30
  months += 1
end

print("{months} months, €{savings}")
```

**Before running it, guess what it prints.**

The question is asked **before each round**. Put it first in the table:

| Round | `savings < 100`? | savings (after) | months (after) |
|-------|------------------|-----------------|----------------|
| start | | 0 | 0 |
| 1 | `0 < 100`: `true` | 30 | 1 |
| 2 | `30 < 100`: `true` | 60 | 2 |
| 3 | `60 < 100`: `true` | 90 | 3 |
| 4 | `90 < 100`: `true` | 120 | 4 |
| end | `120 < 100`: `false` | 120 | 4 |

```sortie
4 months, €120
```

The question is asked 5 times, but there are only 4 rounds: the last
answer, `false`, stops the loop.

Try it: replace `savings = 0` with `savings = 100`. The first answer is
already `false`: the loop does no round at all, and the program
prints `0 months, €100`.

> **Remember:** for a `while` loop, write the question and its answer at
> each round, and don't forget the last one, the one that answers `false`.

## Program 7: a recursive function

A [recursive](../debuter/glossaire.md#recursion) function calls
itself, on a shorter list, until the empty list (see
[recursion](recursion.md)). It is another way to repeat. Here is the
addition of program 3, written this way:

```rythme
fn add_up([] total) = total
fn add_up([x ..rest] total) = add_up(rest total + x)

print(add_up([4 10 3 7] 0))
```

The first definition is for `[]`, the empty list. In the second one,
`[x ..rest]` means: `x` is the first element, and `rest` is the list of all
the others.

**Before running it, guess what it prints.**

For each call, write down **which definition** is chosen, and the values
of the parameters:

| Call | List received | total received | Chosen definition | x | rest | Next call |
|------|---------------|----------------|-------------------|---|------|-----------|
| 1 | `[4 10 3 7]` | 0 | `[x ..rest]` | 4 | `[10 3 7]` | `add_up([10 3 7] 4)` |
| 2 | `[10 3 7]` | 4 | `[x ..rest]` | 10 | `[3 7]` | `add_up([3 7] 14)` |
| 3 | `[3 7]` | 14 | `[x ..rest]` | 3 | `[7]` | `add_up([7] 17)` |
| 4 | `[7]` | 17 | `[x ..rest]` | 7 | `[]` | `add_up([] 24)` |
| 5 | `[]` | 24 | `[]`: we stop | | | result: 24 |

```sortie
24
```

Compare with program 3: the `total` column holds exactly the same numbers.
The loop gives a new value to the name `total`; the recursion passes this
value to the next call.

```text
 add_up([4 10 3 7] 0)
   └─► add_up([10 3 7] 4)
         └─► add_up([3 7] 14)
               └─► add_up([7] 17)
                     └─► add_up([] 24)  ──►  24
```

Try it: call `add_up([] 0)`. The table has only one row: the
first definition is chosen right away, and the program prints `0`.

> **Remember:** for a recursion, one row per call. Write down which
> definition is chosen: that is what decides whether you continue.

## Making the program show its steps

Your table and the program don't agree? Ask the program
to show its steps.

### print, with labels

Add a `print` **with a label**: the name of what you are
printing. A number on its own, among others, says nothing. In a loop, put it
just before `end`: it shows the values at the end of each round.

```rythme
grades = [12 7 15]
passed = 0

for grade in grades do
  if grade >= 10 then passed += 1
  print("grade = {grade}, passed = {passed}")
end

print("At the end: passed = {passed}")
```

```sortie
grade = 12, passed = 1
grade = 7, passed = 1
grade = 15, passed = 2
At the end: passed = 2
```

Each printed line is a row of your table. Compare them one by
one: the first one that differs shows your mistake.

> **Tip:** once you have found it, remove these `print`s. They are for
> searching, not for staying.

### debug: printing without changing anything

`debug(value)` prints a value **and gives it back unchanged**. So you
can add it in the middle of a calculation without breaking it:

```rythme
price = 8
total = debug(price * 3) - 6
print("total = {total}")
```

```sortie
total = 18
```

The program also prints, separately, the position of the `debug` in the file
(line 2, column 9) and the value:

```text
[debug main.ry:2:9] 24
```

This message goes to the **error output**, a channel separate from the normal
output: it doesn't get mixed up with your program's results.

### rythme steps: the full calculation

`rythme steps file.ry` shows each step of each line, like
your table. With program 1 saved in `shopping.ry`:

```text
$ rythme steps shopping.ry
price = 8

quantity = 3

total = price * quantity
  → 8 * quantity
  → 8 * 3
  → 24

discount = total // 4
  → 24 // 4
  → 6

to_pay = total - discount
  → 24 - discount
  → 24 - 6
  → 18

print("To pay: €{to_pay}")
  → print("To pay: €18")
To pay: €18
  → ()
```

Each `→` is a step: a name replaced by its value, or an
operation done. For a single expression, give it between quotes.
With program 7 in `add_up.ry`:

```text
$ rythme steps add_up.ry "add_up([4 10 3 7] 0)"
add_up([4 10 3 7] 0)
  → add_up([10 3 7] 4)
  → add_up([3 7] 14)
  → add_up([7] 17)
  → add_up([] 24)
  → 24
```

It's exactly the "Next call" column of your table.

A loop is followed **round by round**. With program 3 in `total.ry`:

```text
$ rythme steps total.ry
purchases = [4 10 3 7]

total = 0

for x in purchases do
  total += x
end
  • x = 4
    → total = 4
  • x = 10
    → total = 14
  • x = 3
    → total = 17
  • x = 7
    → total = 24
  → ()

print("Total: {total}")
  → print("Total: 24")
Total: 24
  → ()
```

Each `•` is a round, with the value of `x`. Below it, `→ total = 4` gives the
new value of the name: these are the "x" and "total (after)" columns of your
table. For a `while` loop, the `•` shows the question and its answer, like
`• 120 < 100 → false` at the end of program 6.

The "Steps" button of the playground and `:steps` in interactive mode show
the same steps. The chapter [understanding a calculation step by
step](etapes.md) explains all the options.

### rythme debug: the debugger

A **debugger** pauses the program where you ask, so that you can look at the
value of each name at that moment. With program 3 in `total.ry`, let's pause
at line 5, the one with `total += x`:

```text
$ rythme debug total.ry
Debugging total.ry. Pause somewhere with `break 12` or `break function`, then `run`; `help` lists the commands.
(debug) break 5
breakpoint 1 at total.ry:5
(debug) run
● breakpoint 1
→ total.ry:5  top level
  5 |   total += x
(debug) locals
  x = 4
  purchases = [4 10 3 7]
  total = 0
(debug) continue
● breakpoint 1
→ total.ry:5  top level
  5 |   total += x
(debug) locals
  x = 10
  purchases = [4 10 3 7]
  total = 4
(debug) quit
debugger stopped
```

You type what comes after `(debug)`. `break 5` chooses the line, `run` starts
the program, `locals` shows the names and their values, `continue` goes on
until the next pause, `quit` stops everything. At each pause, line 5 is
**not done yet**: `x` and `total` are the "x" and "total (before)" columns of
your table.

`rythme help debug` gives the list of commands, and
[debugging](../debuter/deboguer.md) a method to hunt for a bug.

### scan: all the rounds of a fold

> **Note:** this part can wait. Read it once you know
> [fold](fonctionnel.md).

`fold` writes the loop of program 3 as a single expression: it starts from
0, and a small function gives the new total at each round. Replace `fold`
with `scan`, and you get **all** the totals, in other words the last column
of your table:

```rythme
purchases = [4 10 3 7]
print(fold(purchases 0 fn(total x) = total + x))
print(scan(purchases 0 fn(total x) = total + x))
```

```sortie
24
[4 14 17 24]
```

> **Remember:** `print` with labels to follow a loop, `debug` in the middle
> of a calculation, `rythme steps` to see a whole calculation or loop,
> `rythme debug` to stop on a line.

## Common mistakes

These mistakes happen **while filling in the table**. The programs
below show what happens when you write the code with the same
wrong idea.

### Calculating without keeping the result

You think "at each round, I add `x` to `total`", and you write only the
calculation:

```rythme norun
purchases = [4 10 3]
total = 0

for x in purchases do
  total + x
end

print(total)
```

```text
error[E024]: this line computes a value but does nothing with it
 --> main.ry:5:3
  |
5 |   total + x
  |   ^^^^^^^^^ this value is lost
  |
  = help: to change `total`, write `total += x`
  = help: to keep the value, give it a name: `result = ...`; to show it: `print(...)`.
      Alone on its line, `x + 1` computes a result that nothing keeps.
  = more about this error: `rythme explain E024`
```

`total + x` calculates a number, but gives it to nobody. In the table, the
`total` column would stay at 0. Only an `=` fills in a cell: write
`total = total + x`, or shorter, `total += x`.

That is what the last sentence of the message means: `x + 1` gives a new
number, but nothing keeps it. The name `x` keeps its value until an `=` gives
it another one.

### Going back to the starting value instead of the last one

The starting value is given **before** the loop. Inside the loop, it comes
back at each round:

```rythme
purchases = [4 10 3 7]
total = 0

for x in purchases do
  total = 0
  total += x
end

print(total)
```

```sortie
7
```

We wanted 24. Here, each round sets `total` back to `0`, then adds `x`: the
result is the last element. The table shows it right away: the
"total (before)" column is never used. Remove the `total = 0` from the loop,
and keep the one before it.

### Forgetting a round, or counting one too many

`1..5` contains **5** numbers: 1 and 5 included. But `slice(list 1 3)`
stops **before** position 3, and positions start at 0.

```rythme
print(len(1..5) 1..5)
print(slice([10 20 30 40] 1 3))
```

```sortie
5 [1 2 3 4 5]
[20 30]
```

Before filling in the table, write out the whole list, and number its
positions starting from 0. Count the rows at the end: there must be
one per element.

### Mixing up what is printed and what is returned

`print` **prints** a text, but what it **returns** is `()`, the value
"nothing interesting".

```rythme
x = print("hello")
print(x)
```

```sortie
hello
()
```

In the table, keep two things separate: the column of the value, and
what appears on the screen.

## Test yourself

**Question 1:** fill in the table for this program. What does it print?

```rythme
a = 5
b = a * 2
c = b - a
print(a + b + c)
```

> **Answer**
>
> | Line | a | b | c |
> |------|---|---|---|
> | 1 | 5 | | |
> | 2 | 5 | 10 | |
> | 3 | 5 | 10 | 5 |
>
> It prints `20`: 5 + 10 + 5.

**Question 2:** what does this loop print? Make the table of the rounds.
(`product *= x` means `product = product * x`.)

```rythme
product = 1

for x in [2 3 4] do
  product *= x
end

print(product)
```

> **Answer**
>
> | Round | product (before) | x | product (after) |
> |-------|------------------|---|-----------------|
> | start | | | 1 |
> | 1 | 1 | 2 | 2 |
> | 2 | 2 | 3 | 6 |
> | 3 | 6 | 4 | 24 |
>
> It prints `24`. We start from 1, not 0: with 0, everything would be
> multiplied by zero.

**Question 3:** with `fn f(n) = if n > 3 then n - 3 else n + 3`, what is
`f(f(2))`?

> **Answer**
>
> Start with the inner call. `f(2)`: the question `2 > 3` answers
> `false`, so 2 + 3 = 5. Then `f(5)`: `5 > 3` answers `true`, so
> 5 - 3 = 2. The result is `2`.

## Summary

- To understand a program, play the computer: one line of code, one
  row of the trace table.
- Guess the output **before** running it, then compare: the gap shows what
  you still need to understand.
- When a name gets a new value (`total += x`), write it on a new row: the
  last value in the column is the right one.
- For a loop or a recursion, one row per round or per call; the starting
  value is the one from the row above.
- For a `while` loop, also write the last question, the one that answers
  `false`.
- `print` with labels, `debug`, `rythme steps` and `rythme debug` show the
  steps of the program.

Next: [beginner traps in Rythme](pieges.md).
