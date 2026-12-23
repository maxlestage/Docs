# Les conditions

Cette page montre comment poser une question avec une comparaison, puis choisir entre plusieurs cas avec `if` et `match`.

> **Objectifs :**
>
> - vous saurez écrire une condition avec `==`, `<`, `and`, `or` et `not` ;
> - vous saurez choisir une valeur avec `if ... then ... else` ;
> - vous saurez faire quelque chose seulement dans un cas, avec un `if` sans `else` ;
> - vous saurez comparer une valeur à plusieurs cas avec `match`.

## Vrai ou faux : les comparaisons

Un programme doit souvent décider : faut-il un parapluie ? la personne est-elle
majeure ? Pour décider, il pose d'abord une question, et la réponse est oui ou non.

Une [condition](../debuter/glossaire.md#condition) est une question dont la
réponse est `true` (vrai) ou `false` (faux), un
[booléen](../debuter/glossaire.md#booleen). On la pose avec un opérateur de
comparaison :

| Opérateur | Question | Exemple | Résultat |
|-----------|----------|---------|----------|
| `==` | égal ? | `3 == 3` | `true` |
| `!=` | différent ? | `3 != 3` | `false` |
| `<`, `>` | plus petit, plus grand ? | `2 < 5` | `true` |
| `<=`, `>=` | plus petit ou égal, plus grand ou égal ? | `5 >= 5` | `true` |

> **Attention :** `=` donne une valeur à un nom, `==` compare. Ce sont deux
> choses différentes.

Pour combiner des conditions, on utilise des mots :

- `a and b` : vrai si les **deux** sont vraies ;
- `a or b` : vrai si **au moins une** est vraie ;
- `not a` : le contraire de `a`.

```rythme
x = 7
print(x > 0 and x < 10 x < 0 or x == 7 not (x == 7))
```

```sortie
true true false
```

## if donne une valeur

Dans la vie, vous choisissez sans cesse selon la situation : s'il pleut, vous prenez
un manteau, sinon une veste. `if` permet au programme de faire le même genre de choix.

`if` choisit entre deux valeurs selon une condition. En Rythme, c'est une
**expression** : il donne une valeur, comme un calcul. On peut donc la ranger
dans un nom :

```rythme
age = 20
statut = if age >= 18 then "majeur" else "mineur"
print(statut)
```

```sortie
majeur
```

Ligne par ligne :

- `age = 20` donne le nom `age` à la valeur 20 ;
- à droite du `=`, `if` pose la question « 20 est-il au moins 18 ? ». La réponse est
  `true`, donc le `if` donne la valeur qui suit `then` : `"majeur"` ;
- cette valeur reçoit le nom `statut` ;
- `print(statut)` affiche `majeur`.

La forme est `if condition then valeur else autre_valeur`. Lisez : « si
l'âge est au moins 18, alors "majeur", sinon "mineur" ».

## Faire quelque chose, ou rien : if sans else

Parfois, il n'y a rien à faire dans l'autre cas : s'il pleut, vous prenez un
parapluie ; sinon, rien. Écrivez alors `if` sans `else` :

```rythme
stock = 3
if stock < 5 then print("Plus que {stock} !")
if stock == 0 then print("Épuisé")
```

```sortie
Plus que 3 !
```

Ligne par ligne :

- `stock < 5` est vrai : le premier `if` affiche son message ;
- `stock == 0` est faux : le deuxième `if` ne fait rien, et le programme
  continue.

Un `if` peut aussi donner une nouvelle valeur à un nom, par exemple pour garder
le meilleur score :

```rythme
record = 10
score = 12
if score > record then record = score
print("Record : {record}")
```

```sortie
Record : 12
```

> **À retenir :** pour **faire** quelque chose, le `else` est facultatif. Pour
> **donner** une valeur, comme dans `statut = if ...`, il est obligatoire : que
> vaudrait `statut` si la condition était fausse ? (voir
> [les erreurs fréquentes](#erreurs-frequentes))

## Faire plusieurs choses : if sur plusieurs lignes

Pour faire plusieurs choses dans un cas, allez à la ligne après `then`,
écrivez une instruction par ligne, et fermez le `if` avec `end` :

```rythme
age = 15

if age >= 18 then
  print("Vous êtes majeur.")
  print("Vous pouvez voter.")
else
  print("Vous êtes mineur.")
  print("Encore {18 - age} ans à attendre.")
end
```

```sortie
Vous êtes mineur.
Encore 3 ans à attendre.
```

Ligne par ligne :

- `age >= 18` est faux : Rythme saute les deux lignes qui suivent `then` ;
- il exécute les deux lignes qui suivent `else` ;
- `end` montre où finit le `if`. Un seul `end` ferme le tout.

Un tel `if` peut aussi donner une valeur : c'est la dernière ligne du cas
choisi.

```rythme
n = 500

taille = if n > 100 then
  print("Un grand nombre !")
  "grand"
else
  "petit"
end

print(taille)
```

```sortie
Un grand nombre !
grand
```

## Enchaîner les conditions

Souvent, il n'y a pas que deux cas. Un nombre peut être négatif, nul ou positif, et
vous voulez un mot différent pour chacun, comme sur un bulletin de notes.

`else if` enchaîne plusieurs conditions. Quand chaque cas est une seule
valeur, placez-la juste après `then` ou `else` : il n'y a pas de `end`.

```rythme
fn signe(n) =
  if n < 0 then "négatif"
  else if n == 0 then "zéro"
  else "positif"

print(signe(-3) signe(0) signe(8))
```

```sortie
négatif zéro positif
```

Ligne par ligne :

- `fn signe(n) =` définit une fonction : elle reçoit un nombre, nommé `n` ;
- pour `signe(-3)`, la première question `-3 < 0` est vraie : la fonction donne
  `"négatif"` et ne lit pas la suite ;
- pour `signe(0)`, `0 < 0` est faux, on passe au `else if` : `0 == 0` est vrai, donc
  `"zéro"` ;
- pour `signe(8)`, les deux questions sont fausses : on arrive au dernier `else`, qui
  donne `"positif"`.

Les conditions sont essayées de haut en bas, et la première vraie gagne.

La condition doit être `true` ou `false`. `if 1 then ...` est une erreur :
rien n'est « vrai » par défaut, ni un nombre, ni un texte, ni une liste.

**À vous :** écrivez une fonction `salut(heure)` qui donne « Bonjour » si l'heure est
avant 12, « Bon après-midi » si elle est avant 18, et « Bonsoir » sinon. Affichez
`salut(15)`.

> **Solution**
>
> ```rythme
> fn salut(heure) =
>   if heure < 12 then "Bonjour"
>   else if heure < 18 then "Bon après-midi"
>   else "Bonsoir"
>
> print(salut(15))
> ```
>
> ```sortie
> Bon après-midi
> ```

## Le contraire : if not

Pour faire quelque chose quand une condition est **fausse**, placez `not`
devant elle :

```rythme
ouvert = false
if not ouvert then print("Revenez demain.")
stock = 0
print(if not stock > 0 then "épuisé" else "en stock")
```

```sortie
Revenez demain.
épuisé
```

`not` s'applique à toute la comparaison : `not stock > 0` veut dire
`not (stock > 0)`. Souvent, la comparaison contraire se lit mieux : ici,
`stock <= 0`.

## Choisir avec match

Quand il y a beaucoup de cas, `match` est plus clair qu'une suite de
`else if`. Il compare une valeur à plusieurs **motifs**, dans l'ordre. Le
premier qui correspond donne le résultat. `_` correspond à tout le reste :

```rythme
fn jour(n) = match n
  6 -> "samedi"
  7 -> "dimanche"
  _ -> "un jour de semaine"
end

print(jour(6) jour(2))
```

```sortie
samedi un jour de semaine
```

Ligne par ligne :

- `fn jour(n) = match n` : la fonction compare le nombre `n` aux motifs qui suivent ;
- pour `jour(6)`, le premier motif `6` correspond : le résultat est `"samedi"` ;
- pour `jour(2)`, ni `6` ni `7` ne correspondent. `_` accepte tout : le résultat est
  `"un jour de semaine"` ;
- `print` affiche les deux résultats, séparés par une espace.

Chaque ligne s'écrit `motif -> résultat`, et `end` ferme le `match`.
Pensez à un tri de courrier : chaque lettre va dans la première case qui
lui convient.

Un motif peut aussi être un intervalle de nombres (`16..20`, les deux bouts
compris), ou plusieurs possibilités séparées par `|` :

```rythme
fn mention(note) = match note
  16..20 -> "très bien"
  12..15 -> "bien"
  10 | 11 -> "passable"
  _ -> "à retravailler"
end

print(mention(17) mention(13) mention(10) mention(8))
```

```sortie
très bien bien passable à retravailler
```

Un motif peut même reconnaître le début d'un texte :

```rythme
fn saluer("Dr " + nom) = "Bonjour docteur {nom}"
fn saluer(nom) = "Bonjour {nom}"

print(saluer("Dr Grace") "/" saluer("Ada"))
```

```sortie
Bonjour docteur Grace / Bonjour Ada
```

`match` sait faire beaucoup plus : voir [vos propres types et match](types.md).

**À vous :** écrivez une fonction `saison(mois)` qui donne « hiver » pour les mois 12,
1 et 2, « printemps » de 3 à 5, « été » de 6 à 8, et « automne » sinon. Affichez
`saison(1)`, `saison(7)` et `saison(10)`.

> **Solution**
>
> ```rythme
> fn saison(mois) = match mois
>   12 | 1 | 2 -> "hiver"
>   3..5 -> "printemps"
>   6..8 -> "été"
>   _ -> "automne"
> end
>
> print(saison(1) saison(7) saison(10))
> ```
>
> ```sortie
> hiver été automne
> ```

## Erreurs fréquentes

### Oublier le else

```rythme norun
age = 20
print(if age >= 18 then "majeur")
```

```text
erreur[E019]: ce `if` n'a pas de `else`
 --> main.ry:2:7
  |
2 | print(if age >= 18 then "majeur")
  |       ^^ sa valeur est utilisée : il lui faut les deux cas
  |
2 | print(if age >= 18 then "majeur")
  |                                 - `else` attendu ici
  |
  = aide: pour donner une valeur, `if` a besoin des deux cas :
        if age >= 18 then "majeur" else "mineur"
  = en savoir plus : `rythme explain E019`
```

Ici, `print` a besoin de la valeur du `if`. Ajoutez l'autre cas :
`else "mineur"`. Ou mettez le `print` dans le `if`, s'il n'y a rien à faire
sinon : `if age >= 18 then print("majeur")`.

### Oublier le end

```rythme norun
age = 20
if age >= 18 then
  print("majeur")
print("fini")
```

```text
erreur[E020]: il manque `end` pour fermer ce `if`
 --> main.ry:2:1
  |
2 | if age >= 18 then
  | ^^ ce `if` n'est jamais fermé
  |
  = aide: ajoutez `end` sur sa propre ligne, après la ligne 3
  = en savoir plus : `rythme explain E020`
```

Quand vous allez à la ligne juste après `then`, il faut un `end` pour dire où
finit le `if`. Ajoutez-le avant `print("fini")`.

### Comparer avec = au lieu de ==

```rythme norun
x = 5
if x = 5 then print("cinq")
```

```text
erreur[E001]: il faut ici `then`, mais il y a `=`
 --> main.ry:2:6
  |
2 | if x = 5 then print("cinq")
  |      ^ il faut ici `then`
  |
  = aide: pour comparer deux valeurs, utilisez `==`
  = aide: un `if` s'écrit : `if condition then valeur else autre_valeur`
  = en savoir plus : `rythme explain E001`
```

Pour comparer, deux signes égal : `if x == 5 then ...`.

### Enchaîner deux comparaisons

```rythme norun
note = 15
print(if 10 <= note <= 20 then "ok" else "non")
```

```text
erreur[E001]: les comparaisons ne peuvent pas s'enchaîner
 --> main.ry:2:21
  |
2 | print(if 10 <= note <= 20 then "ok" else "non")
  |                     ^^
  |
  = aide: combinez-les avec `and` : `a < b and b < c`
  = en savoir plus : `rythme explain E001`
```

Écrivez les deux questions et reliez-les : `10 <= note and note <= 20`.
`&&` et `||` n'existent pas non plus : écrivez `and` et `or`.

## Testez-vous

**Question 1 :** qu'affiche ce programme ?

```rythme
x = 3
if x > 5 then print("grand")
if not x > 5 then print("petit")
```

> **Réponse**
>
> Seulement `petit`. `x > 5` est faux : le premier `if` ne fait rien. `not`
> donne le contraire, donc le deuxième `if` affiche son texte.

**Question 2 :** qu'affiche ce programme ?

```rythme
fn taille(n) = match n
  0 -> "rien"
  1..9 -> "petit"
  _ -> "grand"
end

print(taille(0) taille(7) taille(42))
```

> **Réponse**
>
> `rien petit grand`. Chaque nombre va au premier motif qui lui convient.

**Question 3 :** que vaut `if 4 >= 4 and not (4 == 5) then "oui" else "non"` ?

> **Réponse**
>
> `"oui"`. `4 >= 4` est vrai ; `4 == 5` est faux, donc `not (4 == 5)` est vrai.
> Les deux côtés du `and` sont vrais : le `if` donne la valeur qui suit `then`.

## En résumé

- `==`, `!=`, `<`, `>`, `<=`, `>=` comparent ; `and`, `or` et `not`
  combinent les conditions.
- `if condition then a else b` donne une valeur : il lui faut les deux cas.
- `if condition then ...` sans `else` fait quelque chose, ou rien.
- Sur plusieurs lignes, chaque cas peut contenir plusieurs instructions, et
  `end` ferme le `if`.
- Avec `else if`, les conditions sont essayées de haut en bas : la première
  vraie gagne.
- `match` compare une valeur à des motifs, dans l'ordre ; `_` attrape tout
  le reste.

Vous savez choisir. Il reste à **répéter** : c'est le rôle de `for` et de
`while`.

Suite : [les boucles](boucles.md). Comparez avec les conditions de
[Ruby](../ruby/conditions-boucles.md) et de [Rust](../rust/conditions-boucles.md).
