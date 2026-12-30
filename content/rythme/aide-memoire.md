# Aide-mémoire

Tout Rythme en un coup d'œil : la syntaxe, les fonctions les plus utiles, les commandes, et un tableau pour ceux qui viennent de Ruby.

## Valeurs et noms

| Écrire | Pour |
|--------|------|
| `nom = valeur` | donner un nom à une valeur |
| `nom = autre` | donner une nouvelle valeur au nom |
| `n += 1`, `-=`, `*=`, `/=` | calculer la nouvelle valeur à partir de l'ancienne |
| `42`, `3.14`, `"texte"`, `true` | Int, Float, Text, Bool |
| `"Bonjour {nom}"` | insérer une valeur dans un texte |
| `# ...`, `## ...` | commentaire, commentaire de documentation |
| `:ok` | un symbole |
| `()` | la valeur vide |

```rythme
nom = "Ada"
âge = 36
print("{nom} a {âge} ans" type_of(âge))
âge += 1
print("bientôt " + âge)
```

```sortie
Ada a 36 ans Int
bientôt 37
```

Voir [premiers pas](premiers-pas.md).

## Calculs et comparaisons

| Opérateurs | Sens |
|------------|------|
| `+ - * /` | calcul (`/` donne toujours un Float) |
| `//`, `%`, `**` | division entière, reste, puissance |
| `"âge : " + 36` | `"âge : 36"` : avec un texte, `+` colle |
| `== != < <= > >=` | comparaisons |
| `and`, `or`, `not` | logique |
| `a..b` | liste des entiers de a à b |
| `x \|> f(a)` | `f(x a)` |

## Conditions

| Écrire | Pour |
|--------|------|
| `if c then a else b` | choisir une valeur (le `else` est obligatoire) |
| `if c then print(x)` | faire quelque chose, ou rien |
| `if c then` ... `else if d then` ... `else` ... `end` | plusieurs lignes par cas, un seul `end` |
| `match x` ... `end` | choisir selon la forme d'une valeur |

```rythme
n = 7
print(if n % 2 == 0 then "pair" else "impair")
if not n > 10 then print("petit")

if n > 100 then
  print("grand")
else if n > 5 then
  print("moyen")
else
  print("tout petit")
end

print(match n
  0 -> "zéro"
  1..9 -> "un chiffre"
  _ -> "grand"
end)
```

```sortie
impair
petit
moyen
un chiffre
```

Voir [les conditions](conditions-boucles.md).

## Boucles

| Écrire | Pour |
|--------|------|
| `for x in xs do` ... `end` | faire quelque chose pour chaque élément |
| `for x in xs do print(x)` | la même boucle sur une ligne, sans `end` |
| `for i in 1..10 do` ... `end` | compter de 1 à 10 |
| `for [i x] in enumerate(xs) do` ... `end` | avec la position, à partir de 0 |
| `for cle valeur in d do` ... `end` | les paires d'un dictionnaire |
| `while c do` ... `end` | répéter tant que `c` est vraie |
| `if c then break` | quitter la boucle tout de suite |
| `if c then continue` | passer au tour suivant |

```rythme
for [i nom] in enumerate(["Ada" "Bob"]) do
  print("{i} : {nom}")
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
  print("encore {n}")
  n -= 1
end
```

```sortie
0 : Ada
1 : Bob
10
3
8
encore 3
encore 2
encore 1
```

`break` et `continue` agissent sur la boucle la plus proche ; dans une fonction,
`return` quitte toutes les boucles d'un coup.

Voir [les boucles](boucles.md).

## Fonctions

```rythme
fn double(x) = x * 2

fn presenter(nom)
  message = "Je suis {nom}"
  message + "."
end

fn saluer(nom formule = "Bonjour") = "{formule} {nom}"

fn fact(0) = 1
fn fact(n) = n * fact(n - 1)

fn premier_pair(xs)
  for x in xs do
    if is_even(x) then return x
  end
  0
end

fn signe(n) if n < 0 = "négatif"
fn signe(_) = "positif ou zéro"

triple = fn(x) = x * 3
print(double(4) presenter("Ada") fact(5) signe(-2) triple(2))
print(premier_pair([3 8 5]))
print(saluer("Ada") saluer("Ada" "Salut"))
```

