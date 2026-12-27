# Venir de Ruby (ou de Python)

Si vous connaissez déjà Ruby ou Python, Rythme vous semblera familier, à quelques grandes différences près : cette page les présente une à une, puis traduit pas à pas cinq petits programmes Ruby.

> **Objectifs :**
>
> - vous saurez ce qui marche en Rythme comme en Ruby, et ce qui change ;
> - vous saurez choisir entre une boucle `for` ou `while` et `map`, `filter` ou `sum` ;
> - vous saurez ce que change `xs[0] = 9` : un seul nom, jamais les autres ;
> - vous saurez remplacer `nil` par une `Option` et les exceptions par un `Result` ;
> - vous saurez traduire un petit programme Ruby en Rythme.

## Ce qui ne change pas

Rythme ressemble beaucoup à Ruby : `for` et `while`, `x += 1`, `return`,
`end` pour fermer, les méthodes appelées avec un point, les noms qui
finissent par `?`, les symboles comme `:ok`. Ce code se lit presque comme du
Ruby :

```rythme
noms = ["Ada" "Grace" "Alan"]

for nom in noms do
  print("Bonjour, {nom} !")
end

total = 0

for x in [1 2 3] do
  total += x
end

print(total)

carres = [1 2 3 4 5 6]
  .filter(is_even)
  .map(fn(x) = x * x)
  .sum

print(carres)
```

```sortie
Bonjour, Ada !
Bonjour, Grace !
Bonjour, Alan !
6
56
```

Avec le point, `xs.sum` et `sum(xs)` sont la même chose : quand la valeur n'a
pas de champ de ce nom, Rythme appelle la fonction.

Et de Python, Rythme garde `print`, `len`, `//` pour la division entière, et
des entiers sans limite de taille.

## Une seule façon d'écrire

Ruby aime offrir plusieurs façons d'écrire la même chose. Rythme en choisit
**une seule**. Voici les habitudes à changer :

| En Ruby | En Rythme |
|---------|-----------|
| `puts "salut"` | `print("salut")` : un appel a toujours des parenthèses |
| `"Bonjour #{nom}"` | `"Bonjour {nom}"` : des accolades, sans `#` |
| `[1, 2, 3]` | `[1 2 3]` : un espace suffit, la virgule est facultative |
| `xs.map { \|x\| x * 2 }` | `xs.map(fn(x) = x * 2)` : une fonction entre les parenthèses, pas de bloc |
| `unless fini` | `if not fini then ...` |
| `puts "oui" if ok` | `if ok then print("oui")` : la condition vient en premier |

Beaucoup de noms changent aussi : `select` devient `filter`, `reduce`
devient `fold`, `uniq` devient `unique`, `upcase` devient `upper`,
`include?` devient `contains`, `length` devient `len`. Si vous écrivez le
nom de Ruby, le message d'erreur donne celui de Rythme, et la commande
`rythme fix fichier.ry` fait la correction pour vous.

## Le grand tableau de correspondance

