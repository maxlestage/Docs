# Les pièges du débutant en Rythme

Cette page rassemble les douze surprises qui bloquent le plus souvent les débutants en Rythme, surtout ceux qui viennent d'un autre langage, avec pour chacune le message réel et la bonne façon d'écrire.

> **Objectifs :**
>
> - vous saurez pourquoi `push` ne modifie pas une liste, et comment changer une valeur sans surprise ;
> - vous saurez écrire une boucle sans vous tromper, et remplacer une valeur `null` ;
> - vous saurez éviter les pièges des nombres : `/`, `//` et `0.1 + 0.2` ;
> - vous saurez ce que fait `+` entre un texte et un nombre ;
> - vous saurez lire les messages de Rythme quand vous tombez dans un piège.

## Comment lire cette page

Chaque piège suit le même ordre :

```text
1. Ce que vous attendez      (l'habitude d'un autre langage)
2. Ce que Rythme fait        (le code et son vrai message)
3. Pourquoi                  (une phrase ou deux)
4. La correction             (le code qui marche)
```

Vous n'avez pas besoin de tout lire d'un coup. Revenez ici quand un message
vous surprend.

> **À retenir :** Rythme vous prévient presque toujours. Lisez la ligne
> `aide:` du message : elle donne souvent la correction.

## Les pièges des valeurs

### 1. Une fonction ne change pas un nom du dehors

**Vous attendez :** une fonction `ajouter` peut augmenter le `total` écrit
au-dessus d'elle.

```rythme norun
total = 10

fn ajouter(n)
  total += n
end

ajouter(5)
print(total)
```

```text
erreur[E011]: `total` est défini en dehors de cette fonction, qui ne peut pas le changer
 --> main.ry:4:3
  |
4 |   total += n
  |   ^^^^^ changé ici
  |
1 | total = 10
  | ----- défini ici
  |
  = aide: une fonction ne peut pas changer le `total` du dehors : faites de la nouvelle valeur la dernière ligne de `ajouter`, et gardez-la là où vous l'appelez :
        total = ajouter(...)
  = en savoir plus : `rythme explain E011`
```