```sortie
8 Je suis Ada. 120 négatif 6
8
Bonjour Ada Salut Ada
```

La dernière ligne d'une fonction est son résultat ; `return x` sert à la
quitter plus tôt. `formule = "Bonjour"` est une valeur par défaut : on peut omettre cet
argument.

Voir [les fonctions](fonctions.md).

## Texte

| Fonction | Exemple | Résultat |
|----------|---------|----------|
| `len`, `upper`, `lower` | `upper("été")` | `"ÉTÉ"` |
| `capitalize`, `trim` | `trim("  ok ")` | `"ok"` |
| `split`, `join` | `split("a,b" ",")` | `["a" "b"]` |
| `contains`, `starts_with` | `contains("bonjour" "jour")` | `true` |
| `replace` | `replace("a-b" "-" "+")` | `"a+b"` |
| `chars`, `lines` | `chars("ab")` | `["a" "b"]` |
| `repeat`, `pad_left` | `pad_left("7" 3 "0")` | `"007"` |
| `parse_int`, `parse_float` | `parse_int("42")` | `Ok(42)` |
| `format_number` | `format_number(1234.5 1 "fr")` | `"1 234,5"` |
| `matches`, `find_all`, `replace_all` | `find_all("a1b22" "\\d+")` | `["1" "22"]` |

```rythme
mots = "le chat dort" |> split |> map(capitalize)
print(join(mots " ") len(mots) parse_int("x") |> unwrap_or(0))
```

```sortie
Le Chat Dort 3 0
```

Voir [travailler avec du texte](texte.md).

## Collections

| Écrire | Donne |
|--------|-------|
| `[1 2 3]`, `xs[0]`, `xs[-1]` | une liste, son premier, son dernier |
| `[..xs 4]`, `xs + [4]`, `push(xs 4)` | une nouvelle liste avec 4 en plus |
| `{nom: "Ada" age: 36}`, `r.nom` | un enregistrement, un champ |
| `{..r age: 37}` | une copie avec un champ changé |
| `dict([["a" 1]])`, `d["a"]` | un dictionnaire, la valeur d'une clé |
| `put(d "b" 2)`, `remove(d "a")` | un nouveau dictionnaire |
| `set([1 2 2])` | un ensemble, affiché `set(1 2)` |

| Écrire | Pour |
|--------|------|
| `xs[0] = 9`, `xs[-1] += 1` | changer un élément |
| `r.age = 37`, `r.age += 1` | changer un champ, ou en ajouter un |
| `d["b"] = 2` | changer la valeur d'une clé, ou ajouter une clé |
| `jeu.joueur.score += 1` | changer une partie plus profonde |
| `xs += [4]`, `xs = push(xs 4)` | ajouter un élément à la fin |

Chaque fois, c'est le **nom** qui reçoit une nouvelle valeur : un autre nom qui avait la
même valeur ne change pas.

```rythme
xs = [1 2 3]
avant = xs
xs[0] = 9
r = {nom: "Ada" age: 36}
r.age += 1
print(xs avant r)
```

```sortie
[9 2 3] [1 2 3] {nom: "Ada" age: 37}
```

Voir [listes, enregistrements et dictionnaires](collections.md).

## Fonctions de listes

| Fonction | Exemple | Résultat |
|----------|---------|----------|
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

## Style fonctionnel

```rythme
total = [1 2 3 4 5 6]
  |> filter(is_even)
  |> map(fn(x) = x * x)
  |> sum

pareil = [1 2 3 4 5 6]
  .filter(is_even)
  .map(fn(x) = x * x)
  .sum

print(total pareil)
```

```sortie
56 56
```

`xs.map(f)`, `xs |> map(f)` et `map(xs f)` font la même chose.

Voir [penser fonctionnel](fonctionnel.md).

## Types et match

```rythme
type Forme = Cercle(rayon) | Carre(cote)

fn aire(forme) = match forme
  Cercle(r) -> round(pi * r * r 2)
  Carre(c) -> c * c
end

fn decrire([]) = "vide"
fn decrire([x ..reste]) = "{x} puis {len(reste)} autres"

print(aire(Cercle(1)) aire(Carre(3)) decrire([7 8 9]))
```

```sortie
3.14 9 7 puis 2 autres
```

Voir [vos propres types et match](types.md).

## Erreurs

