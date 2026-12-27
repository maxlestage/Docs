# Loops

This page shows how to repeat an action with `for` and `while`, keep a total, and calculate a new list with `map`.

> **Goals:**
>
> - you will know how to repeat an action for each element of a list with `for`, and number the elements;
> - you will know how to keep a total during a loop with `total += x`;
> - you will know how to repeat "while" a condition is true with `while`;
> - you will know how to leave a loop with `break`, and go on with the next round with `continue`;
> - you will know how to calculate a new list with `map`, and choose between these tools.

This chapter follows [conditions](conditions-boucles.md): you know how to choose with `if` and `match`, and now you will learn how to repeat an action.

## Repeating with for

Imagine you are asked to print each item of a shopping list. Writing one `print` per
item would be long and tedious. A `for` **loop** does this work for you:

```rythme
for item in ["bread" "milk" "rice"] do
  print("To buy: {item}")
end

print("Done!")
```

```sortie
To buy: bread
To buy: milk
To buy: rice
Done!
```

Line by line:

- `for item in [...] do` reads "for each item of the list, do this";
- on the first round, `item` is `"bread"`; on the second, `"milk"`; on the third,
  `"rice"`;
- the indented line is the **body** of the loop: it runs on every round;
- `end` closes the loop. `print("Done!")` comes after it: it runs only once.

You choose the name that follows `for`. Pick a word that says what an element is:
`item`, `grade`, `name`...

When the body is a single instruction, write it on the same line, after `do`. Then
there is no `end`:

```rythme
for name in ["Ada" "Alan"] do print("Hello, {name}!")
```

```sortie
Hello, Ada!
Hello, Alan!
```

**Your turn:** write a program that prints "I like …" for each fruit of the list
`["apples" "pears" "kiwis"]`.

> **Solution**
>
> ```rythme
> for fruit in ["apples" "pears" "kiwis"] do
>   print("I like {fruit}")
> end
> ```
>
> ```sortie
> I like apples
> I like pears
> I like kiwis
> ```

## Numbering with enumerate

Sometimes you want to number what you go through, like the steps of a recipe or a
numbered shopping list.

`enumerate` gives each element with its position, starting from 0. The loop then
receives two names, between square brackets: the position, then the element.

```rythme
for [i item] in enumerate(["bread" "milk" "eggs"]) do
  print("{i + 1}. {item}")
end
```

```sortie
1. bread
2. milk
3. eggs
```

Line by line:

- on the first round, `i` is 0 and `item` is `"bread"`; on the second, 1 and
  `"milk"`; on the third, 2 and `"eggs"`;
- `print` shows `i + 1` so that the list starts at 1, the way people usually count.

## Counting with a range

To repeat a known number of times, go through a **range**. `1..3` is the list of the
numbers from 1 to 3, both ends included: `[1 2 3]`.

```rythme
for i in 1..3 do
  print("Round number {i}")
end
```

```sortie
Round number 1
Round number 2
Round number 3
```

**Your turn:** print the 5 times table, from `5 x 1 = 5` to `5 x 4 = 20`.

> **Solution**
>
> ```rythme
> for n in 1..4 do
>   print("5 x {n} = {5 * n}")
> end
> ```
>
> ```sortie
> 5 x 1 = 5
> 5 x 2 = 10
> 5 x 3 = 15
> 5 x 4 = 20
> ```

### By 2, or backwards

A range counts up by 1. `step_by(list n)` keeps one element out of every `n`, and
`reverse(list)` turns the list around:

```rythme
print(step_by(0..10 2))
print(reverse(1..5))
for n in reverse(1..3) do print(n)
print("Liftoff!")
```

```sortie
[0 2 4 6 8 10]
[5 4 3 2 1]
3
2
1
Liftoff!
```

> **Warning:** `5..1` is an empty list: the loop would not run even once, and Rythme
> warns you about it. To count down, write `reverse(1..5)`.

## Keeping a total

At the checkout, the total starts at 0, and each item is added to it. A loop does the
same: you give a first value to a name **before** the loop, then you add something to
it on every round.

```rythme
prices = [4 10 6]
total = 0

for p in prices do
  total += p
end

print("Total: {total} euros")
```

```sortie
Total: 20 euros
```

Line by line:

