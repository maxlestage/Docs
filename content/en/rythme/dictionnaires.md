# Dictionaries and sets

This page looks more closely at two collections: the dictionary, which finds a value by its key, and the set, which keeps each value only once.

> **Goals:**
>
> - you will know how to create a dictionary and read, add or remove a key;
> - you will know how to go through a dictionary, its keys and its values;
> - you will know how to count words with a dictionary;
> - you will know how to create a set and combine two sets;
> - you will know how to choose between a record, a dictionary and a set.

## Creating a dictionary

A list stores its values by number: the first, the second... Often, you would rather
find a value by a **name**: the price of a fruit, the age of a person. That is the job
of the dictionary.

A [dictionary](../debuter/glossaire.md#dictionary) links a **value** to
each **key**. It's like a phone book: you look up a name (the key), you
find a number (the value).

Rythme has no special syntax for dictionaries: you call the `dict`
function with a list of `[key value]` pairs:

```rythme
capitals = dict([["France" "Paris"] ["Italy" "Rome"] ["Japan" "Tokyo"]])
print(capitals)
print(len(capitals))
```

```sortie
dict("France" => "Paris" "Italy" => "Rome" "Japan" => "Tokyo")
3
```

Line by line:

- `dict(...)` receives a list of three pairs. In each pair, the first element is the
  key (the country), the second is the value (the capital);
- the resulting dictionary is stored under the name `capitals`;
- `print(capitals)` displays it in full;
- `len(capitals)` counts its pairs: there are 3.

The display puts an arrow `=>` between each key and its value. This form is
only used for display: in your code, always write
`dict([[key value] ...])`.

`dict()` is the empty dictionary. When a key appears twice, the last value
wins:

```rythme
print(dict() dict([[1 "one"] [2 "two"] [1 "ONE"]]))
```

```sortie
dict() dict(1 => "ONE" 2 => "two")
```

## All kinds of keys

> **Note:** this part can wait. Read it once the basics feel solid.

Keys are not always texts. They can be numbers,
[symbols](../debuter/glossaire.md#symbol), and even lists. Here, a cell of
a grid is identified by its coordinates `[x y]`:

```rythme
grid = dict([[[0 0] "start"] [[2 1] "finish"]])
print(grid[[2 1]])
stock = dict([[:apple 3] [:pear 0]])
print(stock[:apple])
```

```sortie
finish
3
```

Only functions cannot be keys.

> **Note:** a dictionary is always sorted by its keys (alphabetical order
> for texts), whatever the order in which you built it.

## Reading a value

A dictionary is mostly used to find a value from its key, the way you look up a word
in a real dictionary. But what should happen if the word is not there?

There are two ways to read, as with lists:

- `dict[key]` gives the value, and stops the program if the key is missing;
- `get(dict key)` gives an `Option`: `Some(value)` or `None`.

`contains(dict key)` tells whether the key exists:

```rythme
capitals = dict([["France" "Paris"] ["Japan" "Tokyo"]])
print(capitals["Japan"])
print(get(capitals "Japan") get(capitals "Chile"))
print(contains(capitals "France") contains(capitals "Chile"))
print(unwrap_or(get(capitals "Chile") "unknown"))
```

```sortie
Tokyo
Some("Tokyo") None
true false
unknown
```

Line by line:

- `capitals["Japan"]` directly gives the value of the key `"Japan"`: `Tokyo`;
- `get` gives `Some("Tokyo")` for Japan, and `None` ("nothing") for Chile, which is not
  in the dictionary;
- `contains` answers `true` for France and `false` for Chile;
- `unwrap_or` opens the option: it gives the value if there is one,
  and otherwise the fallback text `"unknown"`.

Use `[...]` when you are sure the key exists, and `get` otherwise. Options
are explained in [handling errors](erreurs.md).

**Your turn:** write a program that creates a dictionary `ages` where Ada is 36 and
Alan is 41. Print Ada's age, then Grace's age, or 0 if she is not in it.

> **Solution**
>
> ```rythme
> ages = dict([["Ada" 36] ["Alan" 41]])
> print(ages["Ada"])
> print(unwrap_or(get(ages "Grace") 0))
> ```
>
> ```sortie
> 36
> 0
> ```

## Adding and removing a key

Data moves: a new country arrives, another one disappears, a value was wrong. So you
need to be able to add, remove or fix a key.

`put` and `remove` do not change the dictionary they receive. They build a **new**
one:

```rythme
capitals = dict([["France" "Paris"] ["Italy" "Rome"]])
more = put(capitals "Chile" "Santiago")
fewer = remove(capitals "Italy")
fixed = put(capitals "France" "PARIS")
print(more)
print(fewer)
print(fixed)
print(capitals)
```

```sortie
dict("Chile" => "Santiago" "France" => "Paris" "Italy" => "Rome")
dict("France" => "Paris")
dict("France" => "PARIS" "Italy" => "Rome")
dict("France" => "Paris" "Italy" => "Rome")
```

Line by line:

- `more` is a copy of `capitals` with one more key: Chile;
- `fewer` is a copy without Italy;
- `fixed` is a copy where France has a new value, `"PARIS"`;
- the last `print` proves it: `capitals` still holds the same two pairs.

`put` adds the key, or replaces its value if it already exists. The
original `capitals` dictionary has not moved.

Often, you only want to keep the up-to-date version. Write the key between square
brackets, then `=`:

```rythme
stock = dict([["apple" 2]])
stock["pear"] = 3
stock["apple"] += 1
print(stock)
stock = remove(stock "apple")
print(stock)
```

```sortie
dict("apple" => 3 "pear" => 3)
dict("pear" => 3)
```

- `stock["pear"] = 3` adds the key, or replaces its value if it already exists;
- `stock["apple"] += 1` adds 1 to the value; the key must already exist;
- to remove a key, give the name `stock` to the result of `remove`.

`stock["pear"] = 3` means `stock = put(stock "pear" 3)`: the **name** `stock` receives a
new dictionary. Another name that had the old one does not change.

**Your turn:** start from `basket = dict([["apple" 2]])`. Create a new dictionary
`full` with 3 pears added, then print `full` and `basket`.

> **Solution**
>
> ```rythme
> basket = dict([["apple" 2]])
> full = put(basket "pear" 3)
> print(full)
> print(basket)
> ```
>
> ```sortie
> dict("apple" => 2 "pear" => 3)
> dict("apple" => 2)
> ```

## Keys, values and pairs

Sometimes you only want part of the dictionary: the list of countries, or the list
of capitals, for example to sort them or count them.

```rythme
capitals = dict([["France" "Paris"] ["Italy" "Rome"]])
print(keys(capitals))
print(values(capitals))
print(entries(capitals))
```

```sortie
["France" "Italy"]
["Paris" "Rome"]
[["France" "Paris"] ["Italy" "Rome"]]
```

| Function | What it gives |
|----------|---------------|
| `keys(d)` | the list of keys |
| `values(d)` | the list of values |
| `entries(d)` | the list of `[key value]` pairs |

These three functions give **lists**: you can then use `map`, `sort`,
`filter` and all the list functions.

## Going through a dictionary

To display or handle every pair, one by one, you won't write one line per key: you
ask Rythme to visit each of them.

This is the job of a `for` loop (see [loops](boucles.md)). With a dictionary, you write
**two** names after `for`: one for the key, one for the value. The pairs come in key
order.

```rythme
capitals = dict([["France" "Paris"] ["Japan" "Tokyo"]])

for country city in capitals do
  print("The capital of {country} is {city}.")
end
```

```sortie
The capital of France is Paris.
The capital of Japan is Tokyo.
```

Line by line:

- `for` takes the first pair: `country` is `"France"` and `city` is `"Paris"`. The
  `print` shows the first sentence;
- then it moves to the next pair, Japan, and starts again;
- `end` closes the loop: what is written after it is done only once.

When there is only one thing to do, it can fit on the same line, without `end`:
`for country city in capitals do print(country city)`.

`filter` keeps the chosen pairs, and `map_values` transforms each value:

```rythme
prices = dict([["apple" 3] ["pear" 5] ["fig" 9]])
print(filter(prices fn(fruit p) = p < 6))
print(map_values(prices fn(p) = p * 2))
```

```sortie
dict("apple" => 3 "pear" => 5)
dict("apple" => 6 "fig" => 18 "pear" => 10)
```

**Your turn:** with `prices = dict([["apple" 3] ["pear" 5]])`, print one line per
fruit, in the form "apple costs 3 €".

> **Solution**
>
> ```rythme
> prices = dict([["apple" 3] ["pear" 5]])
>
> for fruit p in prices do
>   print("{fruit} costs {p} €")
> end
> ```
>
> ```sortie
> apple costs 3 €
> pear costs 5 €
> ```
>
> The lines come in alphabetical order: the dictionary is sorted by its keys.

## Counting words

This is the most classic use of a dictionary: each word is a key, and its
value is the number of times you have seen it.

The idea: you start from an empty dictionary, and for each word, you add 1
to its counter (0 if it doesn't exist yet). A `for` loop goes through the words:

```rythme
sentence = "the cat and the dog and the cat"
counts = dict()

for word in split(sentence) do
  already = unwrap_or(get(counts word) 0)
  counts[word] = already + 1
end

print(counts)
print(counts["the"])
```

```sortie
dict("and" => 2 "cat" => 2 "dog" => 1 "the" => 3)
3
```

Line by line:

- `counts` starts empty: no word has been seen yet;
- `split(sentence)` cuts the sentence into a list of words: `["the" "cat" "and" ...]`;
- for each word, `already` receives its counter, or 0 if it is missing;
- `counts[word] = already + 1` stores the counter, 1 higher, under this word;
- after the last word, `counts` holds the result: "the" was seen 3 times.

Rythme also has a ready-made function for this: `tally` counts how many times each
value is in a list, and gives the dictionary.

```rythme
print(tally(split("the cat and the dog and the cat")))
```

```sortie
dict("and" => 2 "cat" => 2 "dog" => 1 "the" => 3)
```

To find the most frequent words, you go through the list of pairs:

```rythme
counts = dict([["and" 2] ["cat" 2] ["dog" 1] ["the" 3]])
podium = entries(counts) |> sort_by_desc(fn(pair) = pair[1]) |> take(2)
print(podium)
```

```sortie
[["the" 3] ["and" 2]]
```

A pair is a list of two elements: `pair[0]` is the word, `pair[1]` its number.
`sort_by_desc` sorts by this number, from the largest to the smallest, and `take(2)`
keeps the first two pairs.

## Creating a set

A **set** (`set`) holds values **without duplicates**, like a stamp album
where each stamp appears only once. You build it with `set` and a list:

```rythme
colors = set(["red" "green" "red" "blue"])
print(colors len(colors))
print(set(chars("banana")))
print(set() is_empty(set()))
```

```sortie
set("blue" "green" "red") 3
set("a" "b" "n")
set() true
```

Line by line:

- the list holds `"red"` twice, but the set keeps it only once: 3 colors remain;
- `chars("banana")` gives the letters one by one; `set` keeps only the different
  letters;
- `set()` is the empty set, and `is_empty` confirms that it holds nothing.

Like a dictionary, a set is sorted by its values.

## Adding, removing, searching

A set often works like a guest list: you add someone, you remove someone else, and
above all you check whether a person is on the list.

The names are the same as for lists and dictionaries:

```rythme
friends = set(["Ada" "Alan" "Grace"])
print(push(friends "Linus"))
print(remove(friends "Ada"))
print(contains(friends "Ada") contains(friends "Linus"))
print(values(friends))
```

```sortie
set("Ada" "Alan" "Grace" "Linus")
set("Alan" "Grace")
true false
["Ada" "Alan" "Grace"]
```

- `push(s x)` gives the set with `x` added;
- `remove(s x)` gives the set without `x`;
- `contains(s x)` tells whether `x` is in it;
- `values(s)` gives its elements as a list.

Searching in a set is very fast, even with millions of elements.

## Combining two sets

Comparing two groups is a common question: who is in both? who is missing from one?
Sets answer these questions in one line.

Think of two overlapping circles: Ada's friends and Linus's friends.

```rythme
a = set(["Alan" "Grace" "Tim"])
b = set(["Alan" "Linus" "Tim"])
print(union(a b))
print(intersection(a b))
print(difference(a b))
print(is_subset(set(["Alan"]) a))
```

```sortie
set("Alan" "Grace" "Linus" "Tim")
set("Alan" "Tim")
set("Grace")
true
```

| Function | What it gives | With the circles |
|----------|---------------|------------------|
| `union(a b)` | what is in `a` **or** in `b` | both whole circles |
| `intersection(a b)` | what is in `a` **and** in `b` | the shared part |
| `difference(a b)` | what is in `a` but **not** in `b` | `a` without the shared part |
| `is_subset(a b)` | `true` if all of `a` is in `b` | `a` is inside `b` |

`union` also works with two dictionaries: for a key present on both sides,
the value of the second one wins.

**Your turn:** Ada, Léa and Tom came on Monday; Léa and Sam came on Tuesday. Print
the students who came on both days, then those who came only on Monday.

> **Solution**
>
> ```rythme
> monday = set(["Ada" "Léa" "Tom"])
> tuesday = set(["Léa" "Sam"])
> print(intersection(monday tuesday))
> print(difference(monday tuesday))
> ```
>
> ```sortie
> set("Léa")
> set("Ada" "Tom")
> ```

## Record, dictionary or set?

All three look alike. One simple question helps you choose: **do you know
the names in advance?**

| Collection | When to choose it | Example |
|------------|-------------------|---------|
| [record](../debuter/glossaire.md#record) | a form whose fields are known when you write the program | `{name: "Ada" age: 36}` |
| dictionary | keys that come with the data: words, first names, coordinates | `dict([["Ada" 36] ["Alan" 41]])` |
| set | only knowing **whether** a value is present, without duplicates | `set(["Ada" "Alan"])` |

A student always has a `name` and a `grade`: that's a record. The words of a
book are not known in advance: to count them, use a dictionary. To know
which words you have already seen, a set is enough.

## Common mistakes

### Reading a key that doesn't exist

```rythme norun
stock = dict([["apple" 3] ["pear" 0]])
print(stock["kiwi"])
```

```text
error[E010]: this dict has no key "kiwi"
 --> main.ry:2:13
  |
2 | print(stock["kiwi"])
  |             ^^^^^^
  |
  = help: use `get(dict key)` to receive an Option instead, or `contains(dict key)` to check first
  = more about this error: `rythme explain E010`
```

If the key can be missing, write `get(stock "kiwi")`, or
`unwrap_or(get(stock "kiwi") 0)` to get 0 by default.

### Forgetting the brackets around the pairs

```rythme norun
ages = dict(["Ada" 36])
```

```text
error[E023]: `dict` needs a list of [key value] pairs, but it contains Text "Ada"
 --> main.ry:1:8
  |
1 | ages = dict(["Ada" 36])
  |        ^^^^^^^^^^^^^^^^
  |
  = help: each pair is a list of two elements, like `dict([["Ada" 36] ["Alan" 41]])`
  = more about this error: `rythme explain E023`
```

You need a list **of pairs**: `dict([["Ada" 36]])`, with two sets of
brackets.

### Looking for an add function

```rythme norun
seen = set([1 2])
print(add(seen 3))
```

```text
error[E003]: unknown name `add`
 --> main.ry:2:7
  |
2 | print(add(seen 3))
  |       ^^^ not defined
  |
  = help: in Rythme, this is called `push`
  = more about this error: `rythme explain E003`
```

For a set as for a list, you "add" with `push`.

### Thinking that put changes the dictionary

```rythme norun
stock = dict([["apple" 3]])
put(stock "kiwi" 5)
print(stock)
```

```text
warning[W008]: the result of `put` is lost
 --> main.ry:2:1
  |
2 | put(stock "kiwi" 5)
  | ^^^^^^^^^^^^^^^^^^^ this value is lost
  |
  = help: `put(record name value)` gives a new value, and changes nothing: `stock` stays as it is.
      To change `stock`, give it the new value:
        stock = put(stock "kiwi" 5)
```

The kiwi doesn't appear. Write `stock["kiwi"] = 5`, or give the name `stock` to the
result: `stock = put(stock "kiwi" 5)`.

## Test yourself

**Question 1:** with `d = dict([["a" 1] ["b" 2]])`, what are
`get(d "b")`, `get(d "z")` and `keys(d)`?

> **Answer**
>
> `Some(2)`, `None` and `["a" "b"]`.

**Question 2:** what does `print(len(set([1 2 2 3 3 3])))` print?

> **Answer**
>
> `3`: a set keeps each value only once, so it contains 1, 2 and 3.

**Question 3:** which students take both the piano class and the dance
class?

```rythme
piano = set(["Ada" "Léa" "Tom"])
dance = set(["Léa" "Sam" "Tom"])
```

> **Answer**
>
> `intersection(piano dance)`, which is `set("Léa" "Tom")`.

## Summary

- `dict([[key value] ...])` creates a dictionary; keys can be texts,
  numbers, symbols, lists...
- `d[key]` reads a value that is sure to exist, `get(d key)` one that may
  be missing, `contains(d key)` checks.
- `d[key] = value` adds a key or replaces its value. `put` and `remove` give a new
  dictionary, to store under a name: `d = remove(d key)`.
- `keys`, `values` and `entries` give lists.
- `for key value in d do ... end` goes through all the pairs.
- `set(list)` creates a set without duplicates; `push`, `remove`,
  `contains`, `union`, `intersection` and `difference` work with it.
- Fields known in advance: record; keys that come from the data:
  dictionary; just presence: set.

Next: [following a program step by step](pas-a-pas.md).
