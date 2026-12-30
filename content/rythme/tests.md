# Tester son code

Un test est un petit morceau de code qui vérifie qu'une fonction donne le bon résultat : en Rythme, on l'écrit à côté de la fonction, et `rythme test` les lance tous d'un coup.

> **Objectifs :**
>
> - écrire un test avec `test "nom" = ...` et `assert_eq` ;
> - écrire un test de plusieurs lignes, avec `assert` ;
> - lancer les tests avec `rythme test`, et lire le message d'un test qui échoue ;
> - tester une fonction qui renvoie un `Result`.

## Pourquoi tester

Vous écrivez une fonction, vous l'essayez avec un `print`, elle marche.
Une semaine plus tard, vous la modifiez... et vous cassez sans le voir un cas
qui marchait.

Un **test** garde la trace de ce qui doit marcher : « le double de 21 est
42 ». Au lieu de tout réessayer à la main, vous lancez une commande, et
Rythme vérifie chaque test pour vous, en une fraction de seconde.

## Un premier test

Un test commence par le mot `test`, puis son **nom** entre guillemets, puis
`=` et la vérification :

```rythme
fn double(x) = x * 2

test "le double de 21 est 42" = assert_eq(double(21) 42)

print(double(5))
```

```sortie
10
```

`assert_eq(obtenu attendu)` vérifie que deux valeurs sont égales. Ici, le
test dit : « `double(21)` doit donner `42` ».

Lancé avec `rythme run`, comme d'habitude, le programme **ignore les
tests** : seul le `print` s'exécute. Les tests peuvent donc vivre dans le
même fichier que le code, sans rien changer à ce qu'il fait.

> **À retenir :** le nom d'un test est une phrase qui dit ce qu'on vérifie.
> Quand un test échoue, c'est ce nom qui s'affiche : il doit être clair.

## Plusieurs vérifications dans un bloc

Un test peut s'écrire sur plusieurs lignes, sans `=`, et se termine par
`end`. Il peut alors contenir plusieurs vérifications :

```rythme
fn double(x) = x * 2

test "le double garde le signe"
  assert(double(-3) < 0 "le double de -3 doit être négatif")
  assert_eq(double(0) 0)
  assert_eq(double(4) 8)
end

print(double(-3))
```

```sortie
-6
```

`assert(condition message)` vérifie qu'une condition est vraie. Si elle est
fausse, le message s'affiche.

| Fonction | Vérifie que |
|----------|-------------|
| `assert_eq(obtenu attendu)` | les deux valeurs sont égales |
| `assert(condition message)` | la condition est vraie |

> **Astuce :** préférez `assert_eq` quand vous comparez deux valeurs : en cas
> d'échec, il montre ce qu'il a obtenu et ce qu'il attendait.

## Lancer les tests avec rythme test

Voici un fichier `calculs.ry`, avec deux fonctions et trois tests :

```rythme
fn double(x) = x * 2

fn moyenne(notes) = sum(notes) / len(notes)

test "le double de 21 est 42" = assert_eq(double(21) 42)

test "le double garde le signe"
  assert(double(-3) < 0 "le double de -3 doit être négatif")
  assert_eq(double(0) 0)
end

test "la moyenne de 10, 12 et 14" = assert_eq(moyenne([10 12 14]) 12.0)

print(double(5))
```

```sortie
10
```

Pour lancer ses tests, utilisez `rythme test` au lieu de `rythme run` :

```sh
rythme test calculs.ry
```

```text
Exécution de 3 test(s)
  ✓ le double de 21 est 42
  ✓ le double garde le signe
  ✓ la moyenne de 10, 12 et 14
3 test(s) : 3 réussi(s), 0 échoué(s) (0 ms)
```

Chaque `✓` est un test réussi. La dernière ligne fait le bilan, avec le
temps pris entre parenthèses (il change un peu d'une fois à l'autre).

Pendant `rythme test`, les lignes du premier niveau comme `print(double(5))`
sont **sautées** : seuls les tests s'affichent. Les noms que vous donnez au
premier niveau (`taux = 20`), eux, existent bien dans les tests.

