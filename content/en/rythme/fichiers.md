# Reading and writing: keyboard and files

This page shows how a Rythme program receives information (the keyboard, the command line) and how it keeps its results in files: text, lines, CSV and JSON.

> **Goals:**
>
> - you will know how to read a line typed on the keyboard, and turn it into a number;
> - you will know how to read the words given on the command line;
> - you will know how to write, extend and read a text file, handling failures;
> - you will know how to copy, move and find files;
> - you will know how to process a file line by line, and read a small CSV file;
> - you will know how to keep data in JSON.

## Reading from the keyboard with input

`input(question)` shows the question, waits for the user to type a
line and press Enter, then gives back what they typed, as text:

```rythme norun
name = input("What is your name? ")
print("Hello, {name}!")
```

In the terminal, this gives:

```text
What is your name? Ada
Hello, Ada!
```

What `input` gives is always **text**. For a number, read it
with `parse_int`, which gives a `Result` (see
[working with text](texte.md)):

```rythme norun
entry = input("Your age? ")

match parse_int(entry)
  Ok(age) -> print("In ten years, you will be {age + 10}.")
  Err(_) -> print("That is not a number.")
end
```

```text
Your age? 30
In ten years, you will be 40.
```

> **Note:** the examples with `input` are not run on this site: they
> wait for someone at the keyboard. Try them at home with `rythme run`.

## The words of the command line with args

The words written after the file name, in the terminal, arrive in the
list `args()`:

```sh
rythme run greet.ry Ada Alan
```

Here is `greet.ry`. It also handles the case where no word is given:

```rythme
fn greet([]) = print("Give at least one name after the file name.")
fn greet(names) = for name in names do
  print("Hello, {name}!")
end

greet(args())
```

Run without any word, it prints:

```sortie
Give at least one name after the file name.
```

And with `Ada Alan`:

```text
Hello, Ada!
Hello, Alan!
```

## Writing a file with write_file

A **file** is a text stored on the computer's disk: it stays
there when the program stops. The program finds it by its
**path**: its name and, if needed, the folders it is in
(`notes.txt`, `data/notes.txt`).

`write_file(path content)` creates the file, or replaces all its content.
Writing can fail (a folder that does not exist, no permission to write...),
so the answer is a `Result`: `Ok(())` if all goes well.

```rythme
result = write_file("shopping.txt" "bread\nmilk\neggs")
print(result)
```

```sortie
Ok(())
```

The file `shopping.txt` is created in the folder where you run the
program. `\n` starts a new line: the file has three lines.

> **Warning:** `write_file` replaces **all** the content, without asking.
> It's like rewriting a page as a clean copy: the old version is lost.

If nobody looks at the answer and the writing fails, the program goes on without saying
anything: Rythme can then warn you (W008). The simplest way is to write
`unwrap(write_file("shopping.txt" "bread"))`: if it fails, the program stops and says
why.

## Reading a file with read_file

`read_file(path)` gives the whole content of the file, in a `Result`:
`Ok(content)`, or `Err(message)` if the file does not exist.

```rythme
write_file("shopping.txt" "bread\nmilk\neggs")

print(read_file("shopping.txt"))
print(read_file("forgotten.txt"))
```

```sortie
Ok("bread\nmilk\neggs")
Err("file not found: forgotten.txt")
```

You handle both cases with `match`:

```rythme
write_file("shopping.txt" "bread\nmilk\neggs")

match read_file("shopping.txt")
  Ok(content) -> print(content)
  Err(e) -> print("Problem: {e}")
end
```

```sortie
bread
milk
eggs
```

## Passing the error on with ?

