# Les boucles

Cette page montre comment répéter une action avec `for` et `while`, garder un total, et calculer une nouvelle liste avec `map`.

> **Objectifs :**
>
> - vous saurez répéter une action pour chaque élément d'une liste avec `for`, et numéroter les éléments ;
> - vous saurez garder un total pendant une boucle avec `total += x` ;
> - vous saurez répéter « tant que » une condition est vraie avec `while` ;
> - vous saurez quitter une boucle avec `break`, et passer au tour suivant avec `continue` ;
> - vous saurez calculer une nouvelle liste avec `map`, et choisir entre ces outils.

Ce chapitre suit [les conditions](conditions-boucles.md) : vous savez choisir avec `if` et `match`, vous allez maintenant apprendre à répéter une action.

## Répéter avec for

Imaginez qu'on vous demande d'afficher chaque article d'une liste de courses. Écrire
un `print` par article serait long et pénible. Une **boucle** `for` fait ce travail à
votre place :

```rythme
for article in ["pain" "lait" "riz"] do
  print("À acheter : {article}")
end

print("Fini !")
```

```sortie
À acheter : pain
À acheter : lait
À acheter : riz
Fini !
```

Ligne par ligne :

- `for article in [...] do` se lit « pour chaque article de la liste, fais ceci » ;
- au premier tour, `article` vaut `"pain"` ; au deuxième, `"lait"` ; au troisième,
  `"riz"` ;
- la ligne décalée est le **corps** de la boucle : elle est exécutée à chaque tour ;
- `end` ferme la boucle. `print("Fini !")` est après : il est exécuté une seule fois.

Vous choisissez le nom qui suit `for`. Prenez un mot qui dit ce qu'est un élément :
`article`, `note`, `prenom`...

Quand le corps tient en une seule instruction, écrivez-la sur la même ligne, après
`do`. Il n'y a alors pas de `end` :

```rythme
for nom in ["Ada" "Alan"] do print("Bonjour, {nom} !")
```

```sortie
Bonjour, Ada !
Bonjour, Alan !
```

**À vous :** écrivez un programme qui affiche « J'aime … » pour chaque fruit de la
liste `["la pomme" "la poire" "le kiwi"]`.

> **Solution**
>
> ```rythme
> for fruit in ["la pomme" "la poire" "le kiwi"] do
>   print("J'aime {fruit}")
> end
> ```
>
> ```sortie
> J'aime la pomme
> J'aime la poire
> J'aime le kiwi
> ```

## Numéroter avec enumerate

Vous voulez parfois numéroter ce que vous parcourez, comme les étapes d'une recette
ou une liste de courses numérotée.

`enumerate` donne chaque élément avec sa position, à partir de 0. La boucle reçoit
alors deux noms, entre crochets : la position, puis l'élément.

```rythme
for [i article] in enumerate(["pain" "lait" "œufs"]) do
  print("{i + 1}. {article}")
end
```

```sortie
1. pain
2. lait
3. œufs
```

Ligne par ligne :

- au premier tour, `i` vaut 0 et `article` vaut `"pain"` ; au deuxième, 1 et
  `"lait"` ; au troisième, 2 et `"œufs"` ;
- `print` affiche `i + 1` pour que la liste commence à 1, comme on compte d'habitude.

## Compter avec un intervalle

Pour répéter un nombre de fois connu, parcourez un **intervalle**. `1..3` est la
liste des nombres de 1 à 3, les deux bouts compris : `[1 2 3]`.

```rythme
for i in 1..3 do
  print("Tour numéro {i}")
end
```

```sortie
Tour numéro 1
Tour numéro 2
Tour numéro 3
```

**À vous :** affichez la table de 5, de `5 x 1 = 5` à `5 x 4 = 20`.

> **Solution**
>
> ```rythme
> for n in 1..4 do
>   print("5 x {n} = {5 * n}")
> end
> ```
>
> ```sortie
> 5 x 1 = 5
> 5 x 2 = 10
> 5 x 3 = 15
> 5 x 4 = 20
> ```

### De 2 en 2, ou à l'envers