## Quand un test échoue

Ajoutons à `calculs.ry` un test faux, exprès :

```rythme norun
test "une erreur volontaire" = assert_eq(double(3) 7)
```

```text
Exécution de 4 test(s)
  ✓ le double de 21 est 42
  ✓ le double garde le signe
  ✓ la moyenne de 10, 12 et 14
  ✗ une erreur volontaire
erreur[E015]: assertion échouée : les valeurs sont différentes
  --> calculs.ry:16:32
   |
16 | test "une erreur volontaire" = assert_eq(double(3) 7)
   |                                ^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: obtenu :  6
       attendu : 7
   = en savoir plus : `rythme explain E015`

4 test(s) : 3 réussi(s), 1 échoué(s) (0 ms)
```

Lisez-le de haut en bas :

1. `✗` marque le test qui a échoué, avec son nom ;
2. la ligne et la colonne du problème : `calculs.ry:16:32` ;
3. ce que la fonction a **obtenu** (`6`) et ce qui était **attendu** (`7`) ;
4. le bilan : 3 réussis, 1 échoué.

Ici, c'est le test qui se trompe : le double de 3 est bien 6. Parfois, c'est
la fonction : le test vous a alors évité un bug.

Avec `assert`, le message que vous avez écrit s'affiche. Ce test-ci se
trompe lui aussi : il aurait dû vérifier `not majeur?(17)`.

```rythme
fn majeur?(age) = age >= 18

test "18 ans, c'est majeur" = assert(majeur?(18) "18 ans devrait être majeur")
test "17 ans, c'est mineur" = assert(majeur?(17) "17 ans devrait être mineur")
```

```text
Exécution de 2 test(s)
  ✓ 18 ans, c'est majeur
  ✗ 17 ans, c'est mineur
erreur[E015]: assertion échouée : 17 ans devrait être mineur
 --> age.ry:4:31
  |
4 | test "17 ans, c'est mineur" = assert(majeur?(17) "17 ans devrait être mineur")
  |                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ cette condition est fausse
  |
  = en savoir plus : `rythme explain E015`

2 test(s) : 1 réussi(s), 1 échoué(s) (0 ms)
```

> **Note :** quand tous les tests réussissent, `rythme test` se termine avec
> le code 0 ; sinon avec le code 1. Les outils d'intégration continue (qui
> lancent les tests à chaque modification) s'en servent.

## Choisir des tests avec --filter

Quand un fichier a beaucoup de tests, `--filter` lance seulement ceux dont le
nom contient un mot (sans tenir compte des majuscules) :

```sh
rythme test calculs.ry --filter double
```

```text
Exécution de 2 test(s) sur 4
  ✓ le double de 21 est 42
  ✓ le double garde le signe
2 test(s) : 2 réussi(s), 0 échoué(s), 2 écarté(s) par le filtre (0 ms)
```

Encore une raison de donner aux tests des noms clairs.

## Relancer à chaque modification avec --watch

```sh
rythme test calculs.ry --watch
```

`--watch` lance les tests, puis **attend**. Chaque fois que vous
enregistrez le fichier, les tests sont relancés tout seuls :

```text
Surveillance de 1 fichier(s) : les tests sont relancés quand l'un d'eux change (Ctrl+C pour arrêter).
```

Gardez le terminal ouvert à côté de votre éditeur : vous voyez le résultat
à chaque enregistrement. `Ctrl+C` arrête la surveillance.

La même option relance le programme lui-même : `rythme run --watch calculs.ry`.

## Tester les erreurs et les Results

Une fonction qui peut échouer renvoie un `Result` (voir
[gérer les erreurs](erreurs.md)). On teste les deux cas avec `assert_eq`, en
écrivant le `Ok(...)` ou le `Err(...)` attendu :

```rythme
fn diviser(a b) = if b == 0 then Err("division par zéro") else Ok(a / b)

test "diviser 10 par 4" = assert_eq(diviser(10 4) Ok(2.5))

test "diviser par zéro donne une erreur" = assert_eq(diviser(1 0) Err("division par zéro"))

test "deux divisions à la suite"
  moitie = diviser(100 2)?
  dixieme = diviser(moitie 5)?
  assert_eq(dixieme 10.0)
end

print(diviser(10 4) diviser(1 0))
```

