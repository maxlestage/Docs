# First steps

This page covers the basics of Rythme: giving a name to a value, changing the value of a name, the kinds of values, calculations, texts, printing and comments.

> **Goals:**
>
> - you will know how to give a name to a value, then give that name a new value;
> - you will recognize the simple kinds of values: `Int`, `Float`, `Text`, `Bool`;
> - you will know how to calculate with `+`, `-`, `*`, `/`, `//`, `%` and `**`;
> - you will know how to insert a value into a text and print it;
> - you will know how to write a comment.

## Giving a name to a value

A [value](../debuter/glossaire.md#value) is a piece of data: a number, a
text... To find it again later, you give it a **name**. You write the
name, `=`, then the value:

```rythme
name = "Ada"
birth_year = 1815
print(name birth_year)
```

```sortie
Ada 1815
```

Line by line:

- `name = "Ada"` stores the text `"Ada"` under the name `name`;
- `birth_year = 1815` does the same with the number 1815;
- `print(name birth_year)` finds both values through their names, then
  displays them.

Picture a label stuck on a box: `name` is the label, `"Ada"` is what's
inside the box. In other languages, this is called a
[variable](../debuter/glossaire.md#variable).

`print` displays its values separated by a space, then goes to a new line.

## Giving a new value to a name

A score goes up, a total grows, a countdown goes down: a program often needs
to change the value of a name. Write the name again, `=`, then the new value:

```rythme
total = 10
print(total)
total = total + 5
print(total)
```

```sortie
10
15
```

Line by line:

- `total = 10`: the name `total` refers to 10, and `print` displays it;
- `total = total + 5`: Rythme first calculates what is to the right of the
  `=`, with the old value: 10 + 5. Then it gives the result, 15, to the name
  `total`;
- the last `print` displays the new value, 15.

The label `total` was peeled off the first box, then stuck on another one. So
the `=` sign does not mean "is equal to", as in math: it means "gets the
value".

Changing a name this way is so common that there is a short form:

```rythme
score = 10
score += 5
score -= 3
score *= 2
print(score)
```

```sortie
24
```

Line by line:

- `score += 5` is the short form of `score = score + 5`: `score` is 15;
- `score -= 3` takes away 3: `score` is 12;
- `score *= 2` multiplies by 2: `score` is 24. There is also `/=`, which
  divides.

**Your turn:** give the name `apples` to the value 4, add 3 to `apples`, then
print `apples`.

> **Solution**
>
> ```rythme
> apples = 4
> apples += 3
> print(apples)
> ```
>
> ```sortie
> 7
> ```

### The name changes, not the value

The label can move to another box, but what is **inside** a box never
changes. We say that a value is
[immutable](../debuter/glossaire.md#immutable). For example, the function
`upper` turns a text into capitals. It does not touch the original text: it
gives a new one.

```rythme
name = "ada"
print(upper(name))
print(name)
name = upper(name)
print(name)
```

```sortie
ADA
ada
ADA
```

Line by line:

- `print(upper(name))` displays the new text, `ADA`;
- `print(name)` still displays `ada`: the name `name` has not changed;
- `name = upper(name)` gives the new text to the name `name`: this time it has
  changed, and `print` displays `ADA`.

> **Remember:** to keep a result, give it a name, with `=`. It can be a new
> name, or a name that already exists.

## Kinds of values

You don't do the same thing with every value: you add two numbers, you turn
a text into capitals, but a number in capitals makes no sense. Knowing the
kind of a value tells you what you can do with it.

Every value has a kind, its [type](../debuter/glossaire.md#type). Here are
the four simplest ones:

| Kind | Examples | What for |
|-------|----------|-----------|
| `Int` | `42`, `-7`, `1_000_000` | whole numbers, or [integers](../debuter/glossaire.md#integer) |
| `Float` | `3.14`, `2.0` | numbers with a decimal point, or [floats](../debuter/glossaire.md#float) |
| `Text` | `"hello"` | texts, or [strings](../debuter/glossaire.md#string) |
| `Bool` | `true`, `false` | true or false, the [booleans](../debuter/glossaire.md#boolean) |

The `_` in `1_000_000` is only there to make it easier to read. A decimal
number is written with a **point**: `3.14`, not `3,14`.

`type_of` gives the kind of a value:

```rythme
print(type_of(42) type_of(3.14) type_of("hi") type_of(true))
```

```sortie
Int Float Text Bool
```

A `Float` is always displayed with a point, even when it is a whole number:
`2.0`. So you never mistake it for the `Int` `2`.

## Calculating

Programs very often calculate: a shopping total, an average, a fair share.
As on a calculator, you write the calculation and Rythme gives the result.

Here are the calculation **operators**:

| Operator | Means | Example | Result |
|-----------|-----------|---------|----------|
| `+` | plus | `7 + 2` | `9` |
| `-` | minus | `7 - 2` | `5` |
| `*` | times | `7 * 2` | `14` |
| `/` | divided by | `7 / 2` | `3.5` |
| `//` | whole-number division | `7 // 2` | `3` |
| `%` | remainder of the division | `7 % 2` | `1` |
| `**` | power | `7 ** 2` | `49` |

```rythme
print(2 + 3 * 4 (2 + 3) * 4)
print(7 / 2 6 / 3 7 // 2 7 % 3 2 ** 10)
```

```sortie
14 20
3.5 2.0 3 1 1024
```

A few rules to know:

- `*`, `/`, `//` and `%` come before `+` and `-`, like at school.
  Parentheses change the order.
- `/` **always** gives a `Float`, even when the division is exact:
  `6 / 3` is `2.0`.
- `//` gives the **whole-number division**: how many times does 2 fit in 7?
  3 times. `%` gives what is left over: 7 = 3 × 2 + **1**.
- `%` is often used to find out whether a number is even: `n % 2 == 0`.

Think of candy: 7 candies for 2 children, each one gets `7 // 2`, so 3,
and `7 % 2` is left over, so 1.

Whole numbers have no size limit:

```rythme
print(2 ** 100)
```

```sortie
1267650600228229401496703205376
```

To round or convert a number:

```rythme
print(round(3.7) round(3.14159 2) int(3.9) float(2))
```

```sortie
4 3.14 3 2.0
```

`round(x)` rounds to the nearest whole number, `round(x 2)` keeps two
decimals, `int` cuts off the decimals, `float` gives a decimal number.

**Your turn:** 17 candies are shared between 5 children. Write a program
that prints how many each child gets, then how many are left over.

> **Solution**
>
> ```rythme
> candies = 17
> children = 5
> print(candies // children candies % children)
> ```
>
> ```sortie
> 3 2
> ```

## Texts and insertion

A program often talks to the person using it: "Hello, Ada", "Total: 15
dollars". So it must build sentences that contain values, a bit like filling
in the blanks of a form.

A text is written between straight double quotes `"`. To put a value inside
a text, write it between braces `{...}`: this is **insertion**.

```rythme
name = "Ada"
age = 36
print("{name} is {age} years old.")
print("In ten years: {age + 10} years old.")
```

```sortie
Ada is 36 years old.
In ten years: 46 years old.
```

Line by line:

- `name` refers to `"Ada"` and `age` refers to 36;
- in `"{name} is {age} years old."`, Rythme replaces `{name}` with Ada and
  `{age}` with 36, then prints the sentence;
- on the last line, it first calculates `age + 10`, which is 46, then inserts
  it into the text.

So between the braces, you can write a calculation, not just a name.

`+` puts two texts end to end. It also sticks a number to a text:

```rythme
age = 36
print("Hel" + "lo")
print("age: " + age)
```

```sortie
Hello
age: 36
```

For a whole sentence, braces are easier to read:
`"{name} is {age} years old."`.

> **Warning:** only `+` accepts a text and a number. `"3" * 2` is an error,
> because `"3"`, with its quotes, is a text (see
> [common mistakes](#common-mistakes)).

A few useful functions on texts (the page
[working with text](texte.md) shows many more):

```rythme
print(upper("hi") len("été") trim("  ok  ") split("a,b,c" ","))
```

```sortie
HI 3 ok ["a" "b" "c"]
```

`upper` turns letters into capitals, `len` counts the characters, `trim`
removes the spaces around, `split` cuts into pieces.

**Your turn:** give the name `croissants` to 3 and the name `unit_price` to 2.
Using insertion, print the sentence `3 croissants cost 6 dollars.`

> **Solution**
>
> ```rythme
> croissants = 3
> unit_price = 2
> print("{croissants} croissants cost {croissants * unit_price} dollars.")
> ```
>
> ```sortie
> 3 croissants cost 6 dollars.
> ```

## Printing with print

Printing is your only way to see what a program does: without `print`, it
calculates in silence and you see nothing.

The parentheses are required: `print(...)`. Between them, you can give one or
more values:

```rythme
print("just one value")
print("two values:" 1 + 1)
print("three values:" 10 20)
```

```sortie
just one value
two values: 2
three values: 10 20
```

Line by line:

- the first line gives `print` one value: a text;
- the second gives it two: a text and the calculation `1 + 1`. Rythme
  calculates 2, then prints both;
- the last one gives it three: a text and two numbers.

A space is enough to separate the values, and they are also displayed
separated by a space. (You can write a comma between them, but it does
nothing.)

> **Warning:** put a space **on each side** of the minus sign.
> `print(10 - 4)` prints `6`. But `print(10 -4)` prints `10 -4`: Rythme sees
> two values there, 10 and -4.

## Comments

`#` starts a **comment**, up to the end of the line. Rythme ignores it: it's
a note for humans, including you three months from now.

```rythme
# An ordinary comment.
price = 12  # a comment after some code
print(price * 2)
```

```sortie
24
```

Line by line:

- the first line is only a comment: Rythme skips it;
- `price = 12` runs, and the comment after it is ignored;
- `print(price * 2)` calculates 12 × 2 and prints 24.

You will also come across `##`, two hash signs: it's a comment that
describes the function written just below it (see
[documenting with rythme doc](projet.md)).

## Accents in names

> **Note:** this part can wait. Read it once the basics feel solid.

A well-chosen name makes a program easy to read again. It must still follow
a few rules.

A name starts with a letter or `_`, then contains letters, digits and `_`.
Accents are allowed:

```rythme
prénom = "Élise"
âge = 28
print("{prénom} is {âge} years old.")
```

```sortie
Élise is 28 years old.
```

Uppercase and lowercase matter: `age` and `Age` are two different names. A
name that starts with a capital letter is reserved for types and their
variants (see [your own types](types.md)).

## Common mistakes

### Adding to a name that has no value yet

```rythme norun
score += 10
print(score)
```

```text
error[E003]: `score` has no value yet
 --> main.ry:1:1
  |
1 | score += 10
  | ^^^^^ used here
  |
  = help: give it a first value before this line, for example:
        score = 0
  = more about this error: `rythme explain E003`
```

`score += 10` means `score = score + 10`: so it needs a value to start from.
Write `score = 0` before it. The error is found before the program even runs.

### Mixing up capital and small letters

```rythme norun
name = "Ada"
print(Name)
```

```text
error[E003]: unknown name `Name`
 --> main.ry:2:7
  |
2 | print(Name)
  |       ^^^^ not defined
  |
  = help: did you mean `name`? (capital and small letters are different)
  = more about this error: `rythme explain E003`
```

For Rythme, `name` and `Name` are two different names. Always write a name the
same way: `print(name)`.

### Calculating with a number in quotes

```rythme norun
price = "12"
print(price * 2)
```

```text
error[E005]: cannot use `*` with Text and Int
 --> main.ry:2:13
  |
2 | print(price * 2)
  |             ^ Text * Int 2
  |
  = help: convert the text to a number first, with `int(t)` or `float(t)`
  = help: to repeat a text or a list, use `repeat(x n)`
  = more about this error: `rythme explain E005`
```

With quotes, `"12"` is a text, not a number. Remove them: `price = 12`.

### Writing let or var before a name

```rythme norun
let age = 36
print(age)
```

```text
error[E001]: `let` is not used in Rythme
 --> main.ry:1:1
  |
1 | let age = 36
  | ^^^ comes from another language
  |
  = help: just write `name = value`: no keyword is needed, and `name = other` changes it later
  = more about this error: `rythme explain E001`
```

No keyword is needed: `age = 36`.

## Test yourself

**Question 1:** what are `9 / 2`, `9 // 2` and `9 % 2`?

> **Answer**
>
> `4.5`, `4` and `1`. `/` always gives a decimal number, `//` the
> whole-number division, `%` the remainder.

**Question 2:** what does this program print?

```rythme
price = 5
quantity = 3
print("Total: {price * quantity} dollars")
```

> **Answer**
>
> `Total: 15 dollars`. The calculation between braces is done, then
> inserted into the text.

**Question 3:** you have `points = 10` and you want 5 more points. What
should you write?

> **Answer**
>
> `points = points + 5`, or its short form `points += 5`. The name `points`
> then refers to 15. Writing just `points + 5` is an error (E024): the line
> calculates 15 but does nothing with it, and Rythme refuses to run the program.

## Summary

- `name = value` gives a name to a value. Later, `name = other_value` gives it
  a new one; `name += 1` is the short form of `name = name + 1`.
- A value itself never changes: a function like `upper` gives a new one.
- The simple kinds of values are `Int`, `Float`, `Text` and `Bool`;
  `type_of` gives the kind of a value.
- `/` always gives a decimal number, `//` the whole-number division, `%` the
  remainder, `**` the power.
- `"Hello {name}"` inserts a value into a text; `+` puts two texts, or a text
  and a number, end to end.
- `print(a b)` displays values, and `#` starts a comment.

Next: [Numbers and calculations](nombres.md)
