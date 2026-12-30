# Cheat sheet

All of Rythme at a glance: the syntax, the most useful functions, the commands, and a table for those who come from Ruby.

## Values and names

| Write | To |
|-------|----|
| `name = value` | give a name to a value |
| `name = other` | give the name a new value |
| `n += 1`, `-=`, `*=`, `/=` | compute the new value from the old one |
| `42`, `3.14`, `"text"`, `true` | Int, Float, Text, Bool |
| `"Hello {name}"` | put a value inside a text |
| `# ...`, `## ...` | comment, documentation comment |
| `:ok` | a symbol |
| `()` | the empty value |

```rythme
name = "Ada"
age = 36
print("{name} is {age} years old" type_of(age))
age += 1
print("soon " + age)
```

```sortie
Ada is 36 years old Int
soon 37
```

See [first steps](premiers-pas.md).

## Arithmetic and comparisons

| Operators | Meaning |
|-----------|---------|
| `+ - * /` | arithmetic (`/` always gives a Float) |
| `//`, `%`, `**` | whole division, remainder, power |
| `"age: " + 36` | `"age: 36"`: with a text, `+` glues |
| `== != < <= > >=` | comparisons |
| `and`, `or`, `not` | logic |
| `a..b` | list of the whole numbers from a to b |
| `x \|> f(a)` | `f(x a)` |

## Conditions

| Write | To |
|-------|----|
| `if c then a else b` | choose a value (the `else` is required) |
| `if c then print(x)` | do something, or nothing |
| `if c then` ... `else if d then` ... `else` ... `end` | several lines per case, a single `end` |
| `match x` ... `end` | choose by the shape of a value |

```rythme
n = 7
print(if n % 2 == 0 then "even" else "odd")
if not n > 10 then print("small")

if n > 100 then
  print("large")
else if n > 5 then
  print("medium")
else
  print("tiny")
end

print(match n
  0 -> "zero"
  1..9 -> "one digit"
  _ -> "big"
end)
```

```sortie
odd
small
medium
one digit
```

See [conditions](conditions-boucles.md).

## Loops

| Write | To |
|-------|----|
| `for x in xs do` ... `end` | do something for each element |
| `for x in xs do print(x)` | the same loop on one line, without `end` |
| `for i in 1..10 do` ... `end` | count from 1 to 10 |
| `for [i x] in enumerate(xs) do` ... `end` | with the position, starting from 0 |
| `for key value in d do` ... `end` | the pairs of a dictionary |
| `while c do` ... `end` | repeat while `c` is true |
| `if c then break` | leave the loop at once |
| `if c then continue` | go on with the next round |

```rythme
for [i name] in enumerate(["Ada" "Bob"]) do
  print("{i}: {name}")
end

total = 0
for x in 1..4 do total += x
print(total)

for x in [3 -1 8 0 5] do
  if x < 0 then continue
  if x == 0 then break
  print(x)
end

n = 3

while n > 0 do
  print("again {n}")
  n -= 1
end
```

```sortie
0: Ada
1: Bob
10
3
8
again 3
again 2
again 1
```

`break` and `continue` act on the nearest loop; in a function, `return` leaves all the
loops at once.

See [loops](boucles.md).

## Functions

```rythme
fn double(x) = x * 2

fn introduce(name)
  message = "I am {name}"
  message + "."
end

fn greet(name greeting = "Hello") = "{greeting} {name}"

fn fact(0) = 1
fn fact(n) = n * fact(n - 1)

fn first_even(xs)
  for x in xs do
    if is_even(x) then return x
  end
  0
end

fn sign(n) if n < 0 = "negative"
fn sign(_) = "positive or zero"

triple = fn(x) = x * 3
print(double(4) introduce("Ada") fact(5) sign(-2) triple(2))
print(first_even([3 8 5]))
print(greet("Ada") greet("Ada" "Hi"))
```

```sortie
8 I am Ada. 120 negative 6
8
Hello Ada Hi Ada
```