```sortie
Ok(2.5) Err("division par zéro")
```

Le troisième test utilise `?`, comme dans une fonction : si une étape donne
`Err(...)`, le test s'arrête et **échoue**, en montrant l'erreur. Par
exemple, avec ce test, à la ligne 13 du fichier `banque.ry` :

```rythme norun
test "une division ratée"
  x = diviser(100 0)?
  assert_eq(x 1)
end
```

```text
  ✗ une division ratée
erreur[E015]: le test s'est terminé avec Err("division par zéro")
  --> banque.ry:13:1
   |
13 | test "une division ratée"
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = aide: un test réussit s'il se termine sans erreur, et que sa valeur n'est ni `false`, ni `Err(...)`, ni `None`
   = en savoir plus : `rythme explain E015`
```

La règle est simple : un test **réussit** s'il se termine sans erreur, et que
son résultat n'est ni `false`, ni `Err(...)`, ni `None`.

## Des promesses : requires et ensures

Un test vérifie **un** exemple. Une promesse est vérifiée à **chaque** appel. Elle
s'écrit en haut de la fonction :

- `requires` dit ce que la fonction demande à celui qui l'appelle ;
- `ensures` dit ce qu'elle garantit. `result` y est le résultat.

```rythme norun
fn part(bonbons: Int enfants: Int) -> Int
  requires enfants > 0
  ensures result * enfants <= bonbons
  bonbons // enfants
end

print(part(12 4))
print(part(12 0))
```

Le premier appel affiche `3`. Le second ne tient pas la promesse : le programme
s'arrête, et le message montre l'appel en cause.

```text
erreur[E029]: `part` demande `enfants > 0`
 --> bonbons.ry:8:7
  |
8 | print(part(12 0))
  |       ^^^^^^^^^^ appelée ici, avec enfants = 0
  |
2 |   requires enfants > 0
  |            ----------- cette promesse n'est pas tenue
  |
  = aide: changez ce que donne cet appel, ou la promesse
  = en savoir plus : `rythme explain E029`
```

`invariant condition`, en haut d'une boucle, est vérifié à chaque tour. Et
`type Age = Age(ans: Int) where ans >= 0` refuse un âge négatif dès qu'on le
construit.

### Prouver, sans lancer : rythme prouver

Sans lancer le programme, Rythme trouve la même faute, et prouve le reste :

```sh
rythme prouver bonbons.ry
```

```text
rythme verify bonbons.ry        rythme 5.5.0 · sha256:54cd2b156bcd

Contracts           BROKEN       2 PROVED, 1 BROKEN
Division by zero    PROVED       1 PROVED
Index in range      NONE
Value to unwrap     NONE
Termination         PROVED

bonbons.ry:3  ensures result * enfants <= bonbons  PROVED   par les règles des entiers
    en s'appuyant sur : bonbons: Int; enfants: Int; requires enfants > 0
bonbons.ry:7  requires enfants > 0                 PROVED   par les règles des entiers
bonbons.ry:8  requires enfants > 0                 BROKEN   faux avec enfants = 0

S'appuie sur ceci, sans l'avoir prouvé : les règles des entiers, le compilateur, la machine virtuelle (TESTED) ; les types écrits dans le code
Laisse de côté : les autres erreurs qui arrêtent un programme, son temps et sa mémoire

Overall: BROKEN
```

`PROVED` veut dire : vrai pour **toutes** les valeurs, pas seulement pour celles
qu'on a essayées. `CHECKED` veut dire que Rythme n'a pas su le prouver : la
promesse est alors vérifiée pendant que le programme tourne. `BROKEN` montre un
cas où elle est fausse.