| Écrire | Sens |
|--------|------|
| `Some(x)`, `None` | une valeur présente, absente (Option) |
| `Ok(x)`, `Err(e)` | un succès, un échec (Result) |
| `valeur?` | continuer avec `x`, ou renvoyer `None` / `Err` |
| `unwrap_or(x defaut)` | la valeur, ou une valeur par défaut |
| `rythme explain E005` | expliquer un code d'erreur |

```rythme
fn somme_textes(a b)
  x = parse_int(a)?
  y = parse_int(b)?
  Ok(x + y)
end

print(somme_textes("2" "3") somme_textes("2" "trois") |> is_err)
print(first([]) |> unwrap_or(0))
```

```sortie
Ok(5) true
0
```

Voir [gérer les erreurs](erreurs.md).

## Clavier et fichiers

| Écrire | Donne |
|--------|-------|
| `input("Nom ? ")` | la ligne tapée au clavier (un texte) |
| `args()` | les mots après le nom du fichier |
| `write_file(chemin texte)` | `Ok(())` : remplace le contenu |
| `append_file(chemin texte)` | `Ok(())` : ajoute à la fin |
| `read_file(chemin)` | `Ok(texte)` ou `Err(message)` |
| `file_exists(chemin)` | `true` ou `false` |
| `copy_file(de vers)`, `move_file(de vers)` | copier, déplacer ou renommer (un Result) |
| `find_files(dossier "*.txt")` | les fichiers du dossier et de ses sous-dossiers (un Result) |
| `read_bytes(chemin)`, `write_bytes(chemin octets)` | un fichier qui n'est pas un texte |
| `temp_folder()`, `current_folder()` | un dossier temporaire, le dossier de départ (un Result) |
| `to_json(valeur)`, `parse_json(texte)` | du JSON, et le retour (un Result) |
| `await_all(taches)` | attendre plusieurs tâches d'une `async fn` |
| `await_for(tache secondes)` | attendre au plus ce temps : `Ok(...)` ou `Err(message)` |
| `await_first(taches)` | la première réponse ; les autres tâches s'arrêtent |
| `channel()` | un canal : des valeurs passent d'une tâche à une autre |
| `send(canal valeur)`, `close(canal)` | y mettre une valeur ; dire que c'est fini |
| `for x in canal` | prendre les valeurs l'une après l'autre |

```rythme
write_file("courses.txt" "pain\nlait")
append_file("courses.txt" "\nœufs")
texte = read_file("courses.txt") |> unwrap_or("")
print(lines(texte) file_exists("courses.txt"))
```

```sortie
["pain" "lait" "œufs"] true
```

Voir [lire et écrire : clavier et fichiers](fichiers.md).

## Modules

| Écrire | Pour |
|--------|------|
| `use geometrie` | utiliser le fichier `geometrie.ry` (sans `.ry`) |
| `geometrie.aire_carre(4)` | un nom du module, précédé du nom du module |
| `use formes/cercle` | le fichier `formes/cercle.ry`, utilisé comme `cercle` |
| `use formes/cercle as rond` | le même, sous le nom `rond` |
| `use ../outils/calculs` | `..` remonte d'un dossier |
| `fn _aide(x) = ...` | un nom privé : invisible depuis les autres fichiers |
| `run("git log -3")` | lancer un autre programme : `Ok(ce qu'il a écrit)` ou `Err(message)` |
| `ask("moyenne.py" [2 4 6])` | envoyer une valeur à un programme, et lire sa réponse |

```rythme norun
use geometrie  # en haut du fichier, hors de toute fonction
print(geometrie.aire_carre(4))
```

Voir [les modules](modules.md).

## Tests

| Écrire | Pour |
|--------|------|
| `test "nom" = assert_eq(obtenu attendu)` | un test sur une ligne |
| `test "nom"` ... `end` | un test de plusieurs lignes |
| `assert(condition message)` | vérifier qu'une condition est vraie |
| `rythme test f.ry` | lancer les tests (`rythme run` les ignore) |
| `rythme test f.ry --filter mot` | seulement les tests dont le nom contient `mot` |
| `rythme test f.ry --watch` | relancer à chaque modification |
| `rythme test .` | les tests de tous les fichiers du dossier |
| `requires n > 0` | ce que la fonction demande, vérifié à chaque appel |
| `ensures result >= 0` | ce qu'elle garantit |
| `rythme prouver f.ry` | dire quelles promesses sont prouvées, sans lancer |
| `rythme profile f.ry` | dire où le programme passe son temps |
| `rythme bench a.ry b.ry` | dire lequel est le plus rapide |
| `rythme build f.ry` | faire un programme à donner, qui marche sans Rythme |
| `rythme build --native f.ry` | le même en code machine, plus rapide pour calculer |
| `rythme build --for wasm f.ry` | un seul fichier pour tous les systèmes (WebAssembly) |

