# Déboguer en Rythme

Cette page donne une méthode pour trouver un bug dans un programme Rythme, puis présente le débogueur `rythme debug`, qui met le programme en pause pour regarder ses valeurs ligne par ligne.

> **Objectifs :**
>
> - vous saurez suivre une méthode : reproduire, réduire, regarder ;
> - vous saurez afficher une valeur au passage avec `debug(valeur)` ;
> - vous saurez lancer `rythme debug fichier.ry`, poser un point d'arrêt et lire une pause ;
> - vous saurez avancer avec `next`, `step`, `finish` et `continue`, et regarder avec `print`, `locals` et `where` ;
> - vous saurez choisir entre les étapes, `debug(...)`, les tests et le débogueur.

## Une méthode avant les outils

Un [bug](../debuter/glossaire.md#bug) qui arrête le programme avec un
message est le plus facile : le message dit où regarder (voir
[le vérificateur](verificateur.md)). Le plus difficile est le programme qui
tourne jusqu'au bout et donne un résultat **faux**. C'est une erreur de
raisonnement, et aucun message ne vous aidera.

Voici une petite boutique, dans `boutique.ry`. Ses deux règles : dès 40 €
d'achats, le client a 5 € de remise ; dès 40 € d'achats aussi, la livraison
est offerte. Sinon, elle coûte 4 €.

```rythme
fn remise(achats) = if achats >= 40 then 5 else 0

fn a_payer(prix)
  achats = sum(prix)
  reste = achats - remise(achats)
  livraison = if reste >= 40 then 0 else 4
  reste + livraison
end

print(a_payer([12 9]))
print(a_payer([24 18]))
print(a_payer([30 25 8]))
```

```sortie
25
41
58
```

Le premier total est juste (21 € et 4 € de livraison), le troisième aussi
(63 € moins 5 €). Le deuxième devrait être 37 : 42 € d'achats, moins 5 €,
livraison offerte. Le programme dit 41.

Avant de toucher au code, faites trois gestes, toujours dans cet ordre :

1. **Reproduire.** Trouvez un appel précis qui donne un résultat faux, à
   chaque fois. Ici : `a_payer([24 18])` donne 41 au lieu de 37.
2. **Réduire.** Enlevez tout ce qui n'est pas nécessaire pour voir le bug :
   les autres appels, les données en trop.
3. **Regarder.** Ne devinez pas : regardez les valeurs que le programme
   calcule vraiment, et comparez-les à celles que vous attendiez.

Réduisons. On garde un seul appel, avec un seul article à 42 €, dans
`panier.ry` :

```rythme
fn remise(achats) = if achats >= 40 then 5 else 0

fn a_payer(prix)
  achats = sum(prix)
  reste = achats - remise(achats)
  livraison = if reste >= 40 then 0 else 4
  reste + livraison
end

print(a_payer([42]))
```

```sortie
41
```

Le bug est toujours là. Le nombre d'articles n'y est donc pour rien : tout
se joue sur un total de 42. Ces bases valent pour tous les langages : voir
[Trouver et corriger ses erreurs](../debuter/deboguer.md).

## Regarder une valeur avec debug

Le premier outil pour regarder est `print`. Rythme en a un second, plus
pratique : `debug(valeur)` affiche la valeur **avec sa position** dans le
fichier, puis la rend inchangée. On peut donc entourer un calcul de
`debug(...)` sans rien casser (voir
[suivre un programme pas à pas](pas-a-pas.md)). Dans `panier.ry`, changez la
ligne 4 :

```rythme norun
  achats = debug(sum(prix))
```

```text
$ rythme panier.ry
[debug panier.ry:4:12] 42
41
```

La ligne entre crochets se lit : fichier `panier.ry`, ligne 4, colonne 12,
valeur 42. Les achats sont justes. `debug` se glisse aussi au milieu d'un
enchaînement : `notes |> debug |> sum`.

Mais il reste trois valeurs à vérifier : la remise, `reste`, `livraison`.
Déplacer `debug`, relancer, recommencer... Quand il y a plusieurs valeurs à
suivre, le débogueur va plus vite. Remettez la ligne 4 comme avant.

> **Astuce :** un `debug(...)` sert à chercher, pas à rester. Quand vous
> avez trouvé, enlevez-le.

## Mettre le programme en pause

`rythme debug fichier.ry` ouvre le **débogueur**. Il attend vos commandes
après l'invite `(debug)`. Rien ne tourne encore : vous posez d'abord un
**point d'arrêt**, l'endroit où le programme devra faire une pause.
`break a_payer` en pose un au début de la fonction `a_payer`, puis `run`
lance le programme.

```text
$ rythme debug panier.ry
Débogage de panier.ry. Faites une pause quelque part avec `break 12` ou `break fonction`, puis `run` ; `help` liste les commandes.
(debug) break a_payer
point d'arrêt 1 au début de `a_payer`
(debug) run
● point d'arrêt 1 : `a_payer` commence
→ panier.ry:4  a_payer(prix = [42]) · profondeur 1
  4 |   achats = sum(prix)
```

Le programme est en pause. Chaque pause montre la même chose :

- la ligne `●` dit **pourquoi** il s'est arrêté : ici, le point d'arrêt 1
  (elle manque après un `next` ou un `step`) ;
- `→ panier.ry:4` dit **où** : fichier `panier.ry`, ligne 4 ;
- `a_payer(prix = [42])` est l'appel en cours, avec la valeur de chaque
  argument ;
- `profondeur 1` compte les appels de vos fonctions qui sont en cours : un
  seul pour l'instant ;
- la dernière ligne est la ligne de code **qui va s'exécuter**.

> **À retenir :** la pause a lieu **avant** la ligne montrée. À la ligne 4,
> `achats` n'a pas encore de valeur.

Si le programme a une erreur que [le vérificateur](verificateur.md) trouve,
le débogueur affiche son message et ne s'ouvre pas : corrigez-la d'abord.

## Avancer ligne par ligne

Trois commandes suffisent pour commencer : `list` montre les lignes autour
de la pause (la ligne courante est marquée `>`), `next` exécute la ligne et
s'arrête à la suivante, `print` calcule une expression avec les valeurs du
moment.

```text
(debug) list
  1 | fn remise(achats) = if achats >= 40 then 5 else 0
  2 | 
  3 | fn a_payer(prix)
> 4 |   achats = sum(prix)
  5 |   reste = achats - remise(achats)
  6 |   livraison = if reste >= 40 then 0 else 4
  7 |   reste + livraison
  8 | end
(debug) next
→ panier.ry:5  a_payer(prix = [42]) · profondeur 1
  5 |   reste = achats - remise(achats)
(debug) print achats
42
(debug) step
→ panier.ry:1  remise(achats = 42) · profondeur 2
  1 | fn remise(achats) = if achats >= 40 then 5 else 0
(debug) finish
`remise` a donné 5
→ panier.ry:5  a_payer(prix = [42]) · profondeur 1
  5 |   reste = achats - remise(achats)
```

La ligne 5 appelle `remise`. `next` l'aurait exécutée d'un coup. `step`, lui,
**entre** dans la fonction appelée : la profondeur passe à 2, car `a_payer`
attend pendant que `remise` travaille. `finish` laisse la fonction se
terminer et montre son résultat : 5. La remise est donc juste. Continuons.

```text
(debug) next
→ panier.ry:6  a_payer(prix = [42]) · profondeur 1
  6 |   livraison = if reste >= 40 then 0 else 4
(debug) next
→ panier.ry:7  a_payer(prix = [42]) · profondeur 1
  7 |   reste + livraison
(debug) locals
  prix = [42]
  achats = 42
  reste = 37
  livraison = 4
(debug) print reste >= 40
false
(debug) quit
débogueur arrêté
```

`locals` affiche tous les noms de l'appel et leurs valeurs. Comparez avec ce
que vous attendiez : `achats` 42, juste ; `reste` 37, juste ; `livraison` 4,
**faux**. Avec 42 € d'achats, elle devrait valoir 0. Le `print` confirme : le
test de la ligne 6 regarde `reste`, ce qui reste **après** la remise. La
règle, elle, parle des achats. Voilà l'erreur de raisonnement.

## Corriger, puis protéger

La correction tient en un mot : `achats` à la place de `reste`. Ajoutez
aussi un test pour chaque règle, pour que le bug ne revienne pas (voir
[Tester son code](tests.md)).

```rythme
fn remise(achats) = if achats >= 40 then 5 else 0

fn a_payer(prix)
  achats = sum(prix)
  reste = achats - remise(achats)
  livraison = if achats >= 40 then 0 else 4
  reste + livraison
end

test "dès 40 € d'achats, remise et livraison offerte" = assert_eq(a_payer([42]) 37)
test "sous 40 €, la livraison coûte 4 €" = assert_eq(a_payer([12 9]) 25)

print(a_payer([12 9]))
print(a_payer([24 18]))
print(a_payer([30 25 8]))
```

```sortie
25
37
58
```

## Les commandes du débogueur

Chaque commande a une forme courte, d'une lettre. Une ligne vide répète
`next`, `step`, `finish` ou `continue`.

| Commande | Courte | Ce qu'elle fait |
|----------|--------|-----------------|
| `break 12`, `break fact` | `b` | pose un point d'arrêt à la ligne 12, ou au début de la fonction `fact` |
| `run` | `r` | lance le programme, ou le relance depuis le début |
| `next` | `n` | va à la ligne suivante, sans entrer dans les fonctions appelées |
| `step` | `s` | va à la ligne suivante, en entrant dans les fonctions appelées |
| `finish` | `f` | continue jusqu'à ce que la fonction donne son résultat, et le montre |
| `continue` | `c` | continue jusqu'au prochain point d'arrêt |
| `where` | `w` | les appels en cours, avec leurs arguments |
| `print n * 2` | `p` | la valeur d'une expression, calculée là où est le programme |
| `locals` | `l` | les noms visibles ici et leurs valeurs |
| `list` | | les lignes autour de la ligne courante |
| `delete 1` | `d` | enlève le point d'arrêt 1 (`breakpoints` les liste) |
| `quit` | `q` | arrête le programme et le débogueur |

`help` affiche cette liste dans le débogueur, et `rythme help debug` en dit
plus. Si `break` vise une ligne sans code (une ligne vide, un `end`), le
point d'arrêt se pose sur la ligne suivante qui en a, et le débogueur le dit.

> **Attention :** `l` veut dire `locals`, pas `list`. Si vous connaissez un
> autre débogueur, c'est un piège.

## Suivre une fonction récursive avec where

Une fonction [récursive](recursion.md) s'appelle elle-même : plusieurs
appels sont en cours en même temps. `where` les montre tous. Avec
`puissance.ry` :

```rythme
fn puissance(x 0) = 1
fn puissance(x n) = x * puissance(x n - 1)

print(puissance(2 3))
```

```sortie
8
```

Posons un point d'arrêt sur une **ligne**, la ligne 1 : celle du cas où
`n` vaut 0.

```text
$ rythme debug puissance.ry
Débogage de puissance.ry. Faites une pause quelque part avec `break 12` ou `break fonction`, puis `run` ; `help` liste les commandes.
(debug) break 1
point d'arrêt 1 à puissance.ry:1
(debug) run
● point d'arrêt 1
→ puissance.ry:1  puissance(x = 2, n = 0) · profondeur 4 (4 appels de `puissance` en cours)
  1 | fn puissance(x 0) = 1
(debug) where
→ #0 puissance(x = 2, n = 0)  puissance.ry:1
  #1 puissance(x = 2, n = 1)  puissance.ry:2
  #2 puissance(x = 2, n = 2)  puissance.ry:2
  #3 puissance(x = 2, n = 3)  puissance.ry:2
  #4 niveau principal  puissance.ry:4
`puissance` s'appelle lui-même : 4 appels en cours
(debug) finish
`puissance` a donné 1
→ puissance.ry:2  puissance(x = 2, n = 1) · profondeur 3 (3 appels de `puissance` en cours)
  2 | fn puissance(x n) = x * puissance(x n - 1)
(debug) continue
8
Le programme est terminé. `run` le relance, `quit` quitte.
(debug) quit
débogueur arrêté
```

`where` se lit de haut en bas, de l'appel le plus récent (`#0`, marqué `→`)
au plus ancien. Chaque appel attend le résultat de celui du dessus, et le
« niveau principal » est le code écrit hors des fonctions : ici le `print`
de la ligne 4. `finish` dépile un appel : `puissance(2 0)` donne 1, et l'on
revient dans `puissance(2 1)`, qui attendait. C'est la même histoire que
les [étapes](etapes.md), où l'expression grandit puis rétrécit, vue de
l'intérieur.

> **Note :** quand l'appel récursif est un
> [appel terminal](recursion.md#les-appels-terminaux), il prend la place de
> l'appel précédent au lieu de s'empiler : `where` n'en montre qu'un seul,
> et la pause le signale par « un appel terminal ».

## Quand une erreur arrête le programme

Sous le débogueur, un programme qui s'arrête sur une erreur fait une pause
**là où elle arrive**, avant d'afficher le message. Vous pouvez regarder les
valeurs qui y ont mené. Voici `bulletin.ry` :

```rythme norun
fn moyenne(notes) = sum(notes) / len(notes)

fn bulletin(eleve) = "{eleve.nom} : {moyenne(eleve.notes)}"

print(bulletin({nom: "Ada" notes: [12 15]}))
print(bulletin({nom: "Linus" notes: []}))
```

Pas besoin de point d'arrêt : `run` suffit.

```text
$ rythme debug bulletin.ry
Débogage de bulletin.ry. Faites une pause quelque part avec `break 12` ou `break fonction`, puis `run` ; `help` liste les commandes.
(debug) run
Ada : 13.5
✗ le programme s'arrête sur une erreur : division par zéro
  regardez les valeurs avec where, locals et print ; continue montre le message complet
→ bulletin.ry:1  moyenne(notes = []) · profondeur 2
  1 | fn moyenne(notes) = sum(notes) / len(notes)
(debug) where
→ #0 moyenne(notes = [])  bulletin.ry:1
  #1 bulletin(eleve = {nom: "Linus", notes: []})  bulletin.ry:3
  #2 niveau principal  bulletin.ry:6
(debug) print len(notes)
0
(debug) quit
débogueur arrêté
```

Tout est là : `moyenne` a reçu une liste vide, `len(notes)` vaut 0, et
`where` dit **qui** l'a appelée ainsi : `bulletin`, pour Linus, depuis la
ligne 6. La ligne 1 n'est pas fausse en elle-même : elle ne prévoit pas le
cas d'un élève sans note. À `bulletin` de le traiter, avec un `if` qui
teste `eleve.notes == []` avant d'appeler `moyenne`. Pour lire le message
complet, tapez `continue` (voir [gérer les erreurs](erreurs.md)).

## Dans l'éditeur

Dans VS Code, l'extension Rythme (voir
[l'éditeur de code](../debuter/editeur.md)) apporte le même débogueur, avec
des boutons. Ouvrez un fichier `.ry`, cliquez dans la marge pour poser un
point d'arrêt, puis appuyez sur `F5` : les valeurs des noms et les appels en
cours s'affichent dans des panneaux, et trois boutons font `next`, `step` et
`finish`. Derrière, l'extension lance `rythme dap`, que d'autres éditeurs
savent aussi utiliser.

## Quel outil choisir

| Vous voulez... | Prenez |
|----------------|--------|
| voir comment un calcul court ou une récursion se déroule | [`rythme etapes`](etapes.md) |
| vérifier une valeur, à un seul endroit | `debug(valeur)` |
| suivre plusieurs valeurs sur plusieurs lignes, sans savoir où est le bug | `rythme debug` |
| regarder les valeurs au moment d'une erreur, et qui a appelé la fonction | `rythme debug`, puis `run` et `where` |
| être sûr qu'un bug corrigé ne revient pas | [un test](tests.md) |

Commencez par le plus léger : un petit exemple bien choisi et un `debug`
suffisent souvent. Le débogueur prend le relais quand il y a plusieurs
valeurs à suivre.

## Erreurs fréquentes

### Regarder un nom avant sa ligne

```text
(debug) run
● point d'arrêt 1 : `a_payer` commence
→ panier.ry:4  a_payer(prix = [42]) · profondeur 1
  4 |   achats = sum(prix)
(debug) print achats
erreur[E003]: nom inconnu `achats`
 --> <print>:1:1
  |
1 | achats
  | ^^^^^^ non défini
  |
  = aide: vouliez-vous dire `chars` ?
  = en savoir plus : `rythme explain E003`
(debug) locals
  prix = [42]
```

La pause a lieu avant la ligne 4 : `achats` n'existe pas encore, et l'aide
proposée ne s'applique pas ici. `locals` montre ce qui existe déjà.
Correction : `next`, puis `print achats`, qui donne 42.

### Demander à print d'afficher

```text
(debug) print print(achats)
erreur: `print` a un effet : le débogueur ne fait que calculer des valeurs, sans rien changer
 --> <print>:1:1
  |
1 | print(achats)
  | ^^^^^^^^^^^^^
  |
```

Le `print` du débogueur calcule une expression et montre sa valeur. Il
refuse les fonctions qui affichent, lisent, écrivent un fichier ou tirent au
hasard : regarder ne doit jamais changer le programme. Correction : donnez
l'expression seule, `print achats`.

## Testez-vous

**Question 1 :** le débogueur affiche `4 |   achats = sum(prix)`. Le nom
`achats` a-t-il déjà une valeur ?

> **Réponse**
>
> Non. La pause a lieu avant la ligne montrée. Il faut `next` pour
> l'exécuter ; ensuite `print achats` ou `locals` montrent sa valeur.

**Question 2 :** la ligne courante appelle une de vos fonctions. Quelle est
la différence entre `next` et `step` ?

> **Réponse**
>
> `next` exécute toute la ligne, appel compris, et s'arrête à la ligne
> suivante. `step` entre dans la fonction appelée et s'arrête à sa première
> ligne ; `finish` en ressort, en montrant son résultat.

**Question 3 :** une erreur arrive dans une fonction appelée de plusieurs
endroits. Comment savoir quel appel est en cause ?

> **Réponse**
>
> Lancez `rythme debug fichier.ry`, puis `run` : le programme fait une pause
> là où l'erreur arrive. `where` montre alors les appels en cours, avec
> leurs arguments, du plus récent au plus ancien.

## En résumé

- D'abord la méthode : reproduire le bug, réduire le programme, puis
  regarder les valeurs au lieu de deviner.
- `debug(valeur)` affiche une valeur avec sa position et la rend inchangée.
- `rythme debug fichier.ry` : `break` pose un point d'arrêt (une ligne ou
  une fonction), `run` lance, et chaque pause montre la ligne qui **va**
  s'exécuter.
- `next` avance d'une ligne, `step` entre dans une fonction, `finish` en
  sort, `continue` va au prochain point d'arrêt.
- `print`, `locals` et `where` montrent les valeurs et les appels en cours ;
  une erreur met le programme en pause là où elle arrive.
- Le bug trouvé, corrigez, puis écrivez un test.

Suite : [Tester son code](tests.md)