Pour une liste, `all` dit ce qui est vrai de chaque élément :
`requires all(notes fn(n) = n >= 0)`. Rythme le suit à travers `map`, `filter`,
`push` et les boucles. Il suit aussi les champs des enregistrements et les clés
des dictionnaires : après `if contains(ages nom)`, il sait que `ages[nom]` est
là. Et il suit la longueur des textes et les `Option` : après `if is_some(x)`,
`unwrap(x)` a une valeur. Enfin, `Termination` vaut `PROVED` quand Rythme sait que le
programme finit toujours : chaque `while`, et chaque fonction qui s'appelle
elle-même, se rapproche de sa fin à chaque fois.

Rythme suit aussi les types à plusieurs cas, et les fonctions données à d'autres,
comme `moitie` donnée à `map` :

```rythme
type Arbre = Feuille | Noeud(gauche: Arbre valeur: Int droite: Arbre)

fn hauteur(Feuille) = 0
fn hauteur(Noeud(gauche _ droite)) = 1 + max(hauteur(gauche) hauteur(droite))

fn moitie(bonbons: Int) -> Int
  requires bonbons > 0
  bonbons // 2
end

print(hauteur(Noeud(Noeud(Feuille 1 Feuille) 2 Feuille)))
print(map([12 8] moitie))
```

```sortie
2
[6 4]
```

```sh
rythme prouver arbre.ry
```

```text
rythme verify arbre.ry        rythme 5.5.0 · sha256:6d73a97e74fd

Contracts           PROVED       1 PROVED
Division by zero    PROVED       1 PROVED
Index in range      NONE
Value to unwrap     NONE
Termination         PROVED

arbre.ry:12  requires bonbons > 0  PROVED   par les règles des entiers

S'appuie sur ceci, sans l'avoir prouvé : les règles des entiers, le compilateur, la machine virtuelle (TESTED) ; les types écrits dans le code
Laisse de côté : les autres erreurs qui arrêtent un programme, son temps et sa mémoire

Overall: FULLY VERIFIED
```

La promesse de `moitie` est tenue pour chaque nombre de la liste. Et `hauteur` finit
toujours : elle ne s'appelle que sur des morceaux de l'arbre, plus petits que lui.

Et il suit les nombres à virgule, et trouve seul ce qu'une boucle garde vrai à
chaque tour. Ici, aucun `invariant` n'est écrit :

```rythme
fn total(prix: List(Float) remise: Float) -> Float
  requires all(prix fn(p) = p >= 0.0)
  requires remise >= 0.0 and remise <= 1.0
  ensures result >= 0.0
  somme = 0.0
  for p in prix do somme += p
  somme * (1.0 - remise)
end

fn positifs(xs: List(Int)) -> List(Int)
  ensures all(result fn(x) = x > 0) and len(result) <= len(xs)
  gardes = []
  for x in xs do
    if x > 0 then gardes = push(gardes x)
  end
  gardes
end

print(total([2.5 4.0] 0.5))
print(positifs([3 -1 2]))
```

```sortie
3.25
[3 2]
```

```sh
rythme prouver panier.ry
```

```text
rythme verify panier.ry        rythme 5.5.0 · sha256:bdf3c31fdbd6

Contracts           PROVED       4 PROVED
Division by zero    NONE
Index in range      NONE
Value to unwrap     NONE
Termination         PROVED

panier.ry:4  ensures result >= 0.0                                        PROVED   par les règles des nombres
    en s'appuyant sur : an element: Float; prix: List(Float); remise: Float; requires all(prix fn(p) = p >= 0.0); requires remise >= 0.0 and remise <= 1.0
panier.ry:11  ensures all(result fn(x) = x > 0) and len(result) <= len(xs)  PROVED   par les règles des entiers
    en s'appuyant sur : an element: Int; xs: List(Int)
panier.ry:19  requires all(prix fn(p) = p >= 0.0)                         PROVED   par les règles des entiers
panier.ry:19  requires remise >= 0.0 and remise <= 1.0                    PROVED   par les règles des entiers

S'appuie sur ceci, sans l'avoir prouvé : les règles des nombres, le compilateur, la machine virtuelle (TESTED) ; les types écrits dans le code
Laisse de côté : les autres erreurs qui arrêtent un programme, son temps et sa mémoire

Overall: FULLY VERIFIED
```

