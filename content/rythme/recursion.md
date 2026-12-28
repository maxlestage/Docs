# La récursion

Une fonction peut s'appeler elle-même : c'est la récursion, un autre outil que les boucles pour répéter, et cette page montre comment l'écrire et quand la choisir.

> **Objectifs :**
>
> - vous saurez ce qu'est une fonction récursive, et pourquoi elle s'arrête ;
> - vous saurez écrire un cas de base et un cas récursif ;
> - vous saurez parcourir une liste avec le motif `[x ..reste]` ;
> - vous saurez utiliser un accumulateur pour aller aussi loin que vous voulez ;
> - vous saurez quand choisir la récursion, et quand une boucle est plus simple.

## Boucle ou récursion ?

Pour répéter, vous connaissez déjà plusieurs outils :

- la [boucle](../debuter/glossaire.md#boucle) `for`, pour chaque élément d'une
  liste, et la boucle `while`, tant qu'une condition est vraie (voir
  [les boucles](boucles.md)) ;
- les fonctions de listes, `map`, `filter`, `sum`, `fold`, vues dans
  [penser fonctionnel](fonctionnel.md).

En voici un autre : la [récursion](../debuter/glossaire.md#recursion), une
fonction qui s'appelle elle-même.

Elle ne remplace pas les boucles. Pour compter ou parcourir une simple liste,
une boucle est presque toujours plus facile à lire. La récursion devient
précieuse quand un problème contient **le même problème, en plus petit** : un
dossier qui contient des dossiers, une famille, une définition de
mathématiques.

Les premiers exemples de cette page sont petits exprès : ils servent à
comprendre le mécanisme. Quand une boucle ferait mieux, nous le dirons.

## Une fonction qui s'appelle elle-même

Pensez aux poupées russes. Pour arriver à la plus petite, vous ouvrez une
poupée ; à l'intérieur, il y a une poupée un peu plus petite, que vous
ouvrez de la même façon ; et ainsi de suite, jusqu'à la poupée qui ne
s'ouvre pas.

```rythme
fn ouvrir(0) = print("la plus petite poupée !")
fn ouvrir(n)
  print("j'ouvre la poupée {n}")
  ouvrir(n - 1)
end

ouvrir(3)
```

```sortie
j'ouvre la poupée 3
j'ouvre la poupée 2
j'ouvre la poupée 1
la plus petite poupée !
```

`ouvrir(3)` affiche une ligne, puis appelle `ouvrir(2)`, qui appelle
`ouvrir(1)`, qui appelle `ouvrir(0)`. Là, la première définition
s'applique, et tout s'arrête.

## Cas de base et cas récursif

Toute fonction récursive a deux parties :

- le **cas de base** : la situation si simple qu'on connaît la réponse
  sans s'appeler (la poupée qui ne s'ouvre pas) ;
- le **cas récursif** : on fait un petit pas, puis on s'appelle sur un
  problème **plus petit**.

Le cas récursif doit toujours se rapprocher du cas de base. Sinon, la
fonction ne s'arrête jamais.

```rythme
fn decompte(0) = print("Décollage !")
fn decompte(n)
  print(n)
  decompte(n - 1)
end

decompte(3)
```

```sortie
3
2
1
Décollage !
```

Ici, `n - 1` rapproche de 0 à chaque appel.

Pour un simple décompte, une boucle `while` est tout aussi claire, et n'a pas
besoin de fonction :

```rythme
n = 3

while n > 0 do
  print(n)
  n -= 1
end

print("Décollage !")
```

```sortie
3
2
1
Décollage !
```

Comparez les deux : dans la boucle, c'est le nom `n` qui reçoit une nouvelle
valeur à chaque tour ; dans la récursion, rien ne change, chaque appel a son
propre `n`.

## Une définition par cas

La récursion se lit comme une définition de mathématiques. La factorielle
de `n` (notée `n!`) est le produit `1 × 2 × ... × n` :

- `0!` vaut 1 ;
- `n!` vaut `n × (n - 1)!`.

En Rythme, on écrit exactement cela, une ligne par cas :