- `total = 0`: before the first item, there is nothing to pay;
- `total += p` is the short form of `total = total + p` (see
  [giving a new value to a name](premiers-pas.md#giving-a-new-value-to-a-name));
- `total` is 4 after the first round, 14 after the second, 20 after the third;
- `print` comes after the loop: it prints the total only once.

With an `if` inside the loop, you can also count only some of the elements:

```rythme
grades = [12 8 15 9]
passed = 0

for grade in grades do
  if grade >= 10 then passed += 1
end

print("{passed} grades of 10 or more")
```

```sortie
2 grades of 10 or more
```

> **Tip:** for a simple addition, Rythme has a ready-made function: `sum(prices)`
> gives 20 directly.

> **Tip:** `rythme steps file.ry` shows a loop round by round, with the new value of
> each name (see [following a program step by step](pas-a-pas.md)).

**Your turn:** with a loop, calculate the sum of the numbers from 1 to 10.

> **Solution**
>
> ```rythme
> total = 0
> for n in 1..10 do total += n
> print(total)
> ```
>
> ```sortie
> 55
> ```

## Repeating with while

`for` is right when you know what you are going through. Sometimes you don't know in
advance how many rounds it will take: you stir the sauce **while** it isn't ready.

`while condition do ... end` repeats its body as long as the condition is true. A video
is seen by one person, and the number of views doubles every day. In how many days will
it go past 1000 views?

```rythme
views = 1
days = 0

while views < 1000 do
  views *= 2
  days += 1
end

print("{days} days: {views} views")
```

```sortie
10 days: 1024 views
```

Line by line:

- before the loop, `views` is 1 and `days` is 0;
- `while views < 1000 do` asks the question before each round. If the answer is
  `true`, the body runs, then the question is asked again;
- `views *= 2` doubles the views, and `days += 1` counts one more day;
- when `views` is 1024, the condition is false: the loop stops, and the program goes
  on after `end`.

> **Warning:** something in the body must change what the condition reads. Otherwise it
> stays true forever and the loop never stops. To stop such a program, press Ctrl+C in
> the terminal.

**Your turn:** you have 20 euros and you save 15 euros every week. Print the number of
weeks it takes to have at least 100 euros.

> **Solution**
>
> ```rythme
> euros = 20
> weeks = 0
>
> while euros < 100 do
>   euros += 15
>   weeks += 1
> end
>
> print(weeks)
> ```
>
> ```sortie
> 6
> ```

## Stopping early: break and continue

You are looking for your keys: you look in one pocket, then in another, and you stop as
soon as you have them. `break` does the same: it leaves the loop **at once**.

```rythme
for pocket in ["empty" "keys" "coins"] do
  print("In this pocket: {pocket}")
  if pocket == "keys" then break
end

print("Done!")
```

```sortie
In this pocket: empty
In this pocket: keys
Done!
```

Line by line:

- on the first round, the condition is false: the loop goes on;
- on the second, `pocket` is `"keys"`: `break` leaves the loop;
- nobody looks in the third pocket, and the program goes on after `end`.

`continue` does not leave the loop: it skips the rest of the round and goes on with the
**next round**. Here, it leaves out the impossible grades:

```rythme
for grade in [12 -1 15] do
  if grade < 0 then continue
  print("Grade: {grade}")
end
```

```sortie
Grade: 12
Grade: 15
```

With `break`, a loop can start with `while true do`: the condition is always true, and it
is `break` that stops the loop, in the middle of a round.

> **Note:** `break` and `continue` act on the nearest loop around them. To leave two loops
> at once, put them in a function and use
> [`return`](fonctions.md#leaving-early-with-return).

**Your turn:** print the first number whose square (`n * n`) is greater than 200, then stop
the loop.

> **Solution**
>
> ```rythme
> for n in 1..100 do
>   if n * n > 200 then
>     print(n)
>     break
>   end
> end
> ```
>
> ```sortie
> 15
> ```

## Transforming each element with map

Sometimes you want to change a whole list at once: double every price, square every
number. It's like a machine where each object goes in on one side and comes out
transformed on the other.

`map(list function)` builds a **new** list, with the result of the function for each
element:

```rythme
numbers = [1 2 3 4 5]
squares = map(numbers fn(x) = x * x)
print(squares)
print(numbers)
```

```sortie
[1 4 9 16 25]
[1 2 3 4 5]
```

Line by line:

- `fn(x) = x * x` is a small function without a name: it receives `x` and gives back
  `x * x` (see [functions](fonctions.md#anonymous-functions));
- `map` calls it with 1, then 2, then 3... and stores the results in a new list, which
  gets the name `squares`;
- `numbers` has not changed.

You can also write `numbers |> map(fn(x) = x * x)`: `|>` gives what is on its left to the
function that follows. `filter` works the same way, but keeps only some of the elements:
`filter(numbers is_even)` gives `[2 4]`.

**Your turn:** from the list of prices `[5 12 20]`, calculate the list of doubled prices
with `map`, then print it.

> **Solution**
>
> ```rythme
> prices = [5 12 20]
> doubled = map(prices fn(p) = p * 2)
> print(doubled)
> ```
>
> ```sortie
> [10 24 40]
> ```

## Which tool to choose

First ask yourself: do I want to **do** something (print), or **calculate** a value (a
list, a total)?

| You want to | Write |
|-------------|-------|
| do something for each element | `for x in list do ... end` |
| get the position too | `for [i x] in enumerate(list) do ... end` |
| repeat 10 times | `for i in 1..10 do ... end` |
| repeat without knowing how many times | `while condition do ... end` |
| stop as soon as it is found | `if condition then break` in the loop |
| leave out an element | `if condition then continue` in the loop |
| calculate a new list | `map(list function)` |
| keep some of the elements | `filter(list function)` |
| add up a list | `sum(list)` |

> **Note:** a function can also repeat by calling itself. It is another tool, useful for
> some problems: it has its own page, [recursion](recursion.md).

## Common mistakes

### Forgetting do

```rythme norun
numbers = [1 2 3]
for n in numbers
  print(n)
end
```

```text
error[E001]: expected `do`, found the end of the line
 --> main.ry:2:17
  |
2 | for n in numbers
  |                 ^ expected `do` here
  |
  = help: a `for` loop is written:
        for x in list do
          print(x)
        end
  = more about this error: `rythme explain E001`
```

`do` separates the list from the body of the loop: `for n in numbers do`. It is the same
for `while`: `while n < 10 do`.

### Forgetting the first value of the total

```rythme norun
for price in [4 10 6] do
  total += price
end
print(total)
```

```text
error[E003]: `total` has no value yet
 --> main.ry:2:3
  |
2 |   total += price
  |   ^^^^^ used here
  |
  = help: give it a first value before this line, for example:
        total = 0
  = more about this error: `rythme explain E003`
```

On the first round, `total` has no value to add 4 to. Write `total = 0` **before** the
loop. Inside the loop, it would be another mistake: `total` would start again from 0 on
every round.

### A while loop that never stops

```rythme norun
n = 3
while n > 0 do
  print(n)
end
```

There is no error message: the program prints `3` forever, because `n` is always the
same. Stop it with Ctrl+C, then add `n -= 1` after the `print`.

### Expecting a list from a for loop

```rythme norun
squares = for x in 1..3 do x * x
print(squares)
```

```text
error[E024]: this line computes a value but does nothing with it
 --> main.ry:1:28
  |
1 | squares = for x in 1..3 do x * x
  |                            ^^^^^ this value is lost
  |
  = help: a `for` gives no list; `map` gives the list of the results:
        squares = map(1..3 fn(x) = x * x)
  = more about this error: `rythme explain E024`
```

`for` does something on every round, but it does not build a list: the result of `x * x`
is lost. To calculate a new list, use `map`: `squares = map(1..3 fn(x) = x * x)`.

## Test yourself

**Question 1:** how do you print the even numbers from 2 to 10, one per line?

> **Answer**
>
> For example `for n in step_by(2..10 2) do print(n)`, or
> `for n in filter(1..10 is_even) do print(n)`.

**Question 2:** what does `map(["a" "b"] fn(x) = x + "!")` give, and how is it different
from a `for` loop?

> **Answer**
>
> A new list, `["a!" "b!"]`. A `for` loop gives no list: it is for **doing** something
> (printing), `map` is for **calculating**.

**Question 3:** what does this program print?

```rythme
n = 10

while n > 0 do
  n -= 3
end

print(n)
```

> **Answer**
>
> `-2`. `n` is 10, then 7, 4, 1 and -2. At that point, `n > 0` is false: the loop stops,
> and `print` displays the last value.

## Summary

- `for x in list do ... end` repeats an action for each element; on a single line, there
  is no `end`.
- `for [i x] in enumerate(list) do` also gives the position, starting from 0.
- `1..10` is the list of the numbers from 1 to 10; `step_by` counts in steps, `reverse`
  counts backwards.
- For a total: `total = 0` before the loop, `total += x` inside it.
- `while condition do ... end` repeats as long as the condition is true; the body must
  end up making it false.
- `break` leaves the loop at once; `continue` goes on with the next round.
- To calculate a new list, `map` is shorter than a loop.

Next: [functions](fonctions.md).