The last line of a function is its result; `return x` is for leaving it
earlier. `greeting = "Hello"` is a default value: you can leave out this argument.

See [functions](fonctions.md).

## Text

| Function | Example | Result |
|----------|---------|--------|
| `len`, `upper`, `lower` | `upper("café")` | `"CAFÉ"` |
| `capitalize`, `trim` | `trim("  ok ")` | `"ok"` |
| `split`, `join` | `split("a,b" ",")` | `["a" "b"]` |
| `contains`, `starts_with` | `contains("hello" "ell")` | `true` |
| `replace` | `replace("a-b" "-" "+")` | `"a+b"` |
| `chars`, `lines` | `chars("ab")` | `["a" "b"]` |
| `repeat`, `pad_left` | `pad_left("7" 3 "0")` | `"007"` |
| `parse_int`, `parse_float` | `parse_int("42")` | `Ok(42)` |
| `format_number` | `format_number(1234.5 1 "en")` | `"1,234.5"` |
| `matches`, `find_all`, `replace_all` | `find_all("a1b22" "\\d+")` | `["1" "22"]` |

```rythme
titles = "the cat sleeps" |> split |> map(capitalize)
print(join(titles " ") len(titles) parse_int("x") |> unwrap_or(0))
```

```sortie
The Cat Sleeps 3 0
```

See [working with text](texte.md).

## Collections

| Write | Gives |
|-------|-------|
| `[1 2 3]`, `xs[0]`, `xs[-1]` | a list, its first element, its last one |
| `[..xs 4]`, `xs + [4]`, `push(xs 4)` | a new list with 4 added |
| `{name: "Ada" age: 36}`, `r.name` | a record, a field |
| `{..r age: 37}` | a copy with one field changed |
| `dict([["a" 1]])`, `d["a"]` | a dictionary, the value of a key |
| `put(d "b" 2)`, `remove(d "a")` | a new dictionary |
| `set([1 2 2])` | a set, shown as `set(1 2)` |

| Write | To |
|-------|----|
| `xs[0] = 9`, `xs[-1] += 1` | change an element |
| `r.age = 37`, `r.age += 1` | change a field, or add one |
| `d["b"] = 2` | change the value of a key, or add a key |
| `game.player.score += 1` | change a deeper part |
| `xs += [4]`, `xs = push(xs 4)` | add an element at the end |

Each time, it is the **name** that receives a new value: another name that had the same
value does not change.

```rythme
xs = [1 2 3]
before = xs
xs[0] = 9
r = {name: "Ada" age: 36}
r.age += 1
print(xs before r)
```

```sortie
[9 2 3] [1 2 3] {name: "Ada" age: 37}
```

See [lists, records and dictionaries](collections.md).

## List functions

| Function | Example | Result |
|----------|---------|--------|
| `map` | `map([1 2] fn(x) = x * 10)` | `[10 20]` |
| `filter`, `reject` | `filter(1..6 is_even)` | `[2 4 6]` |
| `fold` | `fold([1 2 3] 0 fn(a x) = a + x)` | `6` |
| `enumerate` | `enumerate(["a" "b"])` | `[[0 "a"] [1 "b"]]` |
| `sum`, `len`, `max`, `min` | `sum([1 2 3])` | `6` |
| `sort`, `reverse`, `unique` | `sort([3 1 2])` | `[1 2 3]` |
| `sort_by`, `max_by` | `sort_by(["ccc" "a"] len)` | `["a" "ccc"]` |
| `first`, `find`, `get` | `first([])` | `None` |
| `take`, `drop` | `take([1 2 3] 2)` | `[1 2]` |
| `join`, `split` | `join(["a" "b"] "-")` | `"a-b"` |

## Functional style

```rythme
total = [1 2 3 4 5 6]
  |> filter(is_even)
  |> map(fn(x) = x * x)
  |> sum

same = [1 2 3 4 5 6]
  .filter(is_even)
  .map(fn(x) = x * x)
  .sum

print(total same)
```

```sortie
56 56
```