```rythme
fn factorielle(0) = 1
fn factorielle(n) = n * factorielle(n - 1)

print(factorielle(5) factorielle(20))
```

```sortie
120 2432902008176640000
```

Les définitions sont essayées **dans l'ordre** (voir
[les fonctions](fonctions.md#definir-par-cas)) : le cas de base vient donc
en premier. La même idée donne la puissance :

```rythme
fn puissance(x 0) = 1
fn puissance(x n) = x * puissance(x n - 1)

print(puissance(2 10) puissance(3 4))
```

```sortie
1024 81
```

## Parcourir une liste

Une liste se découpe naturellement en deux morceaux : son premier élément,
et **le reste**, qui est lui-même une liste, plus courte. Le motif
`[x ..reste]` fait ce découpage. Le cas de base est la liste vide `[]`.

```rythme
fn longueur([]) = 0
fn longueur([_ ..reste]) = 1 + longueur(reste)

fn somme([]) = 0
fn somme([x ..reste]) = x + somme(reste)

print(longueur([4 8 15]) somme([4 8 15]))
```

```sortie
3 27
```

Lisez `somme` à voix haute : « la somme d'une liste vide est 0 ; la somme
d'une liste qui commence par `x` est `x` plus la somme du reste ».

Une fonction récursive peut aussi construire une nouvelle liste :

```rythme
fn doubler([]) = []
fn doubler([x ..reste]) = [x * 2 ..doubler(reste)]

fn positifs([]) = []
fn positifs([x ..reste]) if x > 0 = [x ..positifs(reste)]
fn positifs([_ ..reste]) = positifs(reste)

print(doubler([1 2 3]) positifs([3 -1 4 -5]))
```

```sortie
[2 4 6] [3 4]
```

`positifs` utilise une garde, `if x > 0` : on garde `x` seulement s'il est
positif. Le motif `[x ..reste]` est détaillé dans
[le filtrage par motif](pattern-matching.md).

> **Note :** ces quatre fonctions existent déjà dans Rythme : `len`, `sum`,
> `map` et `filter`. Nous les réécrivons ici pour apprendre ; dans vos
> programmes, utilisez celles de Rythme.

## Regarder le calcul pas à pas

`rythme etapes` montre chaque étape d'un calcul (voir
[rythme etapes](etapes.md)). Avec ce fichier `f.ry` :

```rythme
fn factorielle(0) = 1
fn factorielle(n) = n * factorielle(n - 1)
print(factorielle(3))
```

```sh
rythme etapes f.ry
```

```text
print(factorielle(3))
  → print(3 * factorielle(2))
  → print(3 * (2 * factorielle(1)))
  → print(3 * (2 * (1 * factorielle(0))))
  → print(3 * (2 * (1 * 1)))
  → print(3 * (2 * 1))
  → print(3 * 2)
  → print(6)
6
  → ()
```

On voit les multiplications **en attente** s'empiler vers la droite, puis
se calculer une fois le cas de base atteint. Chaque appel attend la réponse
du suivant : c'est la [pile](../debuter/glossaire.md#pile-et-tas) des
appels.

## Les accumulateurs

Cette pile a une limite. Avec une liste d'un million d'éléments, `somme`
attendrait un million de réponses à la fois : c'est trop (voir les erreurs
fréquentes plus bas).

La solution : porter le résultat **avec soi**, dans un paramètre de plus,
l'**accumulateur**. C'est comme compter des moutons en gardant le total dans
sa tête, au lieu de noter chaque mouton sur une pile de papiers.

```rythme
fn somme([] total) = total
fn somme([x ..reste] total) = somme(reste total + x)

print(somme([4 8 15] 0))
print(somme(1..1000000 0))
```

```sortie
27
500000500000
```

Le calcul pas à pas montre la différence : rien n'attend plus, le total
avance à chaque appel.

```text
somme([1 2 3] 0)
  → somme([2 3] 1)
  → somme([3] 3)
  → somme([] 6)
  → 6
```

## Les appels terminaux

Pourquoi l'accumulateur marche-t-il si loin ? Parce que l'appel
`somme(reste total + x)` est la **toute dernière chose** que fait la
fonction. C'est un **appel terminal** : Rythme n'a rien à retenir, et il
peut répéter cet appel des millions de fois sans remplir la pile.