Un intervalle compte de 1 en 1, en montant. `step_by(liste n)` garde un élément sur
`n`, et `reverse(liste)` retourne la liste :

```rythme
print(step_by(0..10 2))
print(reverse(1..5))
for n in reverse(1..3) do print(n)
print("Décollage !")
```

```sortie
[0 2 4 6 8 10]
[5 4 3 2 1]
3
2
1
Décollage !
```

> **Attention :** `5..1` est une liste vide : la boucle ne ferait aucun tour, et Rythme
> vous en avertit. Pour compter à rebours, écrivez `reverse(1..5)`.

## Garder un total

À la caisse, le total part de 0, et chaque article s'y ajoute. Une boucle fait
pareil : on donne une première valeur à un nom **avant** la boucle, puis on lui
ajoute quelque chose à chaque tour.

```rythme
prix = [4 10 6]
total = 0

for p in prix do
  total += p
end

print("Total : {total} euros")
```

```sortie
Total : 20 euros
```

Ligne par ligne :

- `total = 0` : avant le premier article, on n'a rien à payer ;
- `total += p` est la forme courte de `total = total + p` (voir
  [donner une nouvelle valeur à un nom](premiers-pas.md#donner-une-nouvelle-valeur-a-un-nom)) ;
- `total` vaut 4 après le premier tour, 14 après le deuxième, 20 après le troisième ;
- `print` est après la boucle : il affiche le total une seule fois.

Avec un `if` dans la boucle, on peut aussi compter seulement certains éléments :

```rythme
notes = [12 8 15 9]
reussites = 0

for note in notes do
  if note >= 10 then reussites += 1
end

print("{reussites} notes de 10 ou plus")
```

```sortie
2 notes de 10 ou plus
```

> **Astuce :** pour une simple addition, Rythme a une fonction toute prête :
> `sum(prix)` donne directement 20.

> **Astuce :** `rythme etapes fichier.ry` montre une boucle tour par tour, avec la
> nouvelle valeur de chaque nom (voir [suivre un programme pas à pas](pas-a-pas.md)).

**À vous :** avec une boucle, calculez la somme des nombres de 1 à 10.

> **Solution**
>
> ```rythme
> total = 0
> for n in 1..10 do total += n
> print(total)
> ```
>
> ```sortie
> 55
> ```

## Répéter tant que : while

`for` convient quand on sait ce qu'on parcourt. Parfois, on ne sait pas à l'avance
combien de tours il faut : on remue la sauce **tant qu'**elle n'est pas prête.

`while condition do ... end` répète son corps tant que la condition est vraie. Une
vidéo est vue par une personne, et le nombre de vues double chaque jour. Dans combien
de jours dépassera-t-elle 1000 vues ?

```rythme
vues = 1
jours = 0

while vues < 1000 do
  vues *= 2
  jours += 1
end

print("{jours} jours : {vues} vues")
```

```sortie
10 jours : 1024 vues
```

Ligne par ligne :

- avant la boucle, `vues` vaut 1 et `jours` vaut 0 ;
- `while vues < 1000 do` pose la question avant chaque tour. Si la réponse est
  `true`, le corps est exécuté, puis la question est posée de nouveau ;
- `vues *= 2` double les vues, et `jours += 1` compte un jour de plus ;
- quand `vues` vaut 1024, la condition est fausse : la boucle s'arrête, et le
  programme continue après `end`.

> **Attention :** quelque chose dans le corps doit changer ce que lit la condition.
> Sinon, elle reste toujours vraie et la boucle ne s'arrête jamais. Pour arrêter un
> tel programme, tapez Ctrl+C dans le terminal.

**À vous :** vous avez 20 euros et vous mettez 15 euros de côté chaque semaine.
Affichez le nombre de semaines qu'il faut pour avoir au moins 100 euros.

> **Solution**
>
> ```rythme
> euros = 20
> semaines = 0
>
> while euros < 100 do
>   euros += 15
>   semaines += 1
> end
>
> print(semaines)
> ```
>
> ```sortie
> 6
> ```

## S'arrêter plus tôt : break et continue

Vous cherchez vos clés : vous regardez dans une poche, puis dans une autre, et vous
arrêtez dès que vous les avez. `break` fait pareil : il quitte la boucle **tout de
suite**.

```rythme
for poche in ["vide" "clés" "monnaie"] do
  print("Dans cette poche : {poche}")
  if poche == "clés" then break
end

print("Fini !")
```

```sortie
Dans cette poche : vide
Dans cette poche : clés
Fini !
```

Ligne par ligne :

- au premier tour, la condition est fausse : la boucle continue ;
- au deuxième, `poche` vaut `"clés"` : `break` quitte la boucle ;
- la troisième poche n'est jamais regardée, et le programme continue après `end`.

`continue` ne quitte pas la boucle : il saute le reste du tour et passe au **tour
suivant**. Ici, il laisse de côté les notes impossibles :

```rythme
for note in [12 -1 15] do
  if note < 0 then continue
  print("Note : {note}")
end
```

```sortie
Note : 12
Note : 15
```

Avec `break`, une boucle peut commencer par `while true do` : la condition est toujours
vraie, et c'est `break` qui l'arrête, au milieu du tour.

> **Note :** `break` et `continue` agissent sur la boucle la plus proche autour d'eux.
> Pour quitter deux boucles d'un coup, mettez-les dans une fonction et utilisez
> [`return`](fonctions.md#partir-plus-tot-avec-return).

**À vous :** affichez le premier nombre dont le carré (`n * n`) dépasse 200, puis arrêtez
la boucle.

> **Solution**
>
> ```rythme
> for n in 1..100 do
>   if n * n > 200 then
>     print(n)
>     break
>   end
> end
> ```
>
> ```sortie
> 15
> ```

## Transformer chaque élément avec map

Parfois, vous voulez changer toute une liste d'un coup : doubler chaque prix, mettre
chaque nombre au carré. C'est comme une machine où chaque objet entre d'un côté et
ressort transformé de l'autre.

`map(liste fonction)` fabrique une **nouvelle** liste, avec le résultat de la fonction
pour chaque élément :

```rythme
nombres = [1 2 3 4 5]
carres = map(nombres fn(x) = x * x)
print(carres)
print(nombres)
```

```sortie
[1 4 9 16 25]
[1 2 3 4 5]
```

Ligne par ligne :

- `fn(x) = x * x` est une petite fonction sans nom : elle reçoit `x` et donne `x * x`
  (voir [les fonctions](fonctions.md#les-fonctions-anonymes)) ;
- `map` l'appelle avec 1, puis 2, puis 3... et range les résultats dans une nouvelle
  liste, qui reçoit le nom `carres` ;
- `nombres` n'a pas changé.

On écrit aussi `nombres |> map(fn(x) = x * x)` : `|>` donne ce qui est à sa gauche à la
fonction qui suit. `filter` marche de la même façon, mais garde seulement certains
éléments : `filter(nombres is_even)` donne `[2 4]`.

**À vous :** à partir de la liste de prix `[5 12 20]`, calculez avec `map` la liste des
prix doublés, puis affichez-la.

> **Solution**
>
> ```rythme
> prix = [5 12 20]
> doubles = map(prix fn(p) = p * 2)
> print(doubles)
> ```
>
> ```sortie
> [10 24 40]
> ```

## Quel outil choisir

Demandez-vous d'abord : est-ce que je veux **faire** quelque chose (afficher), ou
**calculer** une valeur (une liste, un total) ?

| Vous voulez | Écrivez |
|-------------|---------|
| faire quelque chose pour chaque élément | `for x in liste do ... end` |
| avoir aussi la position | `for [i x] in enumerate(liste) do ... end` |
| répéter 10 fois | `for i in 1..10 do ... end` |
| répéter sans savoir combien de fois | `while condition do ... end` |
| s'arrêter dès que c'est trouvé | `if condition then break` dans la boucle |
| laisser un élément de côté | `if condition then continue` dans la boucle |
| calculer une nouvelle liste | `map(liste fonction)` |
| garder certains éléments | `filter(liste fonction)` |
| additionner une liste | `sum(liste)` |

> **Note :** une fonction peut aussi répéter en s'appelant elle-même. C'est un autre
> outil, utile pour certains problèmes : il a sa page, [la récursion](recursion.md).

## Erreurs fréquentes

### Oublier do

```rythme norun
nombres = [1 2 3]
for n in nombres
  print(n)
end
```

```text
erreur[E001]: il faut ici `do`, mais il y a la fin de la ligne
 --> main.ry:2:17
  |
2 | for n in nombres
  |                 ^ il faut ici `do`
  |
  = aide: une boucle `for` s'écrit :
        for x in liste do
          print(x)
        end
  = en savoir plus : `rythme explain E001`
```

`do` sépare la liste du corps de la boucle : `for n in nombres do`. C'est pareil pour
`while` : `while n < 10 do`.

### Oublier la première valeur du total

```rythme norun
for prix in [4 10 6] do
  total += prix
end
print(total)
```

```text
erreur[E003]: `total` n'a pas encore de valeur
 --> main.ry:2:3
  |
2 |   total += prix
  |   ^^^^^ utilisé ici
  |
  = aide: donnez-lui une première valeur avant cette ligne, par exemple :
        total = 0
  = en savoir plus : `rythme explain E003`
```

Au premier tour, `total` n'a pas de valeur à laquelle ajouter 4. Écrivez `total = 0`
**avant** la boucle. Dans la boucle, ce serait une autre erreur : `total` repartirait de
0 à chaque tour.

### Une boucle while qui ne s'arrête jamais

```rythme norun
n = 3
while n > 0 do
  print(n)
end
```

Il n'y a pas de message d'erreur : le programme affiche `3` sans fin, car `n` ne change
jamais. Arrêtez-le avec Ctrl+C, puis ajoutez `n -= 1` après le `print`.

### Attendre une liste d'une boucle for

```rythme norun
carres = for x in 1..3 do x * x
print(carres)
```

```text
erreur[E024]: cette ligne calcule une valeur mais n'en fait rien
 --> main.ry:1:27
  |
1 | carres = for x in 1..3 do x * x
  |                           ^^^^^ cette valeur est perdue
  |
  = aide: un `for` ne donne pas de liste ; `map` donne la liste des résultats :
        carres = map(1..3 fn(x) = x * x)
  = en savoir plus : `rythme explain E024`
```

`for` fait quelque chose à chaque tour, mais il ne fabrique pas de liste : le résultat de
`x * x` est perdu. Pour calculer une nouvelle liste, utilisez `map` :
`carres = map(1..3 fn(x) = x * x)`.

## Testez-vous

**Question 1 :** comment afficher les nombres pairs de 2 à 10, un par ligne ?

> **Réponse**
>
> Par exemple `for n in step_by(2..10 2) do print(n)`, ou
> `for n in filter(1..10 is_even) do print(n)`.

**Question 2 :** que donne `map(["a" "b"] fn(x) = x + "!")`, et en quoi est-ce
différent d'une boucle `for` ?

> **Réponse**
>
> Une nouvelle liste, `["a!" "b!"]`. Une boucle `for` ne donne pas de liste : elle sert
> à **faire** quelque chose (afficher), `map` sert à **calculer**.

**Question 3 :** qu'affiche ce programme ?

```rythme
n = 10

while n > 0 do
  n -= 3
end

print(n)
```

> **Réponse**
>
> `-2`. `n` vaut 10, puis 7, 4, 1 et -2. À ce moment, `n > 0` est faux : la boucle
> s'arrête, et `print` affiche la dernière valeur.

## En résumé

- `for x in liste do ... end` répète une action pour chaque élément ; sur une seule
  ligne, il n'y a pas de `end`.
- `for [i x] in enumerate(liste) do` donne aussi la position, à partir de 0.
- `1..10` est la liste des nombres de 1 à 10 ; `step_by` compte par pas, `reverse`
  compte à l'envers.
- Pour un total : `total = 0` avant la boucle, `total += x` dedans.
- `while condition do ... end` répète tant que la condition est vraie ; le corps doit
  finir par la rendre fausse.
- `break` quitte la boucle tout de suite ; `continue` passe au tour suivant.
- Pour calculer une nouvelle liste, `map` est plus court qu'une boucle.

Suite : [les fonctions](fonctions.md).
