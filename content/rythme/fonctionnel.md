# Penser fonctionnel

Cette page explique la façon de penser de Rythme : des valeurs que l'on ne modifie pas, des enchaînements de fonctions avec `|>` ou des points, et le bon choix entre une boucle et une fonction de liste.

> **Objectifs :**
>
> - vous saurez pourquoi une fonction de Rythme ne modifie jamais ce qu'elle reçoit ;
> - vous saurez enchaîner des étapes avec `|>` ou avec des points ;
> - vous saurez donner une petite fonction `fn(x) = ...` à une autre fonction ;
> - vous saurez choisir entre une boucle et `map`, `filter`, `fold`, `find`... ;
> - vous saurez garder un total, dans une boucle ou avec `fold`.

## Des valeurs qui ne changent pas

Une fonction de Rythme ne modifie jamais ce qu'elle reçoit. Elle donne une
**nouvelle** valeur :

```rythme
nombres = [3 1 2]
tries = sort(nombres)
print(nombres tries)
```

```sortie
[3 1 2] [1 2 3]
```

`sort` n'a pas touché à `nombres`. Si vous voulez garder la liste triée sous
le même nom, donnez au **nom** la nouvelle valeur :

```rythme
nombres = [3 1 2]
nombres = sort(nombres)
nombres = push(nombres 4)
print(nombres)
```

```sortie
[1 2 3 4]
```

Le nom change, la valeur jamais. C'est comme une étiquette : on peut la
décoller d'une boîte et la coller sur une autre, mais la première boîte reste
comme elle était. C'est vrai aussi quand vous changez une seule partie :
`nombres[0] = 9` donne au nom `nombres` une nouvelle liste, et un autre nom de
l'ancienne liste ne change pas.

C'est plus simple à suivre : quand vous donnez une liste à une fonction, vous
êtes sûr de la retrouver intacte. Et une fonction qui ne regarde que ses
arguments donne toujours le même résultat, comme une touche de calculatrice :
`√9` vaut 3 aujourd'hui, demain, et dans n'importe quel ordre.

C'est ce qu'on appelle la **programmation fonctionnelle** : on construit un
programme en assemblant des fonctions, qui reçoivent une valeur et en donnent
une nouvelle.

## Enchaîner avec |>

`|>` se lit « puis ». `x |> f` veut dire `f(x)`. Et `x |> f(a)` veut dire
`f(x a)` : la valeur devient le **premier argument**. On lit alors le
calcul dans l'ordre où il se fait :

```rythme
resultat = [1 2 3 4 5 6]
  |> filter(is_even)
  |> map(fn(x) = x * x)
  |> sum

print(resultat)
```

```sortie
56
```

Étape par étape : `[1 2 3 4 5 6]`, puis on garde les pairs
`[2 4 6]`, puis on les met au carré `[4 16 36]`, puis on additionne :
56. Sans `|>`, il faudrait lire à l'envers : `sum(map(filter(...) ...))`.

## Enchaîner avec des points

Le même calcul, avec des appels en style méthode.
Chaque ligne qui commence par `.` continue la précédente :

```rythme
resultat = [1 2 3 4 5 6]
  .filter(is_even)
  .map(fn(x) = x * x)
  .sum

print(resultat)
```

```sortie
56
```

`xs.filter(f)` et `xs |> filter(f)` veulent dire la même chose. Choisissez le
style que vous préférez, et gardez-le dans tout votre programme.

## Donner une petite fonction

`map` et `filter` ont besoin de savoir **quoi faire** de chaque élément. Vous
le leur dites avec une fonction. Il y a deux façons :

- une fonction sans nom, `fn(x) = ...`, écrite sur place, quand le calcul est
  court ;
- le nom d'une fonction, sans parenthèses, quand elle existe déjà ou quand
  elle mérite un nom.

```rythme
fn prix_solde(prix) = prix - prix * 20 // 100

prix = [50 120 80]
print(prix.map(fn(p) = p + 5))
print(prix.map(prix_solde))
```

```sortie
[55 125 85]
[40 96 64]
```

Dans `fn(p) = p + 5`, `p` est le nom que vous donnez à l'élément reçu : 50,
puis 120, puis 80.

## map, filter et reject

- `map` transforme chaque élément ;
- `filter` garde ceux pour lesquels la fonction répond `true` ;
- `reject` enlève ceux pour lesquels la fonction répond `true`.

