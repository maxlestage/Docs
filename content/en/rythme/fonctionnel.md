# Thinking functionally

This page explains the Rythme way of thinking: values that you never modify, chains of functions with `|>` or with dots, and the right choice between a loop and a list function.

> **Goals:**
>
> - you will know why a Rythme function never changes what it receives;
> - you will know how to chain steps with `|>` or with dots;
> - you will know how to give a small function `fn(x) = ...` to another function;
> - you will know how to choose between a loop and `map`, `filter`, `fold`, `find`...;
> - you will know how to keep a total, in a loop or with `fold`.

## Values that do not change

A Rythme function never changes what it receives. It gives a **new**
value:

```rythme
numbers = [3 1 2]
in_order = sort(numbers)
print(numbers in_order)
```

```sortie
[3 1 2] [1 2 3]
```

`sort` did not touch `numbers`. If you want to keep the sorted list under the
same name, give the **name** the new value:

```rythme
numbers = [3 1 2]
numbers = sort(numbers)
numbers = push(numbers 4)
print(numbers)
```

```sortie
[1 2 3 4]
```

The name changes, the value never does. It is like a label: you can take it
off one box and stick it on another, but the first box stays as it was. This
is also true when you change a single part: `numbers[0] = 9` gives the name
`numbers` a new list, and another name for the old list does not change.

This is easier to follow: when you give a list to a function, you are sure to
find it untouched afterwards. And a function that only looks at its arguments
always gives the same result, like a calculator key: `√9` is 3 today,
tomorrow, and in any order.

This is called **functional programming**: you build a program by putting
functions together, which receive a value and give a new one.

## Chaining with |>

`|>` reads "then". `x |> f` means `f(x)`. And `x |> f(a)` means
`f(x a)`: the value becomes the **first argument**. You then read the
calculation in the order it happens:

```rythme
result = [1 2 3 4 5 6]
  |> filter(is_even)
  |> map(fn(x) = x * x)
  |> sum

print(result)
```

```sortie
56
```

Step by step: `[1 2 3 4 5 6]`, then we keep the even numbers
`[2 4 6]`, then we square them `[4 16 36]`, then we add them up: 56.
Without `|>`, you would have to read backwards: `sum(map(filter(...) ...))`.

## Chaining with dots

The same calculation, with method-style calls. Each line that starts with
`.` continues the previous one:

```rythme
result = [1 2 3 4 5 6]
  .filter(is_even)
  .map(fn(x) = x * x)
  .sum

print(result)
```

```sortie
56
```

`xs.filter(f)` and `xs |> filter(f)` mean the same thing. Pick the style you
prefer, and keep it throughout your program.

## Giving a small function

`map` and `filter` need to know **what to do** with each element. You tell
them with a function. There are two ways:

- a function without a name, `fn(x) = ...`, written right there, when the
  calculation is short;
- the name of a function, without parentheses, when it already exists or when
  it deserves a name.

```rythme
fn sale_price(price) = price - price * 20 // 100

prices = [50 120 80]
print(prices.map(fn(p) = p + 5))
print(prices.map(sale_price))
```

```sortie
[55 125 85]
[40 96 64]
```

In `fn(p) = p + 5`, `p` is the name you give to the element received: 50,
then 120, then 80.

## map, filter and reject

- `map` transforms each element;
- `filter` keeps those for which the function answers `true`;
- `reject` removes those for which the function answers `true`.

```rythme
animals = ["bear" "elephant" "cat" "giraffe"]
print(animals.map(fn(a) = a.upper))
print(animals.filter(fn(a) = len(a) > 3))
print(animals.reject(fn(a) = len(a) > 3))
```

```sortie
["BEAR" "ELEPHANT" "CAT" "GIRAFFE"]
["bear" "elephant" "giraffe"]
["cat"]
```

Think of a colander: `filter` keeps what stays in the colander, `reject`
keeps what goes through.

## Combining everything with fold

`fold(list start f)` goes through the list while keeping an
**accumulator**, a value that grows with each element. `f` receives the
accumulator and the element, and gives the new accumulator:

```rythme
total = fold([1 2 3 4] 0 fn(acc x) = acc + x)
longest = ["kiwi" "banana" "fig"].fold("" fn(best w) = if len(w) > len(best) then w else best)
print(total longest)
```

```sortie
10 banana
```

For `total`, the accumulator is 0 at the start, then 0 + 1 = 1, then
1 + 2 = 3, then 3 + 3 = 6, then 6 + 4 = 10. `scan` shows these steps:

```rythme
print(scan([1 2 3 4] 0 fn(acc x) = acc + x))
```

```sortie
[1 3 6 10]
```

`fold` is for when there is no simpler function. For these two calculations,
`sum([1 2 3 4])` and `max_by(["kiwi" "banana" "fig"] len)` already do the job.

## Loop or list function

Rythme has loops, `for` and `while` (see [loops](boucles.md)), and list
functions. Ask yourself one question: do you want to **do** something, or to
**compute** a value?

- To do something with each element, like printing it, write a `for` loop.
- To compute a value from a list, a list function is shorter, and its name
  says what it does.

| You want... | Write |
|-------------|-------|
| to print each element | `for x in xs do print(x)` |
| a new list, element by element | `map` |
| to keep or remove some elements | `filter`, `reject` |
| to add up | `sum` |
| to count | `count` |
| to search | `find`, `any`, `all` |
| to take the start of the list | `take_while` |
| another calculation on the whole list | `fold`, or a `for` loop |
| to repeat as long as a condition is true | `while` |

