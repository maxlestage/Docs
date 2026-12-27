# Beginner traps in Rythme

This page gathers the twelve surprises that most often block beginners in Rythme, especially those coming from another language, each with the real message and the right way to write it.

> **Goals:**
>
> - you will know why `push` does not change a list, and how to change a value without surprises;
> - you will know how to write a loop without mistakes, and how to replace a `null` value;
> - you will know how to avoid the number traps: `/`, `//` and `0.1 + 0.2`;
> - you will know what `+` does between a text and a number;
> - you will know how to read Rythme's messages when you fall into a trap.

## How to read this page

Each trap follows the same order:

```text
1. What you expect           (the habit from another language)
2. What Rythme does          (the code and its real message)
3. Why                       (a sentence or two)
4. The fix                   (the code that works)
```

You do not need to read everything at once. Come back here when a message
surprises you.

> **Remember:** Rythme almost always warns you. Read the `help:` line of the
> message: it often gives the fix.

## Value traps

### 1. A function does not change an outside name

**You expect:** a function `add` can increase the `total` written above it.

```rythme norun
total = 10

fn add(n)
  total += n
end

add(5)
print(total)
```

```text
error[E011]: `total` is defined outside of this function, which cannot change it
 --> main.ry:4:3
  |
4 |   total += n
  |   ^^^^^ changed here
  |
1 | total = 10
  | ----- defined here
  |
  = help: a function cannot change a `total` defined outside of it: make the new value the last line of `add`, and keep it where you call it:
        total = add(...)
  = more about this error: `rythme explain E011`
```