`somme` ne passe jamais sous 0, et `gardes` n'a que des nombres positifs : Rythme
l'a vu dans les boucles. Quand il ne trouve pas, il dit `CHECKED` : écrivez
alors un `invariant`.

## Trouver ce qui est lent : rythme profile

Le programme est juste, mais lent. Où passe son temps ? Voici `premiers.ry`,
qui compte les nombres premiers jusqu'à 5000 :

```rythme
fn est_premier(n)
  for d in 2..n - 1 do
    if n % d == 0 then return false
  end
  true
end

fn premiers(limite)
  trouves = []
  for n in 2..limite do
    if est_premier(n) then trouves = push(trouves n)
  end
  trouves
end

print(len(premiers(5000)))
```

```sh
rythme profile premiers.ry
```

```text
669

Temps du programme : 57.71 ms

  fonction     appels  temps propre        avec ses appels
  est_premier   4 999      56.96 ms  99 %         56.96 ms   99 %  premiers.ry:1
  premiers          1       0.55 ms   1 %         57.63 ms  100 %  premiers.ry:8

  ligne           appels     temps
  premiers.ry:16       3  57.71 ms  100 %  print(len(premiers(5000)))
  premiers.ry:11   5 668  57.41 ms   99 %  if est_premier(n) then trouves = push(trouves n)
  premiers.ry:2        0  56.73 ms   98 %  for d in 2..n - 1 do
```

**temps propre** est le temps passé dans la fonction elle-même ; **avec ses
appels** y ajoute celui des fonctions qu'elle appelle. La première ligne est
celle à améliorer : ici, `est_premier`. Elle essaie tous les diviseurs, alors
qu'on peut s'arrêter à la racine carrée de `n`. Une ligne de plus, en haut de
sa boucle, rend ce programme plus de dix fois plus rapide :

```rythme norun
    if d * d > n then return true
```

Mesurez d'abord, changez ensuite : l'endroit lent est rarement celui qu'on croit.

## Comparer deux façons : rythme bench

Deux programmes donnent la même réponse. Lequel est le plus rapide ? Voici
`boucle.ry` :

```rythme
total = 0
for n in 1..200000 do total += n
print(total)
```

et `formule.ry` :

```rythme
n = 200000
print(n * (n + 1) // 2)
```

```sh
rythme bench boucle.ry formule.ry
```

```text
  programme     temps              entre
  boucle.ry   9.88 ms  9.76 ms – 9.99 ms
  formule.ry  2.15 ms  2.02 ms – 2.29 ms  4.6 fois plus rapide

30 lancements de chacun, démarrage compris. Le temps est la médiane ; 8 lancements sur 10 sont dans l'intervalle.
```

Rythme lance chaque programme plusieurs fois, parce qu'un seul lancement peut
tomber sur un mauvais moment. Il ne parle d'une différence que si elle est
sûre. Vos temps seront différents : c'est l'écart entre les deux qui compte.

## Où ranger ses tests

**À côté du code.** C'est le plus simple : les tests d'une fonction sont
juste sous elle, dans le même fichier. Quand vous modifiez la fonction, ses
tests sont sous vos yeux.

**Dans un fichier à part.** Pour un module (voir
[les modules](modules.md)), on peut aussi écrire les tests dans un autre
fichier, qui l'utilise avec `use`. Voici `geometrie_test.ry`, à côté de
`geometrie.ry` :

```rythme norun
use geometrie

test "l'aire d'un rectangle de 2 sur 3" = assert_eq(geometrie.aire_rectangle(2 3) 6)

test "l'aire d'un carré de côté 4" = assert_eq(geometrie.aire_carre(4) 16)
```

**Tout un dossier d'un coup.** `rythme test .` lance les tests de tous les
fichiers `.ry` du dossier (et de ses sous-dossiers) :

```sh
rythme test .
```

```text
Exécution de 3 test(s) de ./calculs.ry
  ✓ le double de 21 est 42
  ✓ le double garde le signe
  ✓ la moyenne de 10, 12 et 14
Exécution de 2 test(s) de ./geometrie_test.ry
  ✓ l'aire d'un rectangle de 2 sur 3
  ✓ l'aire d'un carré de côté 4
2 fichier(s), 5 test(s) : 5 réussi(s), 0 échoué(s) (1 ms)
```