| Idée | Ruby | Python | Rythme |
|------|------|--------|--------|
| afficher | `puts "salut"` | `print("salut")` | `print("salut")` |
| insérer une valeur | `"total : #{x}"` | `f"total : {x}"` | `"total : {x}"` |
| une fonction | `def double(x) = x * 2` | `def double(x): return x * 2` | `fn double(x) = x * 2` |
| une valeur par défaut | `def f(x, n = 2)` | `def f(x, n=2):` | `fn f(x n = 2) = ...` |
| une fonction anonyme | `->(x) { x * 2 }` | `lambda x: x * 2` | `fn(x) = x * 2` |
| le résultat | dernière ligne, ou `return` | `return` | dernière ligne, ou `return` pour sortir plus tôt |
| faire pour chacun | `xs.each { \|x\| puts x }` | `for x in xs: print(x)` | `for x in xs do print(x)` |
| avec la position | `xs.each_with_index { ... }` | `for i, x in enumerate(xs):` | `for [i x] in enumerate(xs) do ... end` |
| tant que | `while n > 0 ... end` | `while n > 0:` | `while n > 0 do ... end` |
| quitter la boucle, passer au tour suivant | `break`, `next` | `break`, `continue` | `break`, `continue` |
| transformer | `xs.map { \|x\| x * 2 }` | `[x * 2 for x in xs]` | `map(xs fn(x) = x * 2)` |
| garder | `xs.select(&:even?)` | `[x for x in xs if x % 2 == 0]` | `filter(xs is_even)` |
| réduire | `xs.reduce(0) { \|a, x\| a + x }` | `functools.reduce(...)` | `fold(xs 0 fn(a x) = a + x)` |
| enchaîner | `xs.sort.reverse` | `sorted(xs)[::-1]` | `xs \|> sort \|> reverse`, ou `xs.sort.reverse` |
| condition | `ok ? a : b` | `a if ok else b` | `if ok then a else b` |
| choisir un cas | `case x when 1 then ...` | `match x: case 1: ...` | `match x` puis `1 -> ...` et `end` |
| pas de valeur | `nil` | `None` | `None`, et `Some(x)` pour une valeur |
| un échec | `raise` / `rescue` | `raise` / `except` | `Err(e)` / `Ok(x)`, avec `match` ou `?` |
| changer un nom | `x += 1` | `x += 1` | `x += 1` |
| ajouter à une liste | `xs << 4` | `xs.append(4)` | `xs = push(xs 4)`, ou `xs += [4]` |
| changer une partie | `xs[0] = 9`, `d["a"] = 2` | `xs[0] = 9`, `d["a"] = 2` | `xs[0] = 9`, `d["a"] = 2`, `p.x = 3` |
| lancer un autre programme | `` `git log` `` | `subprocess.run(...)` | `run("git log")` |
| des champs nommés | `Struct`, `Hash` | `dict`, `dataclass` | `{nom: "Ada" age: 36}` |
| un dictionnaire | `{ "ada" => 36 }` | `{"ada": 36}` | `dict([["ada" 36]])` |
| des sortes de valeurs | `class` | `class` | `type Forme = Cercle(r) \| Carre(c)` |
| `7 / 2` | `3` | `3.5` | `3.5` (et `7 // 2` vaut `3`) |
| tester | `minitest`, `rspec` | `pytest` | `test "nom" = assert_eq(a b)` |

Les plus grandes différences sont dans les sections suivantes.

## Répéter : for, while et map

En Ruby, on répète surtout avec des blocs : `each`, `map`, `select`. Rythme
n'a pas de blocs, et sépare deux besoins :

- **faire** quelque chose pour chaque élément (afficher, compter) : une
  boucle `for` ;
- **calculer** une nouvelle liste ou un total : `map`, `filter`, `sum`, ou
  `fold` pour les cas plus rares.

Et `while` répète tant qu'une condition est vraie, quand on ne sait pas
d'avance combien de tours il faudra.

```rythme
for i in 1..3 do print("tour {i}")

print(map([1 2 3] fn(x) = x * 10))

n = 3

while n > 0 do
  print("{n}...")
  n -= 1
end

print("partez !")
```

```sortie
tour 1
tour 2
tour 3
[10 20 30]
3...
2...
1...
partez !
```

