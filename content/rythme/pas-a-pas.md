# Suivre un programme pas à pas

Cette page vous apprend à faire tourner un programme Rythme « dans votre tête », avec un tableau qui suit les valeurs à chaque étape, sur sept petits programmes de plus en plus riches.

> **Objectifs :**
>
> - vous saurez remplir un tableau de suivi, une ligne par étape ;
> - vous saurez suivre une condition, une boucle, un appel de fonction et une fonction récursive ;
> - vous saurez deviner ce qu'un programme affiche **avant** de le lancer ;
> - vous saurez faire afficher ses étapes à un programme, avec `print`, `debug`, `rythme etapes` et `rythme debug`.

## Pourquoi suivre un programme à la main

Un ordinateur suit les instructions une par une, sans jamais sauter une
ligne. Pour comprendre un programme, faites pareil : jouez l'ordinateur.

C'est comme suivre une recette de cuisine avec le doigt : on lit une ligne,
on fait ce qu'elle dit, on note où on en est, puis on passe à la suivante.

Votre outil est un **tableau de suivi** : une colonne par nom, une ligne par
étape. Il vous faut une feuille et un crayon.

```text
 ┌───────┬──────────────────────┬────────┬────────┐
 │ Ligne │ Ce qui se passe      │ nom 1  │ nom 2  │
 ├───────┼──────────────────────┼────────┼────────┤
 │   1   │ ...                  │  ...   │        │
 │   2   │ ...                  │  ...   │  ...   │
 └───────┴──────────────────────┴────────┴────────┘
```

Chaque exemple de cette page suit la même méthode :

1. lisez le code ;
2. **avant de lancer, devinez ce qui s'affiche**, et notez-le ;
3. remplissez le tableau de suivi ;
4. lancez le programme et comparez.

> **À retenir :** se tromper dans sa devinette n'est pas grave. C'est
> justement là qu'on apprend : le tableau montre où votre idée et
> l'ordinateur se séparent.

## Un nom peut changer, une valeur ne change pas

En Rythme, un nom peut recevoir une **nouvelle valeur** en cours de route :

```rythme
total = 10
total = total + 5
total += 1
print(total)
```

```sortie
16
```

À la deuxième ligne, l'ordinateur calcule **d'abord** à droite du `=`, avec
l'ancienne valeur : `10 + 5`. Ensuite, il donne le résultat au nom : `total`
vaut maintenant 15. `total += 1` est la façon courte d'écrire
`total = total + 1`.