In a function, `?` saves you a `match` at each step: if reading
fails, the function stops and returns the error (see
[handling errors](erreurs.md#the-operator-to-pass-the-error-on)).

```rythme
fn line_count(path)
  content = read_file(path)?
  Ok(len(lines(content)))
end

write_file("shopping.txt" "bread\nmilk\neggs")
print(line_count("shopping.txt"))
print(line_count("forgotten.txt"))
```

```sortie
Ok(3)
Err("file not found: forgotten.txt")
```

> **Warning:** `?` only works inside a function. At the top level of the
> program, use `match` or `unwrap_or`.

## Adding at the end with append_file

`write_file` replaces all the content. `append_file` adds at the end, and creates
the file if it does not exist yet. It's handy for a log:

```rythme
append_file("log.txt" "monday: 5 km\n")
append_file("log.txt" "tuesday: rest\n")
append_file("log.txt" "wednesday: 8 km\n")

print(read_file("log.txt") |> unwrap_or(""))
```

```sortie
monday: 5 km
tuesday: rest
wednesday: 8 km
```

Don't forget the `\n` at the end of each added line.

## Checking whether a file exists

`file_exists(path)` simply answers `true` or `false`:

```rythme
write_file("notes.txt" "17")

print(file_exists("notes.txt") file_exists("absent.txt"))
message = if file_exists("settings.txt") then "settings found" else "default settings"
print(message)
```

```sortie
true false
default settings
```

## Copying, moving and finding files

Tidying a folder by hand takes a long time. A program can do it: `create_folder` creates a
folder, `copy_file` copies a file, `move_file` moves it or changes its name, and
`find_files` gives the list of the files whose name has a certain form:

```rythme
unwrap(write_file("notes.txt" "17"))
unwrap(create_folder("copies"))
unwrap(copy_file("notes.txt" "copies/notes.txt"))
unwrap(move_file("notes.txt" "monday.txt"))

print(file_exists("notes.txt"))
print(find_files("." "*.txt"))
```

```sortie
false
Ok(["copies/notes.txt" "monday.txt"])
```

Line by line:

- `copy_file("notes.txt" "copies/notes.txt")` copies the file into the folder `copies`,
  which must exist;
- `move_file` gives another name to the original file: so `notes.txt` no longer exists;
- `find_files("." "*.txt")` looks in the folder of the program (`"."`) and in all the
  folders inside it. `*` stands for any characters.

Each one gives a `Result`, like `write_file`. `copy_file` and `move_file` also work with a
whole folder.

> **Note:** for a file that is not a text, like a picture, `read_bytes` and `write_bytes`
> read and write a list of numbers from 0 to 255. `temp_folder()` creates a folder for
> temporary files.

## Processing a file line by line

Often, you read the file, split it into lines with `lines`, then
go through the list with a `for` loop:

```rythme
write_file("shopping.txt" "bread\nmilk\neggs")

content = read_file("shopping.txt") |> unwrap_or("")

for [i item] in enumerate(lines(content)) do
  print("{i + 1}. {item}")
end
```

```sortie
1. bread
2. milk
3. eggs
```

`enumerate` gives each element with its position, starting from 0: `[i item]`
gives a name to both. Without a number, `for item in lines(content) do` is
enough. And to compute a new list, use `map` or `filter`.

## A small CSV file

A **CSV** file is a table written as text: one line per row, with
commas between the columns. You read it with `lines`, then `split(line ",")`
for each line:

```rythme
write_file("grades.csv" "Ada,17\nAlan,12\nGrace,19")

fn read_student(line)
  [name grade] = split(line ",")
  {name: name grade: parse_int(grade) |> unwrap_or(0)}
end

students = read_file("grades.csv")
  |> unwrap_or("")
  |> lines
  |> map(read_student)

for s in students do
  print("{s.name}: {s.grade}")
end

print("Average:" sum(students fn(s) = s.grade) / len(students))
```

```sortie
Ada: 17
Alan: 12
Grace: 19
Average: 16.0
```

`[name grade] = split(...)` gives a name to each of the two pieces (see
[taking a value apart](collections.md#taking-a-value-apart)).

> **Tip:** for a real CSV file, with quotes and column titles,
> `csv_records(text)` does all this work: it gives a `Result` with one record
> per line.

## The JSON format

**JSON** is a very common text format for storing data.
`to_json` turns a value into JSON text, and `parse_json` reads that
text back. Records become JSON objects, and the other way around.

```rythme
ada = {name: "Ada" grades: [17 19]}
print(to_json(ada))
```

```sortie
{"name": "Ada", "grades": [17, 19]}
```

To keep data from one run to the next, you write the JSON to a
file, then read it back. `parse_json` gives a `Result`, because the text may
not be valid JSON:

```rythme
fn save(path value) = write_file(path to_json(value))

fn load(path)
  content = read_file(path)?
  parse_json(content)
end

unwrap(save("ada.json" {name: "Ada" grades: [17 19]}))

match load("ada.json")
  Ok(student) -> print("{student.name} has {len(student.grades)} grades.")
  Err(e) -> print("Problem: {e}")
end

print(parse_json("not json") |> is_err)
```

```sortie
Ada has 2 grades.
true
```

`save` gives the `Result` of `write_file`. `unwrap` opens it: if the writing failed, the
program stops instead of reading an old file back.

> **Tip:** `to_json(value 2)` writes one element per line, indented by
> 2 spaces: the file is easier for a human to read.

## Doing several things at the same time

A web page, a big file, another program: we often wait. A function made with
`async fn` gives a **task** at once, which works on the side. `await` waits for
its result, and `await_all` for those of a whole list:

```rythme
async fn cook(dish seconds)
  sleep(seconds)
  "{dish}: ready"
end

dishes = await_all([cook("soup" 0.2) cook("pie" 0.1)])
print(dishes)
```

```sortie
["soup: ready" "pie: ready"]
```

Both wait together: 0.2 seconds in all, not 0.3.

And if it takes too long? `await_for` gives a **time limit**: `Ok(result)`, or
`Err(message)`, and the task is stopped. `await_first` takes the **first**
answer and stops the others. `cancel(task)` stops a task.

```rythme
async fn cook(dish seconds)
  sleep(seconds)
  dish
end

match await_for(cook("roast" 5) 0.1)
  Ok(dish) -> print("Here it is: {dish}")
  Err(_) -> print("Too long, never mind")
end
print(await_first([cook("pizza" 3) cook("salad" 0.1)]))
```

```sortie
Too long, never mind
salad
```

A task can also give values **one by one**, while it works, through a
**channel**. `channel()` makes it, `send` puts a value in it, `for ... in`
takes them one after the other, and `close` says that it is over:

```rythme
async fn kitchen(out)
  for dish in ["soup" "pie" "coffee"] do
    sleep(0.05)
    send(out dish)
  end
  close(out)
end

dishes = channel()
kitchen(dishes)
for dish in dishes do print("Ready: {dish}")
```

```sortie
Ready: soup
Ready: pie
Ready: coffee
```

> **Careful:** without `close`, the loop would wait for more for ever. Rythme
> notices it when no task can send any more: it stops and says so.

## Common mistakes

### Computing with what the user types

```rythme norun
age = input("Your age? ")
print("In ten years: {age + 10}")
```

```text
Your age? 30
In ten years: 3010
```

No message, but a wrong result! `input` always gives **text**, even if you type
`30`. Between a text and a number, `+` does not calculate: it glues them.

With another calculation, like `*`, Rythme refuses, even before asking the
question:

```rythme norun
age = input("Your age? ")
print("Double: {age * 2}")
```

```text
error[E005]: cannot use `*` with Text and Int
 --> main.ry:2:21
  |
2 | print("Double: {age * 2}")
  |                     ^ Text * Int 2
  |
  = help: convert the text to a number first, with `int(t)` or `float(t)`
  = help: to repeat a text or a list, use `repeat(x n)`
  = more about this error: `rythme explain E005`
```

In both cases, read the number first with `parse_int`, as in
[reading from the keyboard](#reading-from-the-keyboard-with-input).

### Forgetting that read_file gives a Result

```rythme norun
write_file("shopping.txt" "bread\nmilk")
content = read_file("shopping.txt")
print(lines(content))
```

```text
error[E005]: `lines` expects a text as argument 1, but got a value of type Result
 --> main.ry:3:13
  |
3 | print(lines(content))
  |             ^^^^^^^ wrong kind of value
  |
  = help: a Result is `Ok(value)` or `Err(why)`: `unwrap_or(content "")` takes the value, or `""` after a failure (`match` handles both cases)
  = help: usage: `lines(text)`
  = more about this error: `rythme explain E005`
```

`content` is `Ok("bread\nmilk")`, not the text itself: reading could
have failed. Open the `Result` with `match`, `unwrap_or("")`, or `?` inside
a function.

### Using the wrong separator

```rythme norun
line = "Ada;17"
[name grade] = split(line ",")
print(name grade)
```

```text
error[E006]: the value List ["Ada;17"] does not match this pattern
 --> main.ry:2:1
  |
2 | [name grade] = split(line ",")
  | ^^^^^^^^^^^^
  |
  = help: use `match` to handle the different possible shapes of a value
  = more about this error: `rythme explain E006`
```

The line is separated by `;`, not `,`: `split` gives a single
piece, and `[name grade]` expects two. Look at your file and
write `split(line ";")`.

## Test yourself

**Question 1:** what is the difference between `write_file` and
`append_file`?

> **Answer**
>
> `write_file` replaces all the content of the file; `append_file` adds
> at the end, without erasing what is already there.

**Question 2:** what does `read_file("absent.txt")` give if the file does not
exist?

> **Answer**
>
> `Err("file not found: absent.txt")`. The program does not stop:
> it's up to you to handle this case.

**Question 3:** the program `grades.ry` is run with
`rythme run grades.ry maths 2024`. What is `args()`?

> **Answer**
>
> `["maths" "2024"]`: a list of texts, without the file name.

## Summary

- `input("question ")` reads a line from the keyboard, always as
  text; `args()` gives the words of the command line.
- `write_file` replaces the content of a file, `append_file` adds at the
  end, `file_exists` tells whether it exists.
- `copy_file`, `move_file` and `find_files` copy, move and find files.
- `read_file` gives a `Result`: `Ok(content)` or `Err(message)`. Inside a
  function, `?` passes the error on.
- To process a file, you split it with `lines`, then `split` for the
  columns of a CSV.
- `to_json` and `parse_json` write and read back data in JSON.
- `async fn` starts a task on the side; `await_all`, `await_for` and
  `await_first` wait for its results. A channel (`channel`, `send`, `close`)
  gives its values one by one.

Next: [JSON data](formats.md)