```rythme
fn carre(x) = x * x

test "carré de 3" = assert_eq(carre(3) 9)

test "plusieurs vérifications"
  assert(carre(-2) > 0 "un carré est positif")
  assert_eq(parse_int("12")? 12)
end

print(carre(12))
```

```sortie
144
```

Un test échoue s'il s'arrête sur une erreur, ou s'il finit par `false`,
`Err(...)` ou `None`. Voir [tester son code](tests.md), puis
[organiser un projet](projet.md).

## Commandes

| Commande | Ce qu'elle fait |
|----------|-----------------|
| `rythme` | le mode interactif |
| `rythme run f.ry` | lancer un programme |
| `rythme run --watch f.ry` | le relancer à chaque modification |
| `rythme check f.ry` | vérifier sans lancer |
| `rythme test f.ry` | lancer les tests |
| `rythme fix f.ry` | appliquer les corrections sûres |
| `rythme fmt f.ry` | mettre en forme |
| `rythme doc f.ry` | écrire la documentation |
| `rythme new nom` | créer un projet |
| `rythme help sujet` | l'aide (`rythme help builtins` : toutes les fonctions) |
| `rythme explain E005` | expliquer une erreur |
| `rythme learn` | la visite guidée |
| `rythme exercise` | les exercices corrigés automatiquement |

## Si vous venez de Ruby

| Ruby | Rythme |
|------|--------|
| `def double(x) x * 2 end` | `fn double(x) = x * 2` |
| `puts "Salut #{nom}"` | `print("Salut {nom}")` |
| `x += 1` | pareil |
| `puts x if x > 0` | `if x > 0 then print(x)` |
| `unless c` | `if not c then ...` |
| `elsif` | `else if` |
| `case x when 1 then ... end` | `match x` puis `1 -> ...`, fermé par `end` |
| `xs.each do \|x\| ... end` | `for x in xs do ... end` |
| `xs.each_with_index { \|x, i\| ... }` | `for [i x] in enumerate(xs) do ... end` |
| `while c do ... end` | pareil |
| `break`, `next` | `break`, `continue` |
| `def f(x, n = 2)` | `fn f(x n = 2) = ...` |
| `xs.map { \|x\| x * 2 }` | `xs.map(fn(x) = x * 2)` |
| `xs.select(&:even?)` | `xs.filter(is_even)` |
| `xs << 4` | `xs = push(xs 4)` |
| `xs[0] = 9`, `p.x = 3` | pareil, pour ce nom seulement |
| `return x` | pareil, ou juste `x` sur la dernière ligne |
| `nil` | `None` (et `Some(x)` pour une valeur) |
| `raise` / `rescue` | `Err(e)` / `match` ou `?` |
| `class Point` | `{x: 1 y: 2}` ou `type Point = Point(x y)` |
| `{ada: 36}` (un hash) | `dict([[:ada 36]])` ou `{ada: 36}` (un enregistrement) |
| `[1, 2, 3]` | `[1 2 3]` (les virgules sont facultatives) |
| `gets` | `input("question ")` |
| `File.read("f.txt")` | `read_file("f.txt")` (un Result) |
| `` `git log` `` | `run("git log")` (un Result) |
| `"42".to_i` | `parse_int("42")` (un Result : le texte peut ne pas être un nombre) |

`rythme help ruby` détaille ce qui est pareil et ce qui change. Voir aussi
[l'aide-mémoire de Ruby](../ruby/aide-memoire.md) et
[celui de Rust](../rust/aide-memoire.md).

> **À retenir :** `=` donne une nouvelle valeur à un nom, sans changer les autres
> noms, la dernière ligne d'une fonction est son résultat, et `rythme help` est toujours là.