Une [valeur](../debuter/glossaire.md#valeur), elle, est
[immuable](../debuter/glossaire.md#immuable). `push(xs 4)` donne une **nouvelle**
liste, et `xs = push(xs 4)` la donne au nom `xs`. `xs[0] = 9` aussi donne une nouvelle
liste au nom `xs` : un autre nom qui avait l'ancienne ne change pas (voir
[les pièges](pieges.md)).

Dans votre tableau, n'effacez jamais rien : quand un nom reçoit une nouvelle
valeur, écrivez-la **sur une nouvelle ligne**, dans la même colonne. La
valeur d'un nom est toujours la dernière écrite dans sa colonne.

Et quand le programme se répète, avec une boucle ou une fonction récursive,
on écrit une ligne par **tour**.

## Programme 1 : des noms les uns après les autres

```rythme
prix = 8
quantite = 3
total = prix * quantite
reduction = total // 4
a_payer = total - reduction
print("À payer : {a_payer} €")
```

**Avant de lancer, devinez ce qui s'affiche.** Rappel : `//` est la
division entière, elle garde seulement la partie entière.

Le tableau de suivi, ligne par ligne :

| Ligne | Ce qui se passe | prix | quantite | total | reduction | a_payer |
|-------|-----------------|------|----------|-------|-----------|---------|
| 1 | `prix` reçoit 8 | 8 | | | | |
| 2 | `quantite` reçoit 3 | 8 | 3 | | | |
| 3 | `8 * 3` | 8 | 3 | 24 | | |
| 4 | `24 // 4` | 8 | 3 | 24 | 6 | |
| 5 | `24 - 6` | 8 | 3 | 24 | 6 | 18 |
| 6 | affiche le texte | 8 | 3 | 24 | 6 | 18 |

```sortie
À payer : 18 €
```

À la ligne 6, Rythme remplace `{a_payer}` par la valeur de la colonne
`a_payer` : 18. Regardez l'escalier : ici, chaque ligne donne une valeur à
**un** nouveau nom, et les autres noms gardent la leur.

Essayez : mettez `quantite = 5`. Remplissez d'abord le tableau : `total`
vaut 40, `reduction` 10, et le programme affiche `À payer : 30 €`.

> **À retenir :** une ligne du programme, une ligne du tableau. Pour
> calculer, cherchez la valeur d'un nom dans **sa colonne**, plus haut.

## Programme 2 : une condition

```rythme
temperature = 18
pluie = true

tenue = if temperature >= 25 then "un short"
  else if temperature >= 15 then "un pull"
  else "un manteau"

accessoire = if pluie then " et un parapluie" else ""
print("Aujourd'hui : {tenue}{accessoire}")
```

**Avant de lancer, devinez ce qui s'affiche.**

Pour une [condition](../debuter/glossaire.md#condition), ajoutez deux
colonnes : la **question** posée, et la **réponse**, `true` ou `false`.

| Ligne | Question | Réponse | Ce qui se passe | tenue | accessoire |
|-------|----------|---------|-----------------|-------|------------|
| 1-2 | | | `temperature` = 18, `pluie` = true | | |
| 4 | `18 >= 25` ? | `false` | on passe au `else` | | |
| 5 | `18 >= 15` ? | `true` | on prend `"un pull"` | `"un pull"` | |
| 8 | `pluie` ? | `true` | on prend le texte du `then` | `"un pull"` | `" et un parapluie"` |
| 9 | | | on colle les deux textes | `"un pull"` | `" et un parapluie"` |

```sortie
Aujourd'hui : un pull et un parapluie
```

Les questions sont posées **de haut en bas**, et la première réponse
`true` gagne : la ligne 6 (`"un manteau"`) n'est jamais lue. Les lignes
vides comptent aussi, comme dans votre éditeur.

```text
 18 >= 25 ? ── non ──► 18 >= 15 ? ── oui ──► "un pull"   (on s'arrête là)
     │
    oui
     ▼
 "un short"
```

Essayez : mettez `temperature = 30` et `pluie = false`. Le programme
affiche `Aujourd'hui : un short` : la première question répond `true`, et
`accessoire` vaut le texte vide `""`.

> **À retenir :** pour une condition, écrivez la question et sa réponse
> dans le tableau. Seule la branche choisie est calculée.

## Programme 3 : additionner avec une boucle

Une [boucle](../debuter/glossaire.md#boucle) `for` refait les mêmes lignes
pour **chaque élément** d'une liste. Ici, `total` est comme un panier qu'on
remplit en avançant dans un magasin.

```rythme
achats = [4 10 3 7]
total = 0

for x in achats do
  total += x
end

print("Total : {total}")
```

**Avant de lancer, devinez ce qui s'affiche.**

La boucle fait un tour **par élément**. À chaque tour, `x` prend l'élément
suivant, et `total` reçoit une nouvelle valeur :

| Tour | total (avant) | x | total (après) |
|------|---------------|---|---------------|
| départ | | | 0 |
| 1 | 0 | 4 | 4 |
| 2 | 4 | 10 | 14 |
| 3 | 14 | 3 | 17 |
| 4 | 17 | 7 | 24 |
| fin | | | 24 |

```sortie
Total : 24
```

Le secret d'un bon tableau de boucle : le **total (avant)** d'un tour est le
**total (après)** du tour d'avant. Suivez la flèche :

```text
 0 ──(+4)──► 4 ──(+10)──► 14 ──(+3)──► 17 ──(+7)──► 24
```

Le `print` est après `end`, donc hors de la boucle : il ne se fait qu'une
fois, à la fin.

Quand vous avez compris le tableau, voici la version courte. `sum` fait la
même addition en une ligne :

```rythme
achats = [4 10 3 7]
print(sum(achats))
```

```sortie
24
```

Essayez : remplacez `total = 0` par `total = 100`, comme un porte-monnaie
qui contient déjà 100 €. Le tableau commence à 100, et le programme
affiche `Total : 124`.

> **À retenir :** pour une boucle `for`, une ligne par élément ; la valeur
> de départ d'un tour est toujours le résultat de la ligne d'au-dessus.

## Programme 4 : une fonction appelée deux fois

```rythme
fn ttc(ht) = ht + ht * 20 // 100

livre = ttc(15)
stylo = ttc(5)
print(livre stylo livre + stylo)
```

**Avant de lancer, devinez ce qui s'affiche.** `ttc` ajoute 20 % à un prix.

Une [fonction](../debuter/glossaire.md#fonction) est une petite machine :
on y entre une valeur, elle en ressort une autre. À chaque appel, son
[paramètre](../debuter/glossaire.md#parametre) `ht` prend la valeur donnée,
le temps de l'appel seulement.

```text
 programme                         fonction ttc
 ─────────                         ────────────
 livre = ttc(15)  ── ht = 15 ──►   15 + 15 * 20 // 100
                                   = 15 + 300 // 100
                                   = 15 + 3
                  ◄── 18 ───────   = 18
 stylo = ttc(5)   ── ht = 5 ───►   5 + 5 * 20 // 100
                                   = 5 + 100 // 100
                                   = 5 + 1
                  ◄── 6 ────────   = 6
```

Le tableau de suivi a une colonne pour `ht`. Elle n'a de valeur
**que pendant** un appel :

| Étape | Qui travaille | ht | Calcul | livre | stylo |
|-------|---------------|----|--------|-------|-------|
| 1 | le programme appelle `ttc(15)` | 15 | | | |
| 2 | `ttc` | 15 | `15 + 300 // 100` = 18 | | |
| 3 | retour : `livre` reçoit 18 | | | 18 | |
| 4 | le programme appelle `ttc(5)` | 5 | | 18 | |
| 5 | `ttc` | 5 | `5 + 100 // 100` = 6 | 18 | |
| 6 | retour : `stylo` reçoit 6 | | | 18 | 6 |
| 7 | `print`, avec `18 + 6` = 24 | | | 18 | 6 |

```sortie
18 6 24
```

Les deux appels sont indépendants : le `ht` du premier appel est oublié
avant le second. C'est comme une machine à café : chaque tasse est
préparée à partir de zéro.

Essayez : ajoutez `cahier = ttc(ttc(10))`. Suivez d'abord l'appel du
**dedans** : `ttc(10)` donne 12, puis `ttc(12)` donne `12 + 240 // 100`,
soit 14.

> **À retenir :** à chaque appel, notez la valeur du paramètre, calculez,
> puis rapportez le résultat là où l'appel était écrit.

## Programme 5 : une liste, avec une condition dedans

On compte les élèves reçus (note de 10 ou plus) :

```rythme
notes = [12 7 15 9 10]
recus = 0

for note in notes do
  if note >= 10 then recus += 1
end

print("{recus} reçus sur {len(notes)}")
```

**Avant de lancer, devinez ce qui s'affiche.** Attention à la note 10.

C'est une boucle (programme 3) avec une condition (programme 2) à chaque
tour. Ici, le `if` n'a pas de `else` : quand la réponse est `false`, il ne
fait rien. Le tableau réunit les deux :

| Tour | recus (avant) | note | `note >= 10` ? | recus (après) |
|------|---------------|------|----------------|---------------|
| départ | | | | 0 |
| 1 | 0 | 12 | `true` | 1 |
| 2 | 1 | 7 | `false` | 1 |
| 3 | 1 | 15 | `true` | 2 |
| 4 | 2 | 9 | `false` | 2 |
| 5 | 2 | 10 | `true` | 3 |

```sortie
3 reçus sur 5
```

Au tour 5, `10 >= 10` est vrai : `>=` veut dire « plus grand **ou
égal** ». Avec `>`, l'élève qui a 10 ne serait pas compté.

Quand vous avez compris le tableau, voici la version courte. `count` fait
le même travail en une ligne :

```rythme
notes = [12 7 15 9 10]
print(count(notes fn(n) = n >= 10))
```

```sortie
3
```

Essayez : remplacez `>=` par `>` dans la boucle. Seule la ligne du
tour 5 change dans le tableau (`false`, `recus` reste à 2), et le programme
affiche `2 reçus sur 5`.

> **À retenir :** une condition dans une boucle ajoute une colonne
> « question ? » à chaque tour. Quand la réponse est `false`, le compteur
> garde sa valeur.

## Programme 6 : une boucle while

Une boucle `while` répète ses lignes **tant que** sa condition est vraie.
Vous mettez 30 € de côté chaque mois pour un vélo à 100 € :

```rythme
economies = 0
mois = 0

while economies < 100 do
  economies += 30
  mois += 1
end

print("{mois} mois, {economies} €")
```

**Avant de lancer, devinez ce qui s'affiche.**

La question est posée **avant chaque tour**. Mettez-la en premier dans le
tableau :

| Tour | `economies < 100` ? | economies (après) | mois (après) |
|------|---------------------|-------------------|--------------|
| départ | | 0 | 0 |
| 1 | `0 < 100` : `true` | 30 | 1 |
| 2 | `30 < 100` : `true` | 60 | 2 |
| 3 | `60 < 100` : `true` | 90 | 3 |
| 4 | `90 < 100` : `true` | 120 | 4 |
| fin | `120 < 100` : `false` | 120 | 4 |

```sortie
4 mois, 120 €
```

La question est posée 5 fois, mais il n'y a que 4 tours : la dernière
réponse, `false`, arrête la boucle.

Essayez : remplacez `economies = 0` par `economies = 100`. La première
réponse est déjà `false` : la boucle ne fait aucun tour, et le programme
affiche `0 mois, 100 €`.

> **À retenir :** pour une boucle `while`, écrivez la question et sa réponse
> à chaque tour, sans oublier la dernière, celle qui répond `false`.

## Programme 7 : une fonction récursive

Une fonction [récursive](../debuter/glossaire.md#recursion) s'appelle
elle-même, sur une liste plus courte, jusqu'à la liste vide (voir
[la récursion](recursion.md)). C'est une autre façon de répéter. Voici
l'addition du programme 3, écrite ainsi :

```rythme
fn additionner([] total) = total
fn additionner([x ..reste] total) = additionner(reste total + x)

print(additionner([4 10 3 7] 0))
```

La première définition sert pour `[]`, la liste vide. Dans la seconde,
`[x ..reste]` veut dire : `x` est le premier élément, et `reste` est la liste
de tous les autres.

**Avant de lancer, devinez ce qui s'affiche.**

Pour chaque appel, notez **quelle définition** est choisie, et les valeurs
des paramètres :

| Appel | Liste reçue | total reçu | Définition choisie | x | reste | Appel suivant |
|-------|-------------|------------|--------------------|---|-------|---------------|
| 1 | `[4 10 3 7]` | 0 | `[x ..reste]` | 4 | `[10 3 7]` | `additionner([10 3 7] 4)` |
| 2 | `[10 3 7]` | 4 | `[x ..reste]` | 10 | `[3 7]` | `additionner([3 7] 14)` |
| 3 | `[3 7]` | 14 | `[x ..reste]` | 3 | `[7]` | `additionner([7] 17)` |
| 4 | `[7]` | 17 | `[x ..reste]` | 7 | `[]` | `additionner([] 24)` |
| 5 | `[]` | 24 | `[]` : on s'arrête | | | résultat : 24 |

```sortie
24
```

Comparez avec le programme 3 : la colonne `total` contient exactement les
mêmes nombres. La boucle donne une nouvelle valeur au nom `total` ; la
récursion passe cette valeur à l'appel suivant.

```text
 additionner([4 10 3 7] 0)
   └─► additionner([10 3 7] 4)
         └─► additionner([3 7] 14)
               └─► additionner([7] 17)
                     └─► additionner([] 24)  ──►  24
```

Essayez : appelez `additionner([] 0)`. Le tableau n'a qu'une ligne : la
première définition est choisie tout de suite, et le programme affiche `0`.

> **À retenir :** pour une récursion, une ligne par appel. Notez quelle
> définition est choisie : c'est elle qui décide si l'on continue.

## Faire afficher ses étapes au programme

Votre tableau et le programme ne sont pas d'accord ? Demandez au programme
de montrer ses étapes.

### print, avec des étiquettes

Ajoutez un `print` **avec une étiquette** : le nom de ce que vous
affichez. Un nombre seul, au milieu d'autres, ne dit rien. Dans une boucle,
mettez-le juste avant `end` : il montre les valeurs à la fin de chaque
tour.

```rythme
notes = [12 7 15]
recus = 0

for note in notes do
  if note >= 10 then recus += 1
  print("note = {note}, recus = {recus}")
end

print("À la fin : recus = {recus}")
```

```sortie
note = 12, recus = 1
note = 7, recus = 1
note = 15, recus = 2
À la fin : recus = 2
```

Chaque ligne affichée est une ligne de votre tableau. Comparez-les une par
une : la première qui diffère montre votre erreur.

> **Astuce :** quand vous avez trouvé, enlevez ces `print`. Ils servent à
> chercher, pas à rester.

### debug : afficher sans rien changer

`debug(valeur)` affiche une valeur **et la rend telle quelle**. On peut
donc l'ajouter au milieu d'un calcul sans le casser :

```rythme
prix = 8
total = debug(prix * 3) - 6
print("total = {total}")
```

```sortie
total = 18
```

Le programme affiche aussi, à part, la position du `debug` dans le fichier
(ligne 2, colonne 9) et la valeur :

```text
[debug main.ry:2:9] 24
```

Ce message va sur la **sortie d'erreur**, un canal séparé de l'affichage
normal : il ne se mélange pas aux résultats de votre programme.

### rythme etapes : le calcul complet

`rythme etapes fichier.ry` montre chaque étape de chaque ligne, comme
votre tableau. Avec le programme 1 enregistré dans `courses.ry` :

```text
$ rythme etapes courses.ry
prix = 8

quantite = 3

total = prix * quantite
  → 8 * quantite
  → 8 * 3
  → 24

reduction = total // 4
  → 24 // 4
  → 6

a_payer = total - reduction
  → 24 - reduction
  → 24 - 6
  → 18

print("À payer : {a_payer} €")
  → print("À payer : 18 €")
À payer : 18 €
  → ()
```

Chaque `→` est une étape : un nom remplacé par sa valeur, ou une
opération faite. Pour une seule expression, donnez-la entre guillemets.
Avec le programme 7 dans `addition.ry` :

```text
$ rythme etapes addition.ry "additionner([4 10 3 7] 0)"
additionner([4 10 3 7] 0)
  → additionner([10 3 7] 4)
  → additionner([3 7] 14)
  → additionner([7] 17)
  → additionner([] 24)
  → 24
```

C'est exactement la colonne « Appel suivant » de votre tableau.

Une boucle est suivie **tour par tour**. Avec le programme 3 dans
`total.ry` :

```text
$ rythme etapes total.ry
achats = [4 10 3 7]

total = 0

for x in achats do
  total += x
end
  • x = 4
    → total = 4
  • x = 10
    → total = 14
  • x = 3
    → total = 17
  • x = 7
    → total = 24
  → ()

print("Total : {total}")
  → print("Total : 24")
Total : 24
  → ()
```

Chaque `•` est un tour, avec la valeur de `x`. Dessous, `→ total = 4` donne
la nouvelle valeur du nom : ce sont les colonnes « x » et « total (après) »
de votre tableau. Pour une boucle `while`, le `•` montre la question et sa
réponse, comme `• 120 < 100 → false` à la fin du programme 6.

Le bouton « Étapes » du playground et `:etapes` en mode interactif montrent
les mêmes étapes. Le chapitre [comprendre un calcul étape par
étape](etapes.md) explique toutes les options.

### rythme debug : le débogueur

Un **débogueur** met le programme en pause où vous le demandez, pour regarder
la valeur de chaque nom à ce moment-là. Avec le programme 3 dans
`total.ry`, faisons une pause à la ligne 5, celle de `total += x` :

```text
$ rythme debug total.ry
Débogage de total.ry. Faites une pause quelque part avec `break 12` ou `break fonction`, puis `run` ; `help` liste les commandes.
(debug) break 5
point d'arrêt 1 à total.ry:5
(debug) run
● point d'arrêt 1
→ total.ry:5  niveau principal
  5 |   total += x
(debug) locals
  x = 4
  achats = [4 10 3 7]
  total = 0
(debug) continue
● point d'arrêt 1
→ total.ry:5  niveau principal
  5 |   total += x
(debug) locals
  x = 10
  achats = [4 10 3 7]
  total = 4
(debug) quit
débogueur arrêté
```

Vous tapez ce qui suit `(debug)`. `break 5` choisit la ligne, `run` lance le
programme, `locals` montre les noms et leurs valeurs, `continue` repart
jusqu'à la pause suivante, `quit` arrête tout. À chaque pause, la ligne 5
n'est **pas encore** faite : `x` et `total` sont les colonnes « x » et
« total (avant) » de votre tableau.

`rythme help debug` donne la liste des commandes, et
[déboguer](../debuter/deboguer.md) une méthode pour chercher un bug.

### scan : tous les tours d'un fold

> **Note :** cette partie peut attendre. Lisez-la quand vous connaîtrez
> [fold](fonctionnel.md).

`fold` écrit la boucle du programme 3 en une seule expression : il part de
0, et une petite fonction donne le nouveau total à chaque tour. Remplacez
`fold` par `scan`, et vous obtenez **tous** les totaux, c'est-à-dire la
dernière colonne de votre tableau :

```rythme
achats = [4 10 3 7]
print(fold(achats 0 fn(total x) = total + x))
print(scan(achats 0 fn(total x) = total + x))
```

```sortie
24
[4 14 17 24]
```

> **À retenir :** `print` avec étiquettes pour suivre une boucle, `debug`
> au milieu d'un calcul, `rythme etapes` pour voir un calcul ou une boucle en
> entier, `rythme debug` pour s'arrêter sur une ligne.

## Erreurs fréquentes

Ces erreurs se font **en remplissant le tableau**. Les programmes
ci-dessous montrent ce qui se passe quand on écrit le code avec la même
idée fausse.

### Calculer sans garder le résultat

On pense « à chaque tour, j'ajoute `x` à `total` », et on écrit seulement le
calcul :

```rythme norun
achats = [4 10 3]
total = 0

for x in achats do
  total + x
end

print(total)
```

```text
erreur[E024]: cette ligne calcule une valeur mais n'en fait rien
 --> main.ry:5:3
  |
5 |   total + x
  |   ^^^^^^^^^ cette valeur est perdue
  |
  = aide: pour changer `total`, écrivez `total += x`
  = aide: pour garder la valeur, donnez-lui un nom : `resultat = ...` ; pour l'afficher : `print(...)`.
      Seul sur sa ligne, `x + 1` calcule un résultat que rien ne garde.
  = en savoir plus : `rythme explain E024`
```

`total + x` calcule un nombre, mais ne le donne à personne. Dans le tableau,
la colonne `total` resterait à 0. Seul un `=` remplit une case : écrivez
`total = total + x`, ou plus court, `total += x`.

C'est le sens de la dernière phrase du message : `x + 1` donne un nouveau
nombre, mais rien ne le garde. Le nom `x`, lui, garde sa valeur tant qu'aucun
`=` ne lui en donne une autre.

### Reprendre la valeur de départ au lieu de la dernière

La valeur de départ se donne **avant** la boucle. Dans la boucle, elle
revient à chaque tour :

```rythme
achats = [4 10 3 7]
total = 0

for x in achats do
  total = 0
  total += x
end

print(total)
```

```sortie
7
```

On voulait 24. Ici, chaque tour remet `total` à `0`, puis ajoute `x` : le
résultat est le dernier élément. Le tableau le montre tout de suite : la
colonne « total (avant) » ne sert jamais. Enlevez le `total = 0` de la
boucle, et gardez celui d'avant.

### Oublier un tour, ou en compter un de trop

`1..5` contient **5** nombres : 1 et 5 compris. Mais `slice(liste 1 3)`
s'arrête **avant** la position 3, et les positions commencent à 0.

```rythme
print(len(1..5) 1..5)
print(slice([10 20 30 40] 1 3))
```

```sortie
5 [1 2 3 4 5]
[20 30]
```

Avant de remplir le tableau, écrivez la liste en entier, et numérotez ses
positions à partir de 0. Comptez les lignes à la fin : il doit y en avoir
une par élément.

### Confondre ce qui est affiché et ce qui est rendu

`print` **affiche** un texte, mais ce qu'il **rend** est `()`, la valeur
« rien d'intéressant ».

```rythme
x = print("bonjour")
print(x)
```

```sortie
bonjour
()
```

Dans le tableau, gardez deux choses séparées : la colonne de la valeur, et
ce qui apparaît à l'écran.

## Testez-vous

**Question 1 :** remplissez le tableau de ce programme. Qu'affiche-t-il ?

```rythme
a = 5
b = a * 2
c = b - a
print(a + b + c)
```

> **Réponse**
>
> | Ligne | a | b | c |
> |-------|---|---|---|
> | 1 | 5 | | |
> | 2 | 5 | 10 | |
> | 3 | 5 | 10 | 5 |
>
> Il affiche `20` : 5 + 10 + 5.

**Question 2 :** qu'affiche cette boucle ? Faites le tableau des tours.
(`produit *= x` veut dire `produit = produit * x`.)

```rythme
produit = 1

for x in [2 3 4] do
  produit *= x
end

print(produit)
```

> **Réponse**
>
> | Tour | produit (avant) | x | produit (après) |
> |------|-----------------|---|-----------------|
> | départ | | | 1 |
> | 1 | 1 | 2 | 2 |
> | 2 | 2 | 3 | 6 |
> | 3 | 6 | 4 | 24 |
>
> Elle affiche `24`. On part de 1, pas de 0 : avec 0, tout serait
> multiplié par zéro.

**Question 3 :** avec `fn f(n) = if n > 3 then n - 3 else n + 3`, que vaut
`f(f(2))` ?

> **Réponse**
>
> On commence par l'appel du dedans. `f(2)` : la question `2 > 3` répond
> `false`, donc 2 + 3 = 5. Puis `f(5)` : `5 > 3` répond `true`, donc
> 5 - 3 = 2. Le résultat est `2`.

## En résumé

- Pour comprendre un programme, jouez l'ordinateur : une ligne de code, une
  ligne du tableau de suivi.
- Devinez la sortie **avant** de lancer, puis comparez : l'écart montre ce
  qu'il reste à comprendre.
- Quand un nom reçoit une nouvelle valeur (`total += x`), écrivez-la sur une
  nouvelle ligne : la dernière valeur de la colonne est la bonne.
- Pour une boucle ou une récursion, une ligne par tour ou par appel ; la
  valeur de départ est celle de la ligne d'au-dessus.
- Pour une boucle `while`, écrivez aussi la dernière question, celle qui
  répond `false`.
- `print` avec des étiquettes, `debug`, `rythme etapes` et `rythme debug`
  montrent les étapes du programme.

Suite : [les pièges du débutant en Rythme](pieges.md).