**Pourquoi :** un nom est une étiquette collée sur une
[valeur](../debuter/glossaire.md#valeur). Vous pouvez la déplacer quand vous
voulez : `total = total + 5` et `total += 5` marchent très bien.

```text
 total ──► [ 10 ]     puis total += 5     total ──► [ 15 ]
```

Mais une fonction travaille dans son coin : elle reçoit des valeurs et en
renvoie une. Elle ne touche pas aux étiquettes des autres. Ainsi, un appel
ne change jamais rien en cachette.

**La correction :** la fonction **renvoie** le nouveau total, et le code qui
l'appelle le garde.

```rythme
fn ajouter(total n) = total + n

total = 10
total = ajouter(total 5)
print(total)
```

```sortie
15
```

Essayez : ajoutez la ligne `total += 1` avant le `print`. Vous obtenez 16.

### 2. push et put ne modifient rien

**Vous attendez :** `push(courses "œufs")` ajoute les œufs à la liste.

```rythme
courses = ["pain" "lait"]
push(courses "œufs")
print(courses)
```

```sortie
["pain" "lait"]
```

Les œufs ont disparu ! Rythme vous avait pourtant prévenu, avec un
avertissement :

```text
avertissement[W008]: le résultat de `push` est perdu
 --> main.ry:2:1
  |
2 | push(courses "œufs")
  | ^^^^^^^^^^^^^^^^^^^^ cette valeur est perdue
  |
  = aide: `push(list x)` donne une nouvelle valeur, et ne modifie rien : `courses` reste comme il est.
      Pour changer `courses`, donnez-lui la nouvelle valeur :
        courses = push(courses "œufs")
```

**Pourquoi :** une fonction ne modifie jamais ce qu'elle reçoit. `push` fabrique une
**nouvelle** liste. Comme personne ne lui donne de nom, elle est perdue. C'est pareil
pour `put` sur un
[dictionnaire](../debuter/glossaire.md#dictionnaire).

**La correction :** donnez la nouvelle liste au nom.

```rythme
courses = ["pain" "lait"]
courses = push(courses "œufs")
print(courses)
```

```sortie
["pain" "lait" "œufs"]
```

C'est comme une photocopie de la liste de courses : vous écrivez sur la
copie, puis vous collez l'étiquette `courses` sur la copie.

**Vous attendez aussi (en Python) :** `copie = notes` donne deux noms à la même liste, donc
changer l'un change l'autre. En Rythme, non :

```rythme
notes = [12 15 9]
copie = notes
notes[0] = 20
print(notes copie)

ada = {nom: "Ada" age: 36}
avant = ada
ada.age = 37
print(ada avant)
```

```sortie
[20 15 9] [12 15 9]
{nom: "Ada" age: 37} {nom: "Ada" age: 36}
```

`notes[0] = 20` donne une nouvelle liste au **nom** `notes`. `copie` garde l'ancienne.
C'est pareil pour un champ d'[enregistrement](../debuter/glossaire.md#enregistrement).

Le nom d'une boucle `for` est, lui aussi, un nom à part :

```rythme norun
eleves = [{nom: "Ada" note: 12} {nom: "Bob" note: 9}]
for e in eleves do e.note += 1
print(eleves)
```

```text
avertissement[W001]: la nouvelle valeur de `e` est perdue au tour suivant de la boucle
 --> main.ry:2:20
  |
2 | for e in eleves do e.note += 1
  |                    ^
  |
  = aide: `e` est un nom à part ; pour changer `eleves`, écrivez :
        for [i e] in enumerate(eleves) do eleves[i].note += 1
```

Le programme affiche encore les anciennes notes.

**La correction :** changez la liste, avec la position de l'élément.

```rythme
eleves = [{nom: "Ada" note: 12} {nom: "Bob" note: 9}]
for [i e] in enumerate(eleves) do eleves[i].note += 1
print(eleves)
```

```sortie
[{nom: "Ada" note: 13} {nom: "Bob" note: 10}]
```

> **À retenir :** `=` donne une nouvelle valeur à **un** nom, même quand il ne change
> qu'une partie (`notes[0] = 20`, `ada.age = 37`). Les autres noms ne changent pas.

### 3. Une boucle a besoin de do, et break a besoin d'une boucle

**Vous attendez (en Python) :** deux points ouvrent la
[boucle](../debuter/glossaire.md#boucle).

```rythme norun
for x in [1 2 3]:
  print(x)
```

```text
erreur[E001]: il faut ici `do`, mais il y a `:`
 --> main.ry:1:17
  |
1 | for x in [1 2 3]:
  |                 ^ il faut ici `do`
  |
  = aide: le corps d'une boucle commence par `do` et finit par `end`, pas par `:` ni par des accolades
  = aide: une boucle `for` s'écrit :
        for x in liste do
          print(x)
        end
  = en savoir plus : `rythme explain E001`
```

**Pourquoi :** en Rythme, le corps d'une boucle va de `do` à `end`. C'est vrai
pour `for` comme pour `while`.

**La correction :**

```rythme
for x in [1 2 3] do
  print("élément {x}")
end

n = 3

while n > 0 do
  print("encore {n}")
  n -= 1
end
```

```sortie
élément 1
élément 2
élément 3
encore 3
encore 2
encore 1
```

> **Attention :** sans la ligne `n -= 1`, la condition `n > 0` resterait vraie
> et la boucle ne finirait jamais. Si cela vous arrive, `Ctrl+C` arrête le
> programme.

**Vous attendez aussi :** `break` arrête `each`, comme une boucle.

```rythme norun
each(["Ada" "Bob" "Eve"] fn(nom)
  if nom == "Bob" then break
  print(nom)
end)
```

```text
erreur[E016]: `break` ne peut être utilisé que dans une boucle
 --> main.ry:2:24
  |
2 |   if nom == "Bob" then break
  |                        ^^^^^ pas de boucle autour
  |
  = aide: une fonction donnée à `each` ou à `map` ne peut pas l'arrêter : utilisez une boucle, que `break` quitte :
        for x in xs do
          if x > 3 then break
          print(x)
        end
  = en savoir plus : `rythme explain E016`
```

**Pourquoi :** `each` appelle une [fonction](../debuter/glossaire.md#fonction) pour chaque
élément. Dans cette fonction, il n'y a pas de boucle à quitter.

**La correction :** une vraie boucle. `break` la quitte, et `continue` passe au tour
suivant.

```rythme
for nom in ["Ada" "Bob" "Eve"] do
  if nom == "Bob" then break
  print(nom)
end
```

```sortie
Ada
```

Enfin, pour **calculer** une nouvelle liste, pas besoin de boucle : `map` est
plus court.

```rythme
doubles = [1 2 3] |> map(fn(x) = x * 2)
print(doubles)
```

```sortie
[2 4 6]
```

Voici ce que fait `map`, élément par élément :

| Étape | x | x * 2 | Liste fabriquée |
|-------|---|-------|-----------------|
| 1 | 1 | 2 | `[2]` |
| 2 | 2 | 4 | `[2 4]` |
| 3 | 3 | 6 | `[2 4 6]` |

Tout est expliqué dans [les boucles](boucles.md).

Essayez : remplacez `x * 2` par `x * x`. Vous obtenez `[1 4 9]`.

### 4. Il n'y a pas de null

**Vous attendez :** `null` (ou `nil`, `None` en Python) pour dire « pas de
valeur ».

```rythme norun
reponse = null
```

```text
erreur[E001]: `null` n'est pas utilisé en Rythme
 --> main.ry:1:11
  |
1 | reponse = null
  |           ^^^^ vient d'un autre langage
  |
  = aide: Rythme n'a pas de null : utilisez `None` pour « pas de valeur » et `Some(x)` pour une valeur
  = en savoir plus : `rythme explain E001`
```

**Pourquoi :** un [null](../debuter/glossaire.md#null) oublié est la cause
de nombreux plantages. Rythme range plutôt la valeur dans une boîte, une
[option](../debuter/glossaire.md#option) : `Some(valeur)` quand il y a
quelque chose, `None` quand la boîte est vide.

```rythme
print(first(["a" "b"]) first([]))
```

```sortie
Some("a") None
```

On ne calcule pas directement avec la boîte : `first([]) + 1` est une
erreur. On l'ouvre avec `unwrap_or`, en donnant une valeur de secours :

```rythme
vide = first([]) |> unwrap_or(0)
plein = first([5 6]) |> unwrap_or(0)
print(vide + 1 plein + 1)
```

```sortie
1 6
```

Les options sont expliquées en détail dans [gérer les erreurs](erreurs.md).

> **À retenir :** pas de `:` pour ouvrir une boucle, pas de `null`. Rythme vous dit quoi
> écrire à la place, dans la ligne `aide:`.

## Les pièges des nombres et des textes

### 5. La division / donne toujours un nombre à virgule

**Vous attendez :** `6 / 3` vaut `2`.

```rythme
print(6 / 3 7 / 2 7 // 2)
```

```sortie
2.0 3.5 3
```

**Pourquoi :** `/` donne **toujours** un nombre à virgule, un
[flottant](../debuter/glossaire.md#flottant) (`Float`), même quand la
division tombe juste. Pour un [entier](../debuter/glossaire.md#entier)
(`Int`), utilisez la division entière `//`.

Le piège arrive quand on se sert du résultat comme position :

```rythme norun
notes = [12 15 9 18]
milieu = len(notes) / 2
print(notes[milieu])
```

```text
erreur[E005]: un indice doit être un nombre entier (Int), mais a reçu une valeur de type Float
 --> main.ry:3:13
  |
3 | print(notes[milieu])
  |             ^^^^^^
  |
  = aide: `/` donne toujours un Float : pour un nombre entier, divisez avec `//`, comme `(a + b) // 2`, ou coupez les décimales : `int(milieu)`
  = en savoir plus : `rythme explain E005`
```

**La correction :** `//` donne un entier.

```rythme
notes = [12 15 9 18]
milieu = len(notes) // 2
print(milieu notes[milieu])
```

```sortie
2 9
```

Essayez : affichez `type_of(4 / 2)` puis `type_of(4 // 2)`. Vous lisez
`Float` puis `Int`.

### 6. 0.1 + 0.2 ne vaut pas tout à fait 0.3

**Vous attendez :** `0.1 + 0.2 == 0.3` vaut `true`.

```rythme
print(0.1 + 0.2 0.1 + 0.2 == 0.3)
```

```sortie
0.30000000000000004 false
```

**Pourquoi :** l'ordinateur range les nombres à virgule en binaire, avec un
nombre limité de chiffres. Certains nombres, comme 0.1, ne tombent pas
juste, comme 1/3 qui s'écrit 0.3333... en décimal. Ce n'est pas propre à
Rythme : Python, JavaScript et Ruby font pareil.

**La correction :** arrondissez avant de comparer, ou comptez en entiers
(des centimes au lieu des euros).

```rythme
print(round(0.1 + 0.2 2) == 0.3 10 + 20 == 30)
```

```sortie
true true
```

### 7. Avec un texte, + colle au lieu d'additionner

**Vous attendez :** `"3" + 4` donne `7`.

```rythme
print("3" + 4)
print("âge : " + 36)
```

```sortie
34
âge : 36
```

**Pourquoi :** entre un texte et un nombre, `+` **colle** les deux et donne un
texte. C'est pratique pour afficher `âge : 36`. Mais `"3"`, entre guillemets,
est un texte, pas le nombre 3. Et `input` donne toujours un texte, même quand
on tape des chiffres.

Le même piège, plus discret : `+` avance de gauche à droite.

```rythme
a = 2
b = 3
print("Total : " + a + b)
print("Total : {a + b}")
```

```sortie
Total : 23
Total : 5
```

La première ligne colle `2`, puis `3`. La deuxième calcule `a + b` entre les
accolades, puis insère le résultat.

Seul `+` accepte ce mélange. Les autres calculs sont refusés :

```rythme norun
prix = "12"
print(prix - 2)
```

```text
erreur[E005]: impossible d'utiliser `-` avec Text et Int
 --> main.ry:2:12
  |
2 | print(prix - 2)
  |            ^ Text - Int 2
  |
  = aide: convertissez d'abord le texte en nombre, avec `int(t)` ou `float(t)`
  = en savoir plus : `rythme explain E005`
```

Et un texte n'est jamais égal à un nombre :

```rythme
print("1" == 1 1 == 1.0)
```

```sortie
false true
```

**La correction :** changez d'abord le texte en nombre avec `int`.

```rythme
prix = "12"
print(int(prix) - 2 int("3") + 4)
```

```sortie
10 7
```

Si le texte peut ne pas être un nombre, `int` risque d'arrêter le programme.
Utilisez alors `parse_int`. Il donne une boîte `Ok(42)`, pas `42` : ouvrez-la
avec `unwrap_or`.

```rythme
print(parse_int("42") parse_int("bonjour"))
n = parse_int("42") |> unwrap_or(0)
print(n + 1)
```

```sortie
Ok(42) Err("\"bonjour\" n'est pas un nombre entier")
43
```

> **À retenir :** pour afficher une valeur dans un texte, écrivez `"{x}"`. Pour
> calculer avec un texte, changez-le d'abord en nombre : `int` ou `parse_int`.

## Les pièges de l'écriture

### 8. Un if qui donne une valeur a besoin d'un else

**Vous attendez :** sans `else`, `signe` reçoit « rien » quand la condition
est fausse.

```rythme norun
x = 5
signe = if x > 0 then "positif"
print(signe)
```

```text
erreur[E019]: ce `if` n'a pas de `else`
 --> main.ry:2:9
  |
2 | signe = if x > 0 then "positif"
  |         ^^ sa valeur est utilisée : il lui faut les deux cas
  |
3 | print(signe)
  | ----- `else` attendu ici
  |
  = aide: pour donner une valeur, `if` a besoin des deux cas :
        if age >= 18 then "majeur" else "mineur"
  = en savoir plus : `rythme explain E019`
```

**Pourquoi :** ici, `if` donne une valeur, comme un calcul. Il lui faut une
valeur dans les deux cas.

**La correction :** ajoutez `else`.

```rythme
x = 5
signe = if x > 0 then "positif" else "négatif ou zéro"
print(signe)
```

```sortie
positif
```

Quand `if` **fait** quelque chose, sans donner de valeur, le `else` n'est pas
obligatoire :

```rythme
x = 5
if x > 0 then print("x est positif")
if x > 100 then print("x est très grand")
```

```sortie
x est positif
```

Autre surprise : la [condition](../debuter/glossaire.md#condition) doit
être `true` ou `false`. Une liste vide ou le nombre 0 ne veulent pas dire
« faux » :

```rythme norun
panier = []
print(if panier then "plein" else "vide")
```

```text
erreur[E005]: une condition doit être `true` ou `false`, mais ceci est une valeur de type List
 --> main.ry:2:10
  |
2 | print(if panier then "plein" else "vide")
  |          ^^^^^^ pas un Bool
  |
  = aide: pour tester si c'est vide, utilisez `is_empty(x)` ou `not is_empty(x)`
  = en savoir plus : `rythme explain E005`
```

Écrivez la question en entier : `if is_empty(panier) then "vide" else "plein"`.

### 9. C'est end qui ferme un bloc, pas l'indentation

**Vous attendez (en Python) :** revenir à gauche suffit à finir la fonction.

```rythme norun
fn double(x)
  x * 2
print(double(4))
```

```text
erreur[E020]: il manque `end` pour fermer ce `fn`
 --> main.ry:1:1
  |
1 | fn double(x)
  | ^^ ce `fn` n'est jamais fermé
  |
  = aide: ajoutez `end` sur sa propre ligne, après la ligne 2
  = en savoir plus : `rythme explain E020`
```

**Pourquoi :** en Rythme, l'[indentation](../debuter/glossaire.md#indentation)
(les espaces au début des lignes) sert seulement à la lecture. C'est le mot
`end` qui ferme un [bloc](../debuter/glossaire.md#bloc).

**La correction :**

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
fn double(x)      ◄── ouvre le bloc
  x * 2           ◄── le contenu (deux espaces : pour vos yeux)
end               ◄── ferme le bloc
```

C'est pareil pour un `if`, un `for`, un `while` ou un `match` écrits sur
plusieurs lignes. Sur une seule ligne, pas de `end` : `fn double(x) = x * 2`,
`for x in [1 2] do print(x)`.

> **Astuce :** `rythme fmt main.ry` remet les espaces au bon endroit pour
> vous.

### 10. Les accents et les majuscules comptent

**Vous attendez :** `prénom` et `prenom`, c'est pareil.

```rythme norun
prénom = "Léa"
print(prenom)
```

```text
erreur[E003]: nom inconnu `prenom`
 --> main.ry:2:7
  |
2 | print(prenom)
  |       ^^^^^^ non défini
  |
  = aide: vouliez-vous dire `prénom` ?
  = en savoir plus : `rythme explain E003`
```

**Pourquoi :** les accents sont permis dans les noms. Mais `é` et `e` sont
deux lettres différentes, donc `prénom` et `prenom` sont deux noms.

**La correction :** choisissez une écriture et gardez-la partout. Beaucoup
de gens écrivent leurs noms sans accents, pour ne pas hésiter.

Une majuscule au début d'un nom pose un autre problème :

```rythme norun
Total = 3
```

```text
erreur[E003]: `Total` ne peut pas nommer une valeur : il commence par une majuscule
 --> main.ry:1:1
  |
1 | Total = 3
  | ^^^^^ une majuscule
  |
  = aide: un nom de valeur commence par une minuscule : `total = 3` (les majuscules sont pour les types et leurs cas)
  = en savoir plus : `rythme explain E003`
```

Un nom qui commence par une majuscule est réservé aux types et à leurs
variantes (voir [vos propres types](types.md)). Écrivez `total = 3`.

### 11. On compte les positions à partir de 0

**Vous attendez :** le premier élément est à la position 1.

```rythme
notes = [12 15 9]
print(notes[0] notes[2] notes[-1])
```

```sortie
12 9 9
```

```text
 position :   0    1    2
 notes    : [ 12   15   9 ]
                       -1  (le dernier, en comptant depuis la fin)
```

Le dernier élément d'une liste de 3 est donc à la position 2, pas 3 :

```rythme norun
fruits = ["pomme" "poire" "kiwi"]
print(fruits[3])
```

```text
erreur[E007]: l'indice 3 est hors limites : la liste a 3 élément(s)
 --> main.ry:2:14
  |
2 | print(fruits[3])
  |              ^ aucun élément ici
  |
  = aide: les indices valides vont de 0 à 2 (ou -1 pour le dernier élément)
  = aide: pour obtenir une Option au lieu d'une erreur, utilisez `get(x 3)`
  = en savoir plus : `rythme explain E007`
```

**La correction :** `fruits[-1]` pour le dernier, ou `get(fruits 3)` qui
donne `None` au lieu de s'arrêter.

### 12. La place du signe - compte

**Vous attendez :** `prix -remise` est une soustraction.

```rythme
prix = 10
remise = 3
print(prix -remise)
```

```sortie
10 -3
```

**Pourquoi :** dans un appel ou une liste, l'espace **sépare** les valeurs.
Rythme lit ici deux valeurs : `prix`, puis `-remise` (« moins remise »). Il ne
dit rien, car les deux écritures sont permises.

**La correction :** mettez un espace des **deux** côtés du `-`.

```rythme
prix = 10
remise = 3
print(prix - remise)
print([prix - 1 prix -1])
```

```sortie
7
[9 10 -1]
```

Pour la même raison, un appel s'écrit sans espace avant la parenthèse :
`double(4)`, et non `double (4)`.

Autre surprise : une ligne qui **commence** par `-` est une nouvelle ligne de
code. Elle ne continue pas celle du dessus.

```rythme norun
prix = 10
remise = 3
total = prix
  - remise
print(total)
```

```text
erreur[E024]: cette ligne calcule une valeur mais n'en fait rien
 --> main.ry:4:3
  |
4 |   - remise
  |   ^^^^^^^^ cette valeur est perdue
  |
  = aide: une ligne qui commence par `-` est une nouvelle instruction. Pour continuer la ligne
      précédente, terminez plutôt cette ligne par `-` :
        total = prix -
          remise
  = en savoir plus : `rythme explain E024`
```

Laissez l'opérateur à la fin de la première ligne :

```rythme
prix = 10
remise = 3

total = prix -
  remise

print(total)
```

```sortie
7
```

## Erreurs fréquentes

Toute la page parle d'erreurs ; voici encore trois réflexes venus d'autres
langages.

### Des apostrophes autour d'un texte

```rythme norun
nom = 'Ada'
```

```text
erreur[E018]: caractère inattendu `'`
 --> main.ry:1:7
  |
1 | nom = 'Ada'
  |       ^
  |
  = aide: les textes s'écrivent entre guillemets droits : "bonjour"
  = en savoir plus : `rythme explain E018`
```

Un texte s'écrit toujours entre guillemets droits : `nom = "Ada"`.

### Écrire x++

```rythme norun
compteur = 0
compteur++
print(compteur)
```

```text
erreur[E018]: `++` n'est pas un opérateur en Rythme
 --> main.ry:2:9
  |
2 | compteur++
  |         ^^
  |
  = aide: pour ajouter un, écrivez `x += 1` ;
      pour joindre deux listes ou deux textes, utilisez `+` : `[1] + [2]`
  = en savoir plus : `rythme explain E018`
```

Pour ajouter 1, écrivez `compteur += 1`. De même, `-=`, `*=` et `/=` enlèvent,
multiplient et divisent.

### Comparer avec = au lieu de ==

```rythme norun
x = 3
print(if x = 3 then "trois" else "autre")
```

```text
erreur[E001]: il faut ici `then`, mais il y a `=`
 --> main.ry:2:12
  |
2 | print(if x = 3 then "trois" else "autre")
  |            ^ il faut ici `then`
  |
  = aide: un `if` s'écrit : `if condition then valeur else autre_valeur`
  = aide: Rythme n'a pas d'arguments nommés (`nom=valeur`) : donnez les valeurs dans l'ordre, comme `round(x 2)` (`rythme help NOM` montre l'ordre)
  = en savoir plus : `rythme explain E001`
```

`=` donne un nom, `==` compare : `if x == 3 then ...`.

## Testez-vous

**Question 1 :** ce programme affiche `[1 2]`. Pourquoi le 3 n'y est-il
pas, et comment le garder ?

```rythme
xs = [1 2]
push(xs 3)
print(xs)
```

> **Réponse**
>
> `push` ne modifie pas `xs` : il fabrique une nouvelle liste, perdue ici
> car aucun nom ne la garde. Écrivez `xs = push(xs 3)`.

**Question 2 :** que valent `9 / 3` et `9 // 3` ?

> **Réponse**
>
> `3.0` et `3`. `/` donne toujours un nombre à virgule ; `//` donne un
> entier.

**Question 3 :** que donne `"2" + 3` ? Et comment obtenir 5 ?

> **Réponse**
>
> `"2" + 3` donne le texte `23` : avec un texte, `+` colle. Pour obtenir 5,
> changez d'abord le texte en nombre : `int("2") + 3`.

## En résumé

- Un nom peut changer (`total += 1`), mais une fonction ne change pas un nom
  du dehors : elle renvoie la nouvelle valeur.
- `push` et `put` ne modifient rien : redonnez leur résultat au nom. `xs[0] = 9` et
  `r.champ = v` donnent une nouvelle valeur à un seul nom, les autres ne changent pas.
- Une boucle va de `do` à `end`, et `break` la quitte ; dans une fonction donnée à
  `each`, il n'y a pas de boucle à quitter.
- Pas de `null` : `Some(x)` et `None`.
- `/` donne un nombre à virgule, `//` un entier ; arrondissez avant de
  comparer des nombres à virgule.
- Avec un texte, `+` colle : `"{x}"` pour afficher, `int` ou `parse_int` avant
  de calculer.
- Un `if` qui donne une valeur a un `else`, et c'est `end` qui ferme un bloc.
- Un espace sépare les valeurs : écrivez `a - b`, et `f(x)` sans espace.
- Les noms tiennent compte des accents et des majuscules, et les positions
  commencent à 0.

Suite : [Exercices pour bien démarrer](exercices-faciles.md)