`xs.map(f)`, `xs |> map(f)` and `map(xs f)` do the same thing.

See [thinking functionally](fonctionnel.md).

## Types and match

```rythme
type Shape = Circle(radius) | Square(side)

fn area(shape) = match shape
  Circle(r) -> round(pi * r * r 2)
  Square(s) -> s * s
end

fn describe([]) = "empty"
fn describe([x ..others]) = "{x} then {len(others)} more"

print(area(Circle(1)) area(Square(3)) describe([7 8 9]))
```

```sortie
3.14 9 7 then 2 more
```

See [your own types and match](types.md).

## Errors

| Write | Meaning |
|-------|---------|
| `Some(x)`, `None` | a value that is there, missing (Option) |
| `Ok(x)`, `Err(e)` | a success, a failure (Result) |
| `value?` | go on with `x`, or give back `None` / `Err` |
| `unwrap_or(x default)` | the value, or a default value |
| `rythme explain E005` | explain an error code |

```rythme
fn add_texts(a b)
  x = parse_int(a)?
  y = parse_int(b)?
  Ok(x + y)
end

print(add_texts("2" "3") add_texts("2" "three") |> is_err)
print(first([]) |> unwrap_or(0))
```

```sortie
Ok(5) true
0
```

See [handling errors](erreurs.md).

## Keyboard and files

| Write | Gives |
|-------|-------|
| `input("Name? ")` | the line typed on the keyboard (a text) |
| `args()` | the words after the file name |
| `write_file(path content)` | `Ok(())`: replaces the content |
| `append_file(path content)` | `Ok(())`: adds at the end |
| `read_file(path)` | `Ok(content)` or `Err(message)` |
| `file_exists(path)` | `true` or `false` |
| `copy_file(from to)`, `move_file(from to)` | copy, move or rename (a Result) |
| `find_files(folder "*.txt")` | the files of the folder and of the folders inside it (a Result) |
| `read_bytes(path)`, `write_bytes(path bytes)` | a file that is not a text |
| `temp_folder()`, `current_folder()` | a temporary folder, the starting folder (a Result) |
| `to_json(value)`, `parse_json(content)` | JSON, and back (a Result) |
| `await_all(tasks)` | wait for several tasks of an `async fn` |
| `await_for(task seconds)` | wait at most this long: `Ok(...)` or `Err(message)` |
| `await_first(tasks)` | the first answer; the other tasks stop |
| `channel()` | a channel: values go from a task to another |
| `send(channel value)`, `close(channel)` | put a value in it; say that it is over |
| `for x in channel` | take the values one after the other |

```rythme
write_file("shopping.txt" "bread\nmilk")
append_file("shopping.txt" "\neggs")
content = read_file("shopping.txt") |> unwrap_or("")
print(lines(content) file_exists("shopping.txt"))
```

```sortie
["bread" "milk" "eggs"] true
```

See [reading and writing: keyboard and files](fichiers.md).

## Modules

| Write | To |
|-------|----|
| `use geometry` | use the file `geometry.ry` (without `.ry`) |
| `geometry.square_area(4)` | a name from the module, after the module's name |
| `use shapes/circle` | the file `shapes/circle.ry`, used as `circle` |
| `use shapes/circle as disc` | the same, under the name `disc` |
| `use ../tools/calculations` | `..` goes up one folder |
| `fn _helper(x) = ...` | a private name: invisible from other files |
| `run("git log -3")` | start another program: `Ok(what it wrote)` or `Err(message)` |
| `ask("mean.py" [2 4 6])` | send a value to a program, and read its answer |

```rythme norun
use geometry  # at the top of the file, outside any function
print(geometry.square_area(4))
```

See [modules](modules.md).

## Tests