```rythme
numbers = [4 8 15 16 23 42]
print(find(numbers is_odd) any(numbers fn(x) = x > 40) all(numbers fn(x) = x > 0))
print(take_while(numbers is_even) count(numbers is_even))
```

```sortie
Some(15) true true
[4 8] 4
```

- `find` gives the first element that matches, in an `Option`;
- `any` answers `true` if **at least one** element matches, `all` if
  **all** of them match;
- `take_while` takes the elements as long as they match, then stops;
- `count` counts those that match.

## Keeping a total in a loop

Here is the same sum, written in three ways:

```rythme
prices = [12 5 8]

total = 0

for p in prices do
  total += p
end

print(total)

print(fold(prices 0 fn(acc p) = acc + p))
print(sum(prices))
```

```sortie
25
25
25
```

- The loop gives the name `total` a new value on each turn: 0, then 12, then
  17, then 25.
- `fold` takes the same path: the accumulator `acc` plays the part of `total`.
- `sum` is the shortest, and the clearest.

> **Tip:** when a ready-made function exists, prefer it. Otherwise, take the
> form you find easiest to read: a loop is a very good choice, especially when
> the calculation takes several lines.

## A while loop

Sometimes there is no list, and you do not know how many turns you will need.
That is the job of `while`. Here is the Collatz sequence: as long as `n` is
not 1, you divide it by 2 if it is even, otherwise you compute `3 * n + 1`.
You count the steps:

```rythme
n = 27
steps = 0

while n != 1 do
  n = if is_even(n) then n // 2 else 3 * n + 1
  steps += 1
end

print(steps)
```

```sortie
111
```

On each turn, `n` and `steps` get a new value. When `n` is 1, the condition
`n != 1` is false and the loop stops.

There is one more tool for repeating,
[recursion](../debuter/glossaire.md#recursion): a function that calls itself.
It is the subject of the [next chapter](recursion.md).

## Common mistakes

### Forgetting fn in map

```rythme norun
print([1 2 3] |> map(x * 2))
```

```text
error[E003]: unknown name `x`
 --> main.ry:1:22
  |
1 | print([1 2 3] |> map(x * 2))
  |                      ^ not defined
  |
  = help: `map` wants a function: `fn(x) = x * 2`
  = more about this error: `rythme explain E003`
```

`map` expects a **function**, not a calculation. Write
`map(fn(x) = x * 2)`.

### Putting the arguments of fold in the wrong order

```rythme norun
total = fold([1 2 3] fn(acc x) = acc + x 0)
print(total)
```

```text
error[E005]: `fold` expects a function as argument 3, but got Int 0
 --> main.ry:1:42
  |
1 | total = fold([1 2 3] fn(acc x) = acc + x 0)
  |                                          ^ wrong kind of value
  |
  = help: usage: `fold(list start f)`
  = more about this error: `rythme explain E005`
```

The order is: the list, the starting value, then the function.
`fold([1 2 3] 0 fn(acc x) = acc + x)`.

### A filter that does not answer true or false

```rythme norun
print([1 2 3].filter(fn(x) = x % 2))
```

```text
error[E005]: the function given to `filter` must return true or false, but it returned a value of type Int
 --> main.ry:1:22
  |
1 | print([1 2 3].filter(fn(x) = x % 2))
  |                      ^^^^^^^^^^^^^ returns a value of type Int
  |
  = help: usage: `filter(list f)`
  = more about this error: `rythme explain E005`
```

In Python, `1` counts as true. Not in Rythme: ask a real question,
`x % 2 == 1`.

### Calculating right after a chain

```rythme norun
print([1 2 3] |> sum + 1)
```

```text
error[E001]: `+` cannot follow a `|>` step directly
 --> main.ry:1:22
  |
1 | print([1 2 3] |> sum + 1)
  |                      ^
  |
  = help: `|>` comes after the calculations: put the pipeline in parentheses,
      like `(x |> f) + 1`, or continue it with a function: `x |> f |> fn(v) = v + 1`
  = more about this error: `rythme explain E001`
```

Put the chain in parentheses: `([1 2 3] |> sum) + 1`.

## Test yourself

**Question 1:** rewrite `upper(trim("  hello "))` with `|>`.

> **Answer**
>
> `"  hello " |> trim |> upper`. You read it in order: first `trim`, then
> `upper`.

**Question 2:** what is `fold([2 3 4] 1 fn(acc x) = acc * x)`?

> **Answer**
>
> `24`: 1 × 2 = 2, then 2 × 3 = 6, then 6 × 4 = 24.

**Question 3:** which function replaces a loop that looks for the first
negative number in a list?

> **Answer**
>
> `find(numbers fn(x) = x < 0)`. It gives `Some(number)`, or `None` if
> there is none.

## Summary

- A function never changes what it receives: it gives a new value, which you
  can store under the same name.
- `x |> f(a)` means `f(x a)`: you read the calculation in order.
- `fn(x) = ...` is a small function without a name, which you give to `map`
  or `filter`.
- To compute a value from a list: `map`, `filter`, `sum`, `find`, `count`,
  `fold`.
- To do something with each element: `for`; to repeat as long as a condition
  is true: `while`.

Next: [recursion](recursion.md)