```rythme
mots = ["chat" "éléphant" "rat" "girafe"]
print(mots.map(fn(m) = m.upper))
print(mots.filter(fn(m) = len(m) > 3))
print(mots.reject(fn(m) = len(m) > 3))
```

```sortie
["CHAT" "ÉLÉPHANT" "RAT" "GIRAFE"]
["chat" "éléphant" "girafe"]
["rat"]
```

Pensez à une passoire : `filter` garde ce qui reste dans la passoire,
`reject` garde ce qui passe à travers.

## Tout réunir avec fold

`fold(liste depart f)` parcourt la liste en gardant un **accumulateur**,
une valeur qui grossit à chaque élément. `f` reçoit l'accumulateur et
l'élément, et donne le nouvel accumulateur :

```rythme
total = fold([1 2 3 4] 0 fn(acc x) = acc + x)
plus_long = ["kiwi" "banane" "figue"].fold("" fn(meilleur m) = if len(m) > len(meilleur) then m else meilleur)
print(total plus_long)
```

```sortie
10 banane
```

Pour `total`, l'accumulateur vaut 0 au départ, puis 0 + 1 = 1, puis
1 + 2 = 3, puis 3 + 3 = 6, puis 6 + 4 = 10. `scan` montre ces étapes :

```rythme
print(scan([1 2 3 4] 0 fn(acc x) = acc + x))
```

```sortie
[1 3 6 10]
```

`fold` sert quand aucune fonction plus simple n'existe. Pour ces deux calculs,
`sum([1 2 3 4])` et `max_by(["kiwi" "banane" "figue"] len)` font déjà le travail.

## Boucle ou fonction de liste

Rythme a des boucles, `for` et `while` (voir [les boucles](boucles.md)), et
des fonctions de listes. Posez-vous une question : voulez-vous **faire**
quelque chose, ou **calculer** une valeur ?

- Pour faire quelque chose à chaque élément, comme l'afficher, écrivez une
  boucle `for`.
- Pour calculer une valeur à partir d'une liste, une fonction de liste est
  plus courte, et son nom dit ce qu'elle fait.

| Vous voulez... | Écrivez |
|----------------|---------|
| afficher chaque élément | `for x in xs do print(x)` |
| une nouvelle liste, élément par élément | `map` |
| garder ou enlever certains éléments | `filter`, `reject` |
| additionner | `sum` |
| compter | `count` |
| chercher | `find`, `any`, `all` |
| prendre le début de la liste | `take_while` |
| un autre calcul sur toute la liste | `fold`, ou une boucle `for` |
| répéter tant qu'une condition est vraie | `while` |

```rythme
nombres = [4 8 15 16 23 42]
print(find(nombres is_odd) any(nombres fn(x) = x > 40) all(nombres fn(x) = x > 0))
print(take_while(nombres is_even) count(nombres is_even))
```

```sortie
Some(15) true true
[4 8] 4
```

- `find` donne le premier élément qui convient, dans une `Option` ;
- `any` répond `true` si **au moins un** élément convient, `all` si **tous**
  conviennent ;
- `take_while` prend les éléments tant qu'ils conviennent, puis s'arrête ;
- `count` compte ceux qui conviennent.

## Garder un total dans une boucle

Voici la même somme, écrite de trois façons :

```rythme
prix = [12 5 8]

total = 0

for p in prix do
  total += p
end

print(total)

print(fold(prix 0 fn(acc p) = acc + p))
print(sum(prix))
```

```sortie
25
25
25
```

- La boucle donne une nouvelle valeur au nom `total` à chaque tour : 0, puis
  12, puis 17, puis 25.
- `fold` fait le même chemin : l'accumulateur `acc` joue le rôle de `total`.
- `sum` est la plus courte, et la plus claire.

> **Astuce :** quand une fonction toute prête existe, préférez-la. Sinon,
> prenez la forme que vous lisez le plus facilement : la boucle est un très
> bon choix, surtout si le calcul tient sur plusieurs lignes.

## Une boucle tant que

Parfois, il n'y a pas de liste, et on ne sait pas combien de tours il faudra.
C'est le travail de `while`. Voici la suite de Collatz : tant que `n` ne vaut
pas 1, on le divise par 2 s'il est pair, sinon on calcule `3 * n + 1`. On
compte les étapes :

```rythme
n = 27
etapes = 0

while n != 1 do
  n = if is_even(n) then n // 2 else 3 * n + 1
  etapes += 1
end

print(etapes)
```