| Write | To |
|-------|----|
| `test "name" = assert_eq(actual expected)` | a test on one line |
| `test "name"` ... `end` | a test on several lines |
| `assert(condition message)` | check that a condition is true |
| `rythme test f.ry` | run the tests (`rythme run` skips them) |
| `rythme test f.ry --filter word` | only the tests whose name contains `word` |
| `rythme test f.ry --watch` | run again after each change |
| `rythme test .` | the tests of all the files in the folder |
| `requires n > 0` | what the function needs, checked at every call |
| `ensures result >= 0` | what it guarantees |
| `rythme verify f.ry` | say which promises are proved, without running |
| `rythme profile f.ry` | say where the program spends its time |
| `rythme bench a.ry b.ry` | say which one is faster |
| `rythme build f.ry` | make a program to give away, which runs without Rythme |
| `rythme build --native f.ry` | the same in machine code, faster to calculate |
| `rythme build --for wasm f.ry` | one file for every system (WebAssembly) |

```rythme
fn square(x) = x * x

test "square of 3" = assert_eq(square(3) 9)

test "several checks"
  assert(square(-2) > 0 "a square is positive")
  assert_eq(parse_int("12")? 12)
end

print(square(12))
```

```sortie
144
```

A test fails if it stops on an error, or if it ends with `false`,
`Err(...)` or `None`. See [testing your code](tests.md), then
[organizing a project](projet.md).

## Commands

| Command | What it does |
|---------|--------------|
| `rythme` | the interactive mode |
| `rythme run f.ry` | run a program |
| `rythme run --watch f.ry` | run it again after each change |
| `rythme check f.ry` | check without running |
| `rythme test f.ry` | run the tests |
| `rythme fix f.ry` | apply the safe fixes |
| `rythme fmt f.ry` | format the code |
| `rythme doc f.ry` | write the documentation |
| `rythme new name` | create a project |
| `rythme help topic` | the help (`rythme help builtins`: all the functions) |
| `rythme explain E005` | explain an error |
| `rythme learn` | the guided tour |
| `rythme exercise` | the exercises checked automatically |

## If you come from Ruby

| Ruby | Rythme |
|------|--------|
| `def double(x) x * 2 end` | `fn double(x) = x * 2` |
| `puts "Hi #{name}"` | `print("Hi {name}")` |
| `x += 1` | the same |
| `puts x if x > 0` | `if x > 0 then print(x)` |
| `unless c` | `if not c then ...` |
| `elsif` | `else if` |
| `case x when 1 then ... end` | `match x` then `1 -> ...`, closed by `end` |
| `xs.each do \|x\| ... end` | `for x in xs do ... end` |
| `xs.each_with_index { \|x, i\| ... }` | `for [i x] in enumerate(xs) do ... end` |
| `while c do ... end` | the same |
| `break`, `next` | `break`, `continue` |
| `def f(x, n = 2)` | `fn f(x n = 2) = ...` |
| `xs.map { \|x\| x * 2 }` | `xs.map(fn(x) = x * 2)` |
| `xs.select(&:even?)` | `xs.filter(is_even)` |
| `xs << 4` | `xs = push(xs 4)` |
| `xs[0] = 9`, `p.x = 3` | the same, for this name only |
| `return x` | the same, or just `x` on the last line |
| `nil` | `None` (and `Some(x)` for a value) |
| `raise` / `rescue` | `Err(e)` / `match` or `?` |
| `class Point` | `{x: 1 y: 2}` or `type Point = Point(x y)` |
| `{ada: 36}` (a hash) | `dict([[:ada 36]])` or `{ada: 36}` (a record) |
| `[1, 2, 3]` | `[1 2 3]` (commas are optional) |
| `gets` | `input("question ")` |
| `File.read("f.txt")` | `read_file("f.txt")` (a Result) |
| `` `git log` `` | `run("git log")` (a Result) |
| `"42".to_i` | `parse_int("42")` (a Result: the text may not be a number) |

`rythme help ruby` explains what stays the same and what changes. See also
[the Ruby cheat sheet](../ruby/aide-memoire.md) and
[the Rust one](../rust/aide-memoire.md).

> **Remember:** `=` gives a new value to one name, without changing the other names,
> the last line of a function is its result, and `rythme help` is always there.