| Écriture | Appel terminal ? | Pourquoi |
|----------|------------------|----------|
| `x + somme(reste)` | non | il reste à faire `x + ...` après l'appel |
| `n * factorielle(n - 1)` | non | il reste la multiplication |
| `somme(reste total + x)` | oui | rien ne se passe après l'appel |
| `if n == 0 then 1 else compte(n - 1)` | oui | l'appel est le résultat d'une branche |

Pour ne pas obliger l'utilisateur à donner le 0 de départ, cachez
l'accumulateur dans une petite fonction :

```rythme
fn somme_depuis([] total) = total
fn somme_depuis([x ..reste] total) = somme_depuis(reste total + x)
fn somme(liste) = somme_depuis(liste 0)

print(somme([1 2 3]))
```

```sortie
6
```

## Là où la récursion est la meilleure : les arbres

Un dossier contient des dossiers, qui contiennent des dossiers... On appelle
cela un **arbre**. Une seule boucle ne suffit pas, car on ne sait pas d'avance
combien il y a de niveaux. Avec la récursion, c'est court : montrer un
dossier, c'est afficher son nom, puis montrer chacun de ses sous-dossiers.

```rythme
photos = {nom: "photos" dossiers: [
  {nom: "été" dossiers: [{nom: "plage" dossiers: []} {nom: "montagne" dossiers: []}]}
  {nom: "hiver" dossiers: []}
]}

fn montrer(dossier marge)
  print(marge + dossier.nom)
  for d in dossier.dossiers do montrer(d marge + "  ")
end

fn compter(dossier) = 1 + sum(map(dossier.dossiers compter))

montrer(photos "")
print(compter(photos))
```

```sortie
photos
  été
    plage
    montagne
  hiver
5
```

Le cas de base est caché dans la liste : un dossier sans sous-dossiers a une
liste vide, la boucle `for` ne fait alors aucun tour, et la fonction ne
s'appelle plus. Vous voyez aussi que boucle et récursion travaillent très bien
ensemble.

`marge` grandit de deux espaces à chaque niveau : c'est ce qui décale les
noms vers la droite.

## Quand une boucle est plus simple

Avant d'écrire une fonction récursive, demandez-vous si un outil plus simple
suffit :

| Vous voulez... | Le plus simple |
|----------------|----------------|
| faire quelque chose pour chaque élément | `for x in liste do ... end` |
| répéter tant qu'une condition est vraie | `while condition do ... end` |
| vous arrêter dès que vous avez trouvé | `break` ou `return` dans une boucle, ou `find` |
| transformer chaque élément | `map(liste f)` |
| garder certains éléments | `filter(liste f)` |
| additionner | `sum(liste)` |
| combiner tout en une valeur | `fold(liste depart f)` |
| parcourir un arbre | une fonction récursive |
| écrire une définition mathématique par cas | une fonction récursive |

La somme de ce chapitre, sans récursion :

```rythme
total = 0
for x in 1..1000000 do total += x
print(total)

print(sum(1..1000000))
```

```sortie
500000500000
500000500000
```

Pas de cas de base à oublier, pas d'accumulateur à transmettre, et aucune
limite de taille. Pour une simple liste, choisissez `sum`, `map`, `filter` ou
une boucle.

## Erreurs fréquentes

### Oublier le cas de base

```rythme norun
fn factorielle(n) = n * factorielle(n - 1)
print(factorielle(5))
```

```text
erreur[E014]: trop d'appels imbriqués (898779 appels en cours)
 --> main.ry:1:25
  |
1 | fn factorielle(n) = n * factorielle(n - 1)
  |                         ^^^^^^^^^^^^^^^^^^ cet appel va trop loin
  |
  = aide: une fonction récursive qui ne s'arrête jamais ? Vérifiez qu'elle atteint toujours un cas de base.
      Sinon, utilisez une boucle, qui n'a pas de limite :
        total = 0
        for x in xs do total += x
      ou faites de l'appel récursif la dernière chose que fait la fonction, avec un accumulateur :
        fn somme([] acc) = acc
        fn somme([x ..reste] acc) = somme(reste acc + x)
  = appels en cours (le plus récent d'abord) :
      dans `factorielle` (×40) appelée en main.ry:1:25
      … et 898739 autres appels
  = en savoir plus : `rythme explain E014`
```