`break` quitte la boucle, comme en Ruby, et `next` s'appelle `continue`. Ils marchent
dans un `for` ou un `while`, pas dans la fonction donnée à `each` ou à `map`. Voir
[les boucles](boucles.md#s-arreter-plus-tot-break-et-continue).

## Un nom change, une liste non

En Ruby, `liste << 4` modifie la liste elle-même, et `compte.solde = 150`
modifie l'objet. Toutes les variables qui désignent la même liste voient le
changement.

En Rythme, seul un **nom** change. `compte.solde = 150` s'écrit aussi, mais cela veut
dire : le nom `compte` reçoit un nouvel enregistrement, avec un autre `solde`. Un autre
nom qui avait la même valeur ne change pas :

```rythme
liste = [1 2 3]
copie = liste
liste = push(liste 4)
liste[0] = 9
print(liste copie)

compte = {titulaire: "Ada" solde: 100}
compte.solde += 50
print(compte)
```

```sortie
[9 2 3 4] [1 2 3]
{titulaire: "Ada" solde: 150}
```

Remarquez `copie` : elle n'a pas bougé. Aucune ligne de code ne peut changer une
valeur dans votre dos. Pour fabriquer une copie avec un champ changé, sans toucher au
nom, écrivez `{..compte solde: 200}`.

Trois conséquences :

- `push(liste 4)` seul sur sa ligne ne fait rien : écrivez `liste = push(liste 4)` ;
- une fonction qui écrit `compte.solde = 0` ne change que son propre `compte` : elle
  donne le nouveau, et celui qui l'appelle le garde ;
- dans `for e in liste do ...`, changer `e` ne change pas la liste : écrivez
  `for [i e] in enumerate(liste) do liste[i].solde = 0`.

## Pas de nil : Option

En Ruby, `find` renvoie `nil` quand il ne trouve rien, et l'oubli de ce cas
donne la célèbre `NoMethodError: undefined method for nil`. En Rythme,
`find` renvoie une [Option](../debuter/glossaire.md#option) :
`Some(valeur)` ou `None`. On ne peut pas se servir de la valeur sans ouvrir
la boîte, donc sans penser au cas vide.

```rythme
print(find([1 4 7] is_even) find([1 3] is_even))
print(unwrap_or(first([]) "rien"))
```

```sortie
Some(4) None
rien
```

Le mot `nil` n'existe pas : l'écrire est une erreur, qui vous propose `None`.

## Pas d'exceptions : Result

En Ruby, `Integer("abc")` lève une exception, qui remonte jusqu'à un
`rescue`... ou arrête le programme. En Rythme, une opération qui peut
échouer renvoie un [Result](../debuter/glossaire.md#result) : `Ok(valeur)`
ou `Err(message)`. L'échec est une valeur ordinaire, visible dans le code.

```rythme
print(parse_int("42") parse_int("abc"))
```

```sortie
Ok(42) Err("\"abc\" n'est pas un nombre entier")
```

Dans une fonction, `?` joue le rôle d'un `raise` automatique : sur un
`Err`, la fonction s'arrête et renvoie l'erreur. Voir
[gérer les erreurs](erreurs.md).

## if donne une valeur

Comme en Ruby, `if` peut donner une valeur ; il a alors besoin d'un `else`.
Quand il **fait** seulement quelque chose, le `else` est facultatif. Sur
plusieurs lignes, un seul `end` ferme le tout.

```rythme
x = 5
signe = if x > 0 then "positif" else "négatif ou nul"
print(signe)

if x > 3 then print("plus grand que 3")

if x > 0 then
  moitie = x / 2
  print("la moitié : {moitie}")
else
  print("pas de moitié")
end
```

```sortie
positif
plus grand que 3
la moitié : 2.5
```

Attention à deux détails : le mot `then` est obligatoire, et la condition
doit être un vrai booléen. En Ruby, tout ce qui n'est ni `nil` ni `false`
compte comme vrai ; en Rythme, `if 1 then ...` est une erreur.

## rythme help ruby

Rythme a une page d'aide pour les habitués de Ruby. En voici une partie :

```text
$ rythme help ruby
VENIR DE RUBY
...
Ruby                                Rythme
  puts "salut"                        print("salut")
  xs.map do |x| x * 2 end             xs.map(fn(x) = x * 2)
  xs.select { |x| x > 2 }             xs.filter(fn(x) = x > 2)
  xs.each do |x| ... end              for x in xs do ... end
  "Bonjour #{nom}"                    "Bonjour {nom}"
  unless fini then a else b           if not fini then a else b
  x += 1                              x += 1
  while c do ... end                  while c do ... end
  break, next                         break, continue
  def f(x, n = 2) ... end             fn f(x n = 2) = ...
  a[0] = 9, a[0] += 1                 pareil ; b, donné avant par b = a, garde sa valeur
  xs << 4                             xs = push(xs 4)
  return x                            return x, ou simplement x sur la dernière ligne
  nil                                 None, et Some(x) pour une valeur
  raise / rescue                      Err(message) et Ok(x), transmis avec ?
  case x when ... end                 match x ... end, un cas par ligne
  class                               enregistrements {nom: "Ada"} et types
```

`rythme help python` existe aussi, pour les habitués de Python.

## Traduire cinq programmes Ruby

Pour chaque programme : le Ruby d'origine, puis sa traduction, en
remplaçant ce qui n'existe pas en Rythme.

### 1. Une boucle avec un accumulateur

```ruby
nombres = [3, 8, 5, 12, 7, 4]
total = 0
nombres.each do |n|
  total += n if n.even?
end
puts total
```

```sortie
24
```

La traduction suit le Ruby ligne à ligne : le bloc devient une boucle `for`,
et le `if` de fin de ligne passe devant.

```rythme
nombres = [3 8 5 12 7 4]
total = 0

for n in nombres do
  if is_even(n) then total += n
end

print(total)
```

```sortie
24
```

Mais que fait ce code ? Il **garde** les nombres pairs, puis en fait la
**somme**. On peut écrire exactement cela :

```rythme
nombres = [3 8 5 12 7 4]
print(nombres |> filter(is_even) |> sum)
```

```sortie
24
```

Les deux versions sont justes. Quand une boucle ne sert qu'à calculer un
résultat, `filter`, `map` et `sum` sont souvent plus courts.

### 2. Compter avec un Hash

```ruby
mots = "le chat et le chien et le loup".split
compte = Hash.new(0)
mots.each { |m| compte[m] += 1 }
p compte
```

```sortie
{"le"=>3, "chat"=>1, "et"=>2, "chien"=>1, "loup"=>1}
```

Le programme Rythme lui ressemble : `compte[m] = ...` range un nombre sous la clé `m`.

```rythme
mots = split("le chat et le chien et le loup")

compte = dict()

for m in mots do
  compte[m] = unwrap_or(get(compte m) 0) + 1
end

print(compte)
```

```sortie
dict("chat" => 1 "chien" => 1 "et" => 2 "le" => 3 "loup" => 1)
```

`get(compte m)` est une Option (le mot peut être absent) :
`unwrap_or(... 0)` joue le rôle du `Hash.new(0)` de Ruby.

Compter est si courant qu'une fonction le fait déjà. Elle porte le même nom
qu'en Ruby, `tally` :

```rythme
print(tally(split("le chat et le chien et le loup")))
```

```sortie
dict("chat" => 1 "chien" => 1 "et" => 2 "le" => 3 "loup" => 1)
```

### 3. Chercher, et ne pas trouver

```ruby
utilisateurs = [{ nom: "Ada", age: 36 }, { nom: "Alan", age: 41 }]
trouve = utilisateurs.find { |u| u[:nom] == "Grace" }
puts trouve.nil? ? "inconnu" : trouve[:age]
```

```sortie
inconnu
```

En Ruby, oublier le `trouve.nil?` ferait planter le programme. En Rythme,
`find` donne une Option, et `match` oblige à traiter les deux cas :

```rythme
utilisateurs = [{nom: "Ada" age: 36} {nom: "Alan" age: 41}]

fn age_de(nom) = match find(utilisateurs fn(u) = u.nom == nom)
  Some(u) -> text(u.age)
  None -> "inconnu"
end

print(age_de("Grace") age_de("Ada"))
```

```sortie
inconnu 36
```

### 4. Une classe qui lève une exception

```ruby
class Compte
  attr_reader :solde

  def initialize(solde)
    @solde = solde
  end

  def retirer(montant)
    raise ArgumentError, "solde insuffisant" if montant > @solde
    @solde -= montant
  end
end

compte = Compte.new(100)
compte.retirer(30)
puts compte.solde
begin
  compte.retirer(500)
rescue ArgumentError => e
  puts "Erreur : #{e.message}"
end
```

```sortie
70
Erreur : solde insuffisant
```

Trois traductions à la fois :

- la classe devient un enregistrement `{solde: 100}` ;
- `@solde -= montant` devient un **nouveau** compte, `{..compte solde: ...}` ;
- `raise` devient `Err(...)`, et le succès `Ok(nouveau_compte)`.

```rythme
fn retirer(compte montant) =
  if montant > compte.solde then Err("solde insuffisant")
  else Ok({..compte solde: compte.solde - montant})

fn montrer(resultat) = match resultat
  Ok(c) -> print(c.solde)
  Err(message) -> print("Erreur : {message}")
end

compte = {solde: 100}
montrer(retirer(compte 30))
montrer(retirer(compte 500))
```

```sortie
70
Erreur : solde insuffisant
```

Pour enchaîner deux retraits, `?` remplace le `begin`/`rescue` : au premier
échec, la fonction renvoie l'erreur.

```rythme
fn retirer(compte montant) =
  if montant > compte.solde then Err("solde insuffisant")
  else Ok({..compte solde: compte.solde - montant})

fn deux_retraits(compte)
  compte = retirer(compte 30)?
  retirer(compte 50)
end

print(deux_retraits({solde: 100}) deux_retraits({solde: 60}))
```

```sortie
Ok({solde: 20}) Err("solde insuffisant")
```

### 5. Une boucle while

Combien d'étapes faut-il pour ramener un nombre à 1, en le divisant par 2
s'il est pair, et en le remplaçant par 3n + 1 sinon ?

```ruby
n = 6
etapes = 0
while n != 1
  n = n.even? ? n / 2 : 3 * n + 1
  etapes += 1
end
puts etapes
```

```sortie
8
```

C'est presque le même programme en Rythme :

```rythme
n = 6
etapes = 0

while n != 1 do
  n = if is_even(n) then n // 2 else 3 * n + 1
  etapes += 1
end

print(etapes)
```

```sortie
8
```

Trois détails changent : `do` après la condition, `if ... then ... else` au
lieu de `? :`, et `//` pour garder un nombre entier (`/` donnerait `3.0`).

Un même calcul peut aussi s'écrire avec une fonction qui s'appelle
elle-même : voir [la récursion](recursion.md).

## Erreurs fréquentes

### Appeler une fonction sans parenthèses

```rythme norun
print "salut"
```

```text
erreur[E028]: un appel sans parenthèses a été retiré dans Rythme 3.0
 --> main.ry:1:1
  |
1 | print "salut"
  | ^^^^^ écrivez `print(...)`
  |
  = note: Rythme 3.0 a une seule façon d'écrire chaque chose ; `rythme fix` réécrit ceci pour vous
  = aide: un appel met toujours ses arguments entre parenthèses : `print("Bonjour")`, `print(x y)`
  = en savoir plus : `rythme explain E028`
```

En Ruby, les parenthèses d'un appel sont facultatives. En Rythme, elles sont
toujours là : `print("salut")`.

### Écrire un if à la fin de la ligne

```rythme norun
ok = true
print("oui") if ok
```

```text
erreur[E001]: inattendu ici : le mot-clé `if`
 --> main.ry:2:14
  |
2 | print("oui") if ok
  |              ^^ l'instruction devrait se terminer avant ceci
  |
  = aide: la condition vient en premier : `if ok then print("oui")`
  = en savoir plus : `rythme explain E001`
```

Le `if` de fin de ligne de Ruby n'existe pas. Mettez la condition en
premier : `if ok then print("oui")`.

### Écrire après la fin d'une liste

```rythme norun
scores = [12 15 9]
scores[3] = 20
```

```text
erreur[E007]: l'indice 3 est hors limites : la liste a 3 élément(s)
 --> main.ry:2:8
  |
2 | scores[3] = 20
  |        ^ aucun élément ici
  |
  = aide: les indices valides vont de 0 à 2 (ou -1 pour le dernier élément)
  = aide: pour ajouter un élément à la fin d'une liste, utilisez `scores += [x]`
  = en savoir plus : `rythme explain E007`
```

En Ruby, `scores[3] = 20` allonge le tableau. En Rythme, la position doit déjà exister.
Pour ajouter un élément, écrivez `scores += [20]`.

### Changer un nom depuis une fonction

En Ruby, un bloc donné à `each` peut changer `total`. En Rythme, on donne à
`each` une fonction, et une fonction ne peut pas changer un nom défini en
dehors d'elle :

```rythme norun
total = 0

each([1 2 3] fn(x)
  total += x
end)

print(total)
```

```text
erreur[E011]: `total` est défini en dehors de cette fonction, qui ne peut pas le changer
 --> main.ry:4:3
  |
4 |   total += x
  |   ^^^^^ changé ici
  |
1 | total = 0
  | ----- défini ici
  |
  = aide: une fonction renvoie la nouvelle valeur, et le code qui l'appelle la garde :
        total = f(total)
      Une boucle (`for`, `while`), elle, change les noms du code où elle se trouve.
  = en savoir plus : `rythme explain E011`
```

Une boucle `for`, elle, peut changer les noms qui l'entourent :
`for x in [1 2 3] do total += x`. Ou plus court : `total = sum([1 2 3])`.

## Testez-vous

**Question 1 :** comment traduire `prix.map { |p| p * 2 }.sum` en Rythme ?

> **Réponse**
>
> `prix.map(fn(p) = p * 2).sum` : le bloc devient une fonction, entre les
> parenthèses de `map`. On peut aussi écrire
> `prix |> map(fn(p) = p * 2) |> sum`.

**Question 2 :** en Ruby, `scores << 15` ajoute 15 au tableau. Que faut-il
écrire en Rythme ?

> **Réponse**
>
> `scores = push(scores 15)`, ou `scores += [15]`. `push` ne modifie pas la liste :
> il donne une nouvelle liste, que l'on donne au nom `scores`.

**Question 3 :** que renvoie `find([1 3 5] is_even)`, et que renverrait
l'équivalent Ruby ?

> **Réponse**
>
> `None` en Rythme, `nil` en Ruby. La différence : en Rythme, une valeur
> trouvée serait `Some(x)`, et il faut ouvrir la boîte avant de s'en
> servir.

## En résumé

- `for`, `while`, `break`, `x += 1`, `return` et les méthodes avec un point marchent
  presque comme en Ruby ; `rythme help ruby` résume le reste.
- Une seule façon d'écrire : des parenthèses à chaque appel, `{x}` dans les
  textes, des fonctions `fn(x) = ...` à la place des blocs.
- `xs[0] = 9` et `e.champ = v` donnent une nouvelle valeur à ce nom seulement ; `push` ne
  modifie rien : `xs = push(xs 4)`.
- Pas de `nil` : une `Option` ; pas d'exceptions : un `Result`, transmis
  avec `?`.
- `if` a un `else` quand il donne une valeur, et la dernière ligne d'une
  fonction est son résultat.

Suite : [organiser un projet](projet.md). Pour revoir Ruby lui-même, voir
[l'introduction à Ruby](../ruby/introduction.md).