```sortie
111
```

À chaque tour, `n` et `etapes` reçoivent une nouvelle valeur. Quand `n` vaut
1, la condition `n != 1` est fausse et la boucle s'arrête.

Il existe encore un autre outil pour répéter, la
[récursion](../debuter/glossaire.md#recursion) : une fonction qui s'appelle
elle-même. C'est le sujet du [chapitre suivant](recursion.md).

## Erreurs fréquentes

### Oublier fn dans map

```rythme norun
print([1 2 3] |> map(x * 2))
```

```text
erreur[E003]: nom inconnu `x`
 --> main.ry:1:22
  |
1 | print([1 2 3] |> map(x * 2))
  |                      ^ non défini
  |
  = aide: `map` attend une fonction : `fn(x) = x * 2`
  = en savoir plus : `rythme explain E003`
```

`map` attend une **fonction**, pas un calcul. Écrivez
`map(fn(x) = x * 2)`.

### Mettre les arguments de fold dans le désordre

```rythme norun
total = fold([1 2 3] fn(acc x) = acc + x 0)
print(total)
```

```text
erreur[E005]: `fold` attend une fonction comme argument 3, mais a reçu Int 0
 --> main.ry:1:42
  |
1 | total = fold([1 2 3] fn(acc x) = acc + x 0)
  |                                          ^ mauvaise sorte de valeur
  |
  = aide: utilisation : `fold(list start f)`
  = en savoir plus : `rythme explain E005`
```

L'ordre est : la liste, la valeur de départ, puis la fonction.
`fold([1 2 3] 0 fn(acc x) = acc + x)`.

### Un filtre qui ne répond pas true ou false

```rythme norun
print([1 2 3].filter(fn(x) = x % 2))
```

```text
erreur[E005]: la fonction donnée à `filter` doit renvoyer true ou false, mais elle a renvoyé une valeur de type Int
 --> main.ry:1:22
  |
1 | print([1 2 3].filter(fn(x) = x % 2))
  |                      ^^^^^^^^^^^^^ renvoie une valeur de type Int
  |
  = aide: utilisation : `filter(list f)`
  = en savoir plus : `rythme explain E005`
```

En Python, `1` compte comme vrai. Pas en Rythme : posez une vraie question,
`x % 2 == 1`.

### Calculer juste après un enchaînement

```rythme norun
print([1 2 3] |> sum + 1)
```

```text
erreur[E001]: `+` ne peut pas suivre directement une étape `|>`
 --> main.ry:1:22
  |
1 | print([1 2 3] |> sum + 1)
  |                      ^
  |
  = aide: `|>` passe après les calculs : mettez l'enchaînement entre parenthèses,
      comme `(x |> f) + 1`, ou continuez-le avec une fonction : `x |> f |> fn(v) = v + 1`
  = en savoir plus : `rythme explain E001`
```

Mettez l'enchaînement entre parenthèses : `([1 2 3] |> sum) + 1`.

## Testez-vous

**Question 1 :** réécrivez `upper(trim("  salut "))` avec `|>`.

> **Réponse**
>
> `"  salut " |> trim |> upper`. On lit dans l'ordre : d'abord `trim`,
> puis `upper`.

**Question 2 :** que vaut `fold([2 3 4] 1 fn(acc x) = acc * x)` ?

> **Réponse**
>
> `24` : 1 × 2 = 2, puis 2 × 3 = 6, puis 6 × 4 = 24.

**Question 3 :** quelle fonction remplace une boucle qui cherche le premier
nombre négatif d'une liste ?

> **Réponse**
>
> `find(liste fn(x) = x < 0)`. Elle donne `Some(nombre)`, ou `None` s'il
> n'y en a pas.

## En résumé

- Une fonction ne modifie jamais ce qu'elle reçoit : elle donne une
  nouvelle valeur, que vous pouvez ranger sous le même nom.
- `x |> f(a)` veut dire `f(x a)` : on lit le calcul dans l'ordre.
- `fn(x) = ...` est une petite fonction sans nom, que l'on donne à `map` ou
  à `filter`.
- Pour calculer une valeur à partir d'une liste : `map`, `filter`, `sum`,
  `find`, `count`, `fold`.
- Pour faire quelque chose à chaque élément : `for` ; pour répéter « tant
  que » : `while`.

Suite : [La récursion](recursion.md)