Sans cas de base, `factorielle` descend à 4, 3, ..., 0, -1, -2... sans fin.
Ajoutez `fn factorielle(0) = 1` **avant** la ligne générale. (Le nombre
d'appels en cours varie selon la machine.)

### Mettre le cas de base en dernier

```rythme norun
fn factorielle(n) = n * factorielle(n - 1)
fn factorielle(0) = 1
print(factorielle(5))
```

```text
avertissement[W004]: cette définition de `factorielle` ne peut jamais être utilisée
 --> main.ry:2:1
  |
2 | fn factorielle(0) = 1
  | ^^^^^^^^^^^^^^^^^
  |
1 | fn factorielle(n) = n * factorielle(n - 1)
  | ----------------- cette définition accepte déjà tous les arguments
  |
  = aide: les définitions sont essayées dans l'ordre : mettez la plus générale en dernier
```

Puis le programme s'arrête avec la même erreur E014. `n` accepte tous les
nombres, 0 compris : le cas `0` n'est jamais atteint. Échangez les deux
lignes.

### Oublier les deux points devant le reste

```rythme norun
fn somme([]) = 0
fn somme([x reste]) = x + somme(reste)
print(somme([1 2 3]))
```

```text
avertissement[W002]: `somme` ne traite pas tous les arguments possibles
 --> main.ry:1:4
  |
1 | fn somme([]) = 0
  |    ^^^^^
  |
  = note: non traité : `[_ _ _ ..]`
  = aide: ajoutez une définition pour ce cas, comme `fn somme([_ _ _ ..]) = ...`

erreur[E006]: aucune définition de `somme` n'accepte ces arguments : somme([1 2 3])
 --> main.ry:3:7
  |
3 | print(somme([1 2 3]))
  |       ^^^^^^^^^^^^^^ appelée ici
  |
1 | fn somme([]) = 0
  | ------------ ne correspond pas
  |
2 | fn somme([x reste]) = x + somme(reste)
  | ------------------- ne correspond pas
  |
  = aide: ajoutez une définition qui traite ce cas, par exemple une qui se termine par un simple nom ou `_`
  = en savoir plus : `rythme explain E006`
```

`[x reste]` veut dire « une liste d'exactement deux éléments ». Pour « le
premier, puis tout le reste », écrivez `[x ..reste]`.

## Testez-vous

**Question 1 :** quelles sont les deux parties de toute fonction
récursive ?

> **Réponse**
>
> Le cas de base, qui répond sans s'appeler, et le cas récursif, qui
> s'appelle sur un problème plus petit.

**Question 2 :** cet appel est-il terminal ?

```rythme
fn compter([]) = 0
fn compter([_ ..reste]) = 1 + compter(reste)
```

> **Réponse**
>
> Non : après l'appel `compter(reste)`, il reste à ajouter 1. Avec un
> accumulateur, `fn compter([_ ..reste] n) = compter(reste n + 1)` est
> terminal.

**Question 3 :** que vaut `f([1 2 3])` avec ces définitions ?

```rythme
fn f([]) = []
fn f([x ..reste]) = [..f(reste) x]
```

> **Réponse**
>
> `[3 2 1]` : chaque élément est remis à la fin, la liste est donc
> retournée (comme `reverse`).

## En résumé

- Une fonction récursive s'appelle elle-même, sur un problème plus petit.
- Il faut un cas de base, écrit en premier, et un cas récursif qui se
  rapproche du cas de base.
- `[x ..reste]` découpe une liste en son premier élément et le reste ;
  `[]` est le cas de base.
- Un accumulateur rend l'appel terminal : la fonction peut alors s'appeler
  des millions de fois.
- Pour une simple liste ou un compteur, une boucle, `map` ou `sum` sont plus
  simples ; pour un arbre, la récursion est le bon outil.
- `rythme etapes` montre le calcul pas à pas.

Suite : [Vos propres types et match](types.md)