Dans un projet créé avec `rythme new`, les tests vont dans le dossier
`tests/`, et `rythme test` tout court les lance (voir
[organiser un projet](projet.md)).

## Erreurs fréquentes

### Oublier les guillemets autour du nom

```rythme norun
fn double(x) = x * 2

test double = assert_eq(double(21) 42)
```

```text
erreur[E001]: il faut ici le nom du test, sous forme de texte, mais il y a le nom `double`
 --> calculs.ry:3:6
  |
3 | test double = assert_eq(double(21) 42)
  |      ^^^^^^ il faut ici le nom du test, sous forme de texte
  |
  = aide: exemple : `test "l'addition marche" = assert_eq(1 + 1 2)`
  = en savoir plus : `rythme explain E001`
```

Correction : le nom est un texte, `test "le double de 21" = ...`.

### Écrire un test dans une fonction

```rythme norun
fn double(x)
  test "le double" = assert_eq(x * 2 42)
  x * 2
end
```

```text
erreur[E001]: `test` ne peut être utilisé qu'au premier niveau d'un fichier
 --> calculs.ry:2:3
  |
2 |   test "le double" = assert_eq(x * 2 42)
  |   ^^^^
  |
  = aide: déplacez-le en dehors de la fonction ou du bloc
  = en savoir plus : `rythme explain E001`
```

Correction : écrivez le test **après** la fonction, au premier niveau, sans
retrait : `test "le double de 21" = assert_eq(double(21) 42)`.

### Comparer avec == au lieu d'assert_eq

Un test qui finit par `false` échoue, mais sans dire pourquoi :

```rythme
fn double(x) = x * 2

test "le double de 3" = double(3) == 7
```

```text
Exécution de 1 test(s)
  ✗ le double de 3
erreur[E015]: le test a renvoyé `false`
 --> calculs.ry:3:1
  |
3 | test "le double de 3" = double(3) == 7
  | ^^^^^^^^^^^^^^^^^^^^^
  |
  = aide: utilisez `assert_eq(obtenu attendu)` pour voir les valeurs
  = en savoir plus : `rythme explain E015`

1 test(s) : 0 réussi(s), 1 échoué(s) (0 ms)
```

Correction : `test "le double de 3" = assert_eq(double(3) 6)`. En cas
d'échec, `assert_eq` montre la valeur obtenue et la valeur attendue.

## Testez-vous

1. Que fait `rythme run` d'un fichier qui contient des tests ?

> **Réponse**
>
> Il ignore les tests et lance le programme normalement. Seul
> `rythme test` exécute les tests (et saute alors les autres lignes du
> premier niveau, comme les `print`).

2. Écrivez un test qui vérifie que `upper("rythme")` donne `"RYTHME"`.

> **Réponse**
>
> ```rythme
> test "upper met en majuscules" = assert_eq(upper("rythme") "RYTHME")
> ```

3. Comment lancer seulement les tests dont le nom contient « moyenne » ?

> **Réponse**
>
> `rythme test calculs.ry --filter moyenne`.

## En résumé

- `test "nom" = assert_eq(obtenu attendu)` écrit un test sur une ligne ;
  `test "nom"` ... `end` en écrit un de plusieurs lignes.
- `assert_eq` compare deux valeurs, `assert(condition message)` vérifie une
  condition.
- `rythme test fichier.ry` lance les tests ; `rythme run` les ignore.
- Un test qui échoue montre son nom, la ligne, et ce qui était obtenu et
  attendu.
- `--filter mot` choisit des tests, `--watch` les relance à chaque
  modification, `rythme test .` lance tout le dossier.
- `requires` et `ensures` sont vérifiés à chaque appel ; `rythme prouver` dit
  lesquels sont vrais pour toutes les valeurs.
- Un test échoue s'il s'arrête sur une erreur ou finit par `false`,
  `Err(...)` ou `None` : `?` y est permis.

Suite : [Bien écrire du Rythme](style.md)