**Why:** a name is a label stuck on a [value](../debuter/glossaire.md#value).
You can move it whenever you want: `total = total + 5` and `total += 5` work
very well.

```text
 total ──► [ 10 ]     then total += 5     total ──► [ 15 ]
```

But a function works in its own corner: it receives values and returns one.
It does not touch the labels of others. That way, a call never changes
anything behind your back.

**The fix:** the function **returns** the new total, and the code that calls
it keeps it.

```rythme
fn add(total n) = total + n

total = 10
total = add(total 5)
print(total)
```

```sortie
15
```

Try it: add the line `total += 1` before the `print`. You get 16.

### 2. push and put change nothing

**You expect:** `push(shopping "eggs")` adds the eggs to the list.

```rythme
shopping = ["bread" "milk"]
push(shopping "eggs")
print(shopping)
```

```sortie
["bread" "milk"]
```

The eggs are gone! Yet Rythme warned you, with a warning:

```text
warning[W008]: the result of `push` is lost
 --> main.ry:2:1
  |
2 | push(shopping "eggs")
  | ^^^^^^^^^^^^^^^^^^^^^ this value is lost
  |
  = help: `push(list x)` gives a new value, and changes nothing: `shopping` stays as it is.
      To change `shopping`, give it the new value:
        shopping = push(shopping "eggs")
```

**Why:** a function never changes what it receives. `push` makes a **new** list. Since
nobody gives it a name, it is lost. The same goes for `put` on a
[dictionary](../debuter/glossaire.md#dictionary).

**The fix:** give the new list to the name.

```rythme
shopping = ["bread" "milk"]
shopping = push(shopping "eggs")
print(shopping)
```

```sortie
["bread" "milk" "eggs"]
```

It is like a photocopy of the shopping list: you write on the copy, then you
stick the label `shopping` on the copy.

**You also expect (in Python):** `copy = grades` gives two names to the same list, so
changing one changes the other. In Rythme, it does not:

```rythme
grades = [12 15 9]
copy = grades
grades[0] = 20
print(grades copy)

ada = {name: "Ada" age: 36}
before = ada
ada.age = 37
print(ada before)
```

```sortie
[20 15 9] [12 15 9]
{name: "Ada" age: 37} {name: "Ada" age: 36}
```

`grades[0] = 20` gives a new list to the **name** `grades`. `copy` keeps the old one. The
same goes for a field of a [record](../debuter/glossaire.md#record).

The name of a `for` loop is a name of its own too:

```rythme norun
students = [{name: "Ada" grade: 12} {name: "Bob" grade: 9}]
for s in students do s.grade += 1
print(students)
```

```text
warning[W001]: the new value of `s` is lost at the next turn of the loop
 --> main.ry:2:22
  |
2 | for s in students do s.grade += 1
  |                      ^
  |
  = help: `s` is a name of its own; to change `students` itself, write:
        for [i s] in enumerate(students) do students[i].grade += 1
```

The program still prints the old grades.

**The fix:** change the list, with the position of the element.

```rythme
students = [{name: "Ada" grade: 12} {name: "Bob" grade: 9}]
for [i s] in enumerate(students) do students[i].grade += 1
print(students)
```

```sortie
[{name: "Ada" grade: 13} {name: "Bob" grade: 10}]
```

> **Remember:** `=` gives a new value to **one** name, even when it changes only a part
> (`grades[0] = 20`, `ada.age = 37`). The other names do not change.

### 3. A loop needs do, and break needs a loop

**You expect (in Python):** a colon opens the
[loop](../debuter/glossaire.md#loop).

```rythme norun
for x in [1 2 3]:
  print(x)
```

```text
error[E001]: expected `do`, found `:`
 --> main.ry:1:17
  |
1 | for x in [1 2 3]:
  |                 ^ expected `do` here
  |
  = help: the body of a loop starts with `do` and ends with `end`, not with `:` or braces
  = help: a `for` loop is written:
        for x in list do
          print(x)
        end
  = more about this error: `rythme explain E001`
```

**Why:** in Rythme, the body of a loop goes from `do` to `end`. This is true
for `for` and for `while`.

**The fix:**

```rythme
for x in [1 2 3] do
  print("element {x}")
end

n = 3

while n > 0 do
  print("again {n}")
  n -= 1
end
```

```sortie
element 1
element 2
element 3
again 3
again 2
again 1
```

> **Warning:** without the line `n -= 1`, the condition `n > 0` would stay
> true and the loop would never end. If this happens to you, `Ctrl+C` stops
> the program.

**You also expect:** `break` stops `each`, like a loop.

```rythme norun
each(["Ada" "Bob" "Eve"] fn(name)
  if name == "Bob" then break
  print(name)
end)
```

```text
error[E016]: `break` can only be used in a loop
 --> main.ry:2:25
  |
2 |   if name == "Bob" then break
  |                         ^^^^^ no loop around it
  |
  = help: a function given to `each` or `map` cannot stop it: use a loop, which `break` leaves:
        for x in xs do
          if x > 3 then break
          print(x)
        end
  = more about this error: `rythme explain E016`
```

**Why:** `each` calls a [function](../debuter/glossaire.md#function) for each element. In
this function, there is no loop to leave.

**The fix:** a real loop. `break` leaves it, and `continue` goes on with the next round.

```rythme
for name in ["Ada" "Bob" "Eve"] do
  if name == "Bob" then break
  print(name)
end
```

```sortie
Ada
```

Finally, to **compute** a new list, you do not need a loop: `map` is shorter.

```rythme
doubles = [1 2 3] |> map(fn(x) = x * 2)
print(doubles)
```

```sortie
[2 4 6]
```

Here is what `map` does, element by element:

| Step | x | x * 2 | List built |
|------|---|-------|------------|
| 1 | 1 | 2 | `[2]` |
| 2 | 2 | 4 | `[2 4]` |
| 3 | 3 | 6 | `[2 4 6]` |

Everything is explained in [loops](boucles.md).

Try it: replace `x * 2` with `x * x`. You get `[1 4 9]`.

### 4. There is no null

**You expect:** `null` (or `nil`, `None` in Python) to say "no
value".

```rythme norun
answer = null
```

```text
error[E001]: `null` is not used in Rythme
 --> main.ry:1:10
  |
1 | answer = null
  |          ^^^^ comes from another language
  |
  = help: Rythme has no null: use `None` for "no value" and `Some(x)` for a value
  = more about this error: `rythme explain E001`
```

**Why:** a forgotten [null](../debuter/glossaire.md#null) is the cause of
many crashes. Instead, Rythme puts the value in a box, an
[option](../debuter/glossaire.md#option): `Some(value)` when there is
something, `None` when the box is empty.

```rythme
print(first(["a" "b"]) first([]))
```

```sortie
Some("a") None
```

You do not compute directly with the box: `first([]) + 1` is an error. You
open it with `unwrap_or`, giving a fallback value:

```rythme
nothing = first([]) |> unwrap_or(0)
something = first([5 6]) |> unwrap_or(0)
print(nothing + 1 something + 1)
```

```sortie
1 6
```

Options are explained in detail in [handling errors](erreurs.md).

> **Remember:** no `:` to open a loop, no `null`. Rythme tells you what to write
> instead, in the `help:` line.

## Number and text traps

### 5. Division / always gives a decimal number

**You expect:** `6 / 3` is `2`.

```rythme
print(6 / 3 7 / 2 7 // 2)
```

```sortie
2.0 3.5 3
```

**Why:** `/` **always** gives a decimal number, a
[float](../debuter/glossaire.md#float) (`Float`), even when the division
comes out even. For an [integer](../debuter/glossaire.md#integer) (`Int`),
use integer division `//`.

The trap appears when you use the result as a position:

```rythme norun
grades = [12 15 9 18]
middle = len(grades) / 2
print(grades[middle])
```

```text
error[E005]: an index must be a whole number (Int), but got a value of type Float
 --> main.ry:3:14
  |
3 | print(grades[middle])
  |              ^^^^^^
  |
  = help: `/` always gives a Float: for a whole number, divide with `//`, like `(a + b) // 2`, or cut the decimals: `int(middle)`
  = more about this error: `rythme explain E005`
```

**The fix:** `//` gives an integer.

```rythme
grades = [12 15 9 18]
middle = len(grades) // 2
print(middle grades[middle])
```

```sortie
2 9
```

Try it: print `type_of(4 / 2)` then `type_of(4 // 2)`. You read `Float` then
`Int`.

### 6. 0.1 + 0.2 is not quite 0.3

**You expect:** `0.1 + 0.2 == 0.3` is `true`.

```rythme
print(0.1 + 0.2 0.1 + 0.2 == 0.3)
```

```sortie
0.30000000000000004 false
```

**Why:** the computer stores decimal numbers in binary, with a limited
number of digits. Some numbers, like 0.1, do not come out exact, just like
1/3 which is written 0.3333... in decimal. This is not specific to Rythme:
Python, JavaScript and Ruby do the same.

**The fix:** round before comparing, or count in integers (cents instead of
dollars).

```rythme
print(round(0.1 + 0.2 2) == 0.3 10 + 20 == 30)
```

```sortie
true true
```

### 7. With a text, + glues instead of adding

**You expect:** `"3" + 4` gives `7`.

```rythme
print("3" + 4)
print("age: " + 36)
```

```sortie
34
age: 36
```

**Why:** between a text and a number, `+` **glues** the two and gives a text.
This is handy to print `age: 36`. But `"3"`, between quotes, is a text, not
the number 3. And `input` always gives a text, even when you type digits.

The same trap, less visible: `+` goes from left to right.

```rythme
a = 2
b = 3
print("Total: " + a + b)
print("Total: {a + b}")
```

```sortie
Total: 23
Total: 5
```

The first line glues `2`, then `3`. The second one computes `a + b` between
the braces, then inserts the result.

Only `+` accepts this mix. The other calculations are refused:

```rythme norun
price = "12"
print(price - 2)
```

```text
error[E005]: cannot use `-` with Text and Int
 --> main.ry:2:13
  |
2 | print(price - 2)
  |             ^ Text - Int 2
  |
  = help: convert the text to a number first, with `int(t)` or `float(t)`
  = more about this error: `rythme explain E005`
```

And a text is never equal to a number:

```rythme
print("1" == 1 1 == 1.0)
```

```sortie
false true
```

**The fix:** turn the text into a number first, with `int`.

```rythme
price = "12"
print(int(price) - 2 int("3") + 4)
```

```sortie
10 7
```

If the text may not be a number, `int` could stop the program. Use `parse_int`
then. It gives a box `Ok(42)`, not `42`: open it with `unwrap_or`.

```rythme
print(parse_int("42") parse_int("hello"))
n = parse_int("42") |> unwrap_or(0)
print(n + 1)
```

```sortie
Ok(42) Err("\"hello\" is not a whole number")
43
```

> **Remember:** to show a value in a text, write `"{x}"`. To compute with a
> text, turn it into a number first: `int` or `parse_int`.

## Writing traps

### 8. An if that gives a value needs an else

**You expect:** without `else`, `sign` gets "nothing" when the condition is
false.

```rythme norun
x = 5
sign = if x > 0 then "positive"
print(sign)
```

```text
error[E019]: this `if` has no `else`
 --> main.ry:2:8
  |
2 | sign = if x > 0 then "positive"
  |        ^^ its value is used: it needs both cases
  |
3 | print(sign)
  | ----- expected `else` here
  |
  = help: to give a value, `if` needs both cases:
        if age >= 18 then "adult" else "minor"
  = more about this error: `rythme explain E019`
```

**Why:** here, `if` gives a value, like a calculation. It needs a value in
both cases.

**The fix:** add `else`.

```rythme
x = 5
sign = if x > 0 then "positive" else "negative or zero"
print(sign)
```

```sortie
positive
```

When `if` **does** something, without giving a value, `else` is not
required:

```rythme
x = 5
if x > 0 then print("x is positive")
if x > 100 then print("x is very large")
```

```sortie
x is positive
```

Another surprise: the [condition](../debuter/glossaire.md#condition) must
be `true` or `false`. An empty list or the number 0 do not mean
"false":

```rythme norun
basket = []
print(if basket then "full" else "empty")
```

```text
error[E005]: a condition must be `true` or `false`, but this is a value of type List
 --> main.ry:2:10
  |
2 | print(if basket then "full" else "empty")
  |          ^^^^^^ not a Bool
  |
  = help: to test if it is empty, use `is_empty(x)` or `not is_empty(x)`
  = more about this error: `rythme explain E005`
```

Write the whole question: `if is_empty(basket) then "empty" else "full"`.

### 9. end closes a block, not indentation

**You expect (in Python):** going back to the left is enough to end the
function.

```rythme norun
fn double(x)
  x * 2
print(double(4))
```

```text
error[E020]: missing `end` to close this `fn`
 --> main.ry:1:1
  |
1 | fn double(x)
  | ^^ this `fn` is never closed
  |
  = help: add `end` on its own line, after line 2
  = more about this error: `rythme explain E020`
```

**Why:** in Rythme, [indentation](../debuter/glossaire.md#indentation)
(the spaces at the start of lines) is only there for reading. The word
`end` closes a [block](../debuter/glossaire.md#block).

**The fix:**

```rythme
fn double(x)
  x * 2
end

print(double(4))
```

```sortie
8
```

```text
fn double(x)      ◄── opens the block
  x * 2           ◄── the content (two spaces: for your eyes)
end               ◄── closes the block
```

The same goes for an `if`, a `for`, a `while` or a `match` written on several
lines. On a single line, there is no `end`: `fn double(x) = x * 2`,
`for x in [1 2] do print(x)`.

> **Tip:** `rythme fmt main.ry` puts the spaces in the right place for
> you.

### 10. Accents and capital letters matter

**You expect:** `café` and `cafe` are the same.

```rythme norun
café = "espresso"
print(cafe)
```

```text
error[E003]: unknown name `cafe`
 --> main.ry:2:7
  |
2 | print(cafe)
  |       ^^^^ not defined
  |
  = help: did you mean `café`?
  = more about this error: `rythme explain E003`
```

**Why:** accents are allowed in names. But `é` and `e` are two different
letters, so `café` and `cafe` are two names.

**The fix:** pick one spelling and keep it everywhere. Many people write
their names without accents, so they never hesitate.

A capital letter at the start of a name causes another problem:

```rythme norun
Total = 3
```

```text
error[E003]: `Total` cannot name a value: it starts with a capital letter
 --> main.ry:1:1
  |
1 | Total = 3
  | ^^^^^ a capital letter
  |
  = help: a name for a value starts with a small letter: `total = 3` (capitals are for types and their cases)
  = more about this error: `rythme explain E003`
```

A name that starts with a capital letter is reserved for types and their
variants (see [your own types](types.md)). Write `total = 3`.

### 11. Positions are counted from 0

**You expect:** the first element is at position 1.

```rythme
grades = [12 15 9]
print(grades[0] grades[2] grades[-1])
```

```sortie
12 9 9
```

```text
 position:    0    1    2
 grades:    [ 12   15   9 ]
                       -1  (the last one, counting from the end)
```

So the last element of a list of 3 is at position 2, not 3:

```rythme norun
fruits = ["apple" "pear" "kiwi"]
print(fruits[3])
```

```text
error[E007]: index 3 is out of range: the list has 3 element(s)
 --> main.ry:2:14
  |
2 | print(fruits[3])
  |              ^ no element here
  |
  = help: valid indices go from 0 to 2 (or -1 for the last element)
  = help: to get an Option instead of an error, use `get(x 3)`
  = more about this error: `rythme explain E007`
```

**The fix:** `fruits[-1]` for the last one, or `get(fruits 3)` which gives
`None` instead of stopping.

### 12. The place of the - sign matters

**You expect:** `price -discount` is a subtraction.

```rythme
price = 10
discount = 3
print(price -discount)
```

```sortie
10 -3
```

**Why:** in a call or a list, a space **separates** the values. Rythme reads
two values here: `price`, then `-discount` ("minus discount"). It says
nothing, because both ways of writing are allowed.

**The fix:** put a space on **both** sides of the `-`.

```rythme
price = 10
discount = 3
print(price - discount)
print([price - 1 price -1])
```

```sortie
7
[9 10 -1]
```

For the same reason, a call is written without a space before the
parenthesis: `double(4)`, not `double (4)`.

Another surprise: a line that **starts** with `-` is a new line of code. It
does not continue the line above.

```rythme norun
price = 10
discount = 3
total = price
  - discount
print(total)
```

```text
error[E024]: this line computes a value but does nothing with it
 --> main.ry:4:3
  |
4 |   - discount
  |   ^^^^^^^^^^ this value is lost
  |
  = help: a line that starts with `-` is a new statement. To continue the line above,
      end that line with `-` instead:
        total = price -
          discount
  = more about this error: `rythme explain E024`
```

Leave the operator at the end of the first line:

```rythme
price = 10
discount = 3

total = price -
  discount

print(total)
```

```sortie
7
```

## Common mistakes

The whole page is about errors; here are three more habits from other
languages.

### Single quotes around a text

```rythme norun
name = 'Ada'
```

```text
error[E018]: unexpected character `'`
 --> main.ry:1:8
  |
1 | name = 'Ada'
  |        ^
  |
  = help: texts use double quotes: "hello"
  = more about this error: `rythme explain E018`
```

A text is always written between straight double quotes: `name = "Ada"`.

### Writing x++

```rythme norun
counter = 0
counter++
print(counter)
```

```text
error[E018]: `++` is not an operator in Rythme
 --> main.ry:2:8
  |
2 | counter++
  |        ^^
  |
  = help: to add one, write `x += 1`;
      to join two lists or two texts, use `+`: `[1] + [2]`
  = more about this error: `rythme explain E018`
```

To add 1, write `counter += 1`. In the same way, `-=`, `*=` and `/=` subtract,
multiply and divide.

### Comparing with = instead of ==

```rythme norun
x = 3
print(if x = 3 then "three" else "other")
```

```text
error[E001]: expected `then`, found `=`
 --> main.ry:2:12
  |
2 | print(if x = 3 then "three" else "other")
  |            ^ expected `then` here
  |
  = help: an `if` is written: `if condition then value else other_value`
  = help: Rythme has no named arguments (`name=value`): give the values in order, like `round(x 2)` (`rythme help NAME` shows the order)
  = more about this error: `rythme explain E001`
```

`=` gives a name, `==` compares: `if x == 3 then ...`.

## Test yourself

**Question 1:** this program prints `[1 2]`. Why is the 3 not there, and
how do you keep it?

```rythme
xs = [1 2]
push(xs 3)
print(xs)
```

> **Answer**
>
> `push` does not change `xs`: it makes a new list, lost here because no
> name keeps it. Write `xs = push(xs 3)`.

**Question 2:** what are `9 / 3` and `9 // 3`?

> **Answer**
>
> `3.0` and `3`. `/` always gives a decimal number; `//` gives an integer.

**Question 3:** what does `"2" + 3` give? And how do you get 5?

> **Answer**
>
> `"2" + 3` gives the text `23`: with a text, `+` glues. To get 5, turn the
> text into a number first: `int("2") + 3`.

## Summary

- A name can change (`total += 1`), but a function does not change an outside
  name: it returns the new value.
- `push` and `put` change nothing: give their result back to the name. `xs[0] = 9` and
  `r.field = v` give a new value to a single name, the others do not change.
- A loop goes from `do` to `end`, and `break` leaves it; in a function given to `each`,
  there is no loop to leave.
- No `null`: `Some(x)` and `None`.
- `/` gives a decimal number, `//` an integer; round before comparing
  decimal numbers.
- With a text, `+` glues: `"{x}"` to print, `int` or `parse_int` before you
  compute.
- An `if` that gives a value has an `else`, and `end` closes a block.
- A space separates the values: write `a - b`, and `f(x)` without a space.
- Names care about accents and capital letters, and positions start at 0.

Next: [exercises to get started](exercices-faciles.md)
