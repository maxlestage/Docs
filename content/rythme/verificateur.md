# Le vérificateur et les messages d'erreur

Avant d'exécuter la moindre ligne, Rythme relit tout votre programme pour y chercher des erreurs : cette page explique ce qu'il vérifie, comment lire ses messages, et comment s'en servir pour corriger vite.

> **Objectifs :**
>
> - vous saurez ce que vérifie Rythme avant d'exécuter un programme, et lancer `rythme check` ;
> - vous saurez lire un message : où, pourquoi, comment corriger ;
> - vous saurez faire la différence entre une erreur (`E…`) et un avertissement (`W…`) ;
> - vous saurez obtenir l'explication d'un code avec `rythme explain` ;
> - vous saurez reconnaître les fautes de frappe et les habitudes venues d'autres langages.

## Vérifier avant d'exécuter

Pensez au correcteur d'orthographe d'un traitement de texte : il souligne
les fautes **avant** que vous n'envoyiez la lettre. Rythme fait pareil avec
votre code. Chaque programme est lu et vérifié **en entier** avant de
démarrer, par `rythme fichier.ry` comme par `rythme test`. S'il y a une
erreur, rien ne s'exécute.

`rythme check` fait seulement cette vérification, sans rien lancer :

```rythme
fn double(x) = x * 2

print(double(21))
```

```sortie
42
```

```text
$ rythme check ok.ry
✓ ok.ry : aucun problème trouvé
```

Le vérificateur regarde **tout** le code, même celui qui ne s'exécute pas
à chaque fois. Ici, la fonction `rapport` n'est jamais appelée, et
pourtant ses erreurs sont trouvées :

```rythme norun
fn aire(largeur hauteur) = largeur * hauteru

fn rapport()
  total = aire(2)
  print(totl)
end

prix = "10"
print(prix * 2)
```

```text
$ rythme check main.ry
erreur[E003]: nom inconnu `hauteru`
 --> main.ry:1:38
  |
1 | fn aire(largeur hauteur) = largeur * hauteru
  |                                      ^^^^^^^ non défini
  |
  = aide: vouliez-vous dire `hauteur` ?
  = en savoir plus : `rythme explain E003`

erreur[E004]: `aire` attend 2 arguments, mais en a reçu 1
 --> main.ry:4:11
  |
4 |   total = aire(2)
  |           ^^^^^^^ 1 argument(s) ici
  |
1 | fn aire(largeur hauteur) = largeur * hauteru
  |    ---- définie ici
  |
  = aide: utilisation : `aire(largeur hauteur)`
  = en savoir plus : `rythme explain E004`

erreur[E003]: nom inconnu `totl`
 --> main.ry:5:9
  |
5 |   print(totl)
  |         ^^^^ non défini
  |
  = aide: vouliez-vous dire `total` ?
  = en savoir plus : `rythme explain E003`

erreur[E005]: impossible d'utiliser `*` avec Text et Int
 --> main.ry:9:12
  |
9 | print(prix * 2)
  |            ^ Text * Int 2
  |
  = aide: convertissez d'abord le texte en nombre, avec `int(t)` ou `float(t)`
  = aide: pour répéter un texte ou une liste, utilisez `repeat(x n)`
  = en savoir plus : `rythme explain E005`

avertissement[W001]: `total` n'est jamais utilisé
 --> main.ry:4:3
  |
4 |   total = aire(2)
  |   ^^^^^
  |
  = aide: supprimez-le, ou nommez-le `_total` si c'est voulu

✗ main.ry : 4 erreur(s)
```

Tous les problèmes arrivent **d'un coup**, les erreurs d'abord : vous
pouvez tout corriger en une fois. Seule exception : une erreur de
[syntaxe](../debuter/glossaire.md#syntaxe) (une parenthèse oubliée, par
exemple) arrête la lecture à la première, car la suite ne peut plus être
comprise.

## Ce que le vérificateur trouve

Avant l'exécution, Rythme trouve notamment :

- les noms inconnus, souvent des fautes de frappe (E003) ;
- les valeurs utilisées avant d'être définies (E003) ;
- les appels avec trop ou trop peu d'arguments (E004) ;
- les fonctions qui essaient de changer un nom défini en dehors d'elles (E011) ;
- les lignes qui calculent une valeur sans rien en faire (E024) ;
- les opérations qui échoueraient à coup sûr, comme `"a" * 2` (E005) ;
- les `if` sans `else` dont la valeur est utilisée (E019) ;
- les mots d'autres langages, comme `break` ou `null` (E001).

Ce qui dépend des valeurs reçues pendant l'exécution (une division par une
valeur qui vaudra zéro, un indice trop grand...) ne peut être trouvé
qu'en lançant le programme. Le vérificateur ne signale que ce dont il est
**sûr**.

## Lire un message : où, pourquoi, comment

Prenons le message E004 ci-dessus, morceau par morceau :

```text
erreur[E004]: `aire` attend 2 arguments, mais en a reçu 1
 --> main.ry:4:11
  |
4 |   total = aire(2)
  |           ^^^^^^^ 1 argument(s) ici
  |
1 | fn aire(largeur hauteur) = largeur * hauteru
  |    ---- définie ici
  |
  = aide: utilisation : `aire(largeur hauteur)`
  = en savoir plus : `rythme explain E004`
```

1. **Pourquoi** : la première ligne donne le code (`E004`) et ce qui ne va
   pas, en une phrase.
2. **Où** : `main.ry:4:11` veut dire fichier `main.ry`, ligne 4, colonne 11.
   Puis la ligne elle-même, avec des `^` sous l'endroit exact.
3. **Le contexte** : un autre endroit lié, marqué de `-` : ici, la
   définition de `aire`, pour comparer.
4. **Comment corriger** : les lignes `= aide:` proposent une solution, et
   `= note:` donne une information de plus.
5. **Pour aller plus loin** : la commande qui explique ce code.

Lisez dans cet ordre : la phrase, l'endroit, puis l'aide. La plupart du
temps, l'aide suffit.

## Erreurs et avertissements

Un message commence par `erreur` ou par `avertissement` :

- une **erreur** (code `E…`) empêche le programme de démarrer ;
- un **avertissement** (code `W…`) signale un problème *probable*, mais le
  programme s'exécute quand même.

```rythme
fn moitie(x)
  inutile = x + 1
  x / 2
end

print(moitie(10))
```

```text
avertissement[W001]: `inutile` n'est jamais utilisé
 --> moitie.ry:2:3
  |
2 |   inutile = x + 1
  |   ^^^^^^^
  |
  = aide: supprimez-le, ou nommez-le `_inutile` si c'est voulu
```

Le programme a bien affiché `5.0`. Mais un avertissement cache souvent un
oubli : ici, un calcul qui ne sert à rien. Prenez l'habitude de corriger
aussi les avertissements. Si un nom inutilisé est voulu, commencez-le par
`_` : `_inutile`.

## Les fautes de frappe

Quand un nom est inconnu, Rythme cherche le nom existant le plus proche :

```text
erreur[E003]: nom inconnu `pirnt`
 --> main.ry:1:1
  |
1 | pirnt("bonjour")
  | ^^^^^ non défini
  |
  = aide: vouliez-vous dire `print` ?
  = en savoir plus : `rythme explain E003`
```

Il connaît aussi les noms d'autres langages. `lenght` (faute de frappe
fréquente) ou `strlen` (le nom en C) donnent la même aide :

```text
erreur[E003]: nom inconnu `strlen`
 --> main.ry:1:7
  |
1 | print(strlen("abc"))
  |       ^^^^^^ non défini
  |
  = aide: en Rythme, cela s'appelle `len`
  = en savoir plus : `rythme explain E003`
```

## Les habitudes d'autres langages

Si vous avez déjà programmé, certains réflexes ne marchent pas en Rythme.
Chacun reçoit un message qui explique quoi écrire à la place.

**Les deux points.** En Python, une boucle s'ouvre avec `:`. En Rythme, c'est
avec `do` :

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

En suivant l'aide :

```rythme
for x in [1 2 3] do
  print(x)
end
```

```sortie
1
2
3
```

**`break`.** On ne sort pas d'une boucle avec `break`, mais avec la condition
d'un `while`, ou avec `return` dans une fonction :

```text
erreur[E001]: `break` n'est pas utilisé en Rythme
 --> main.ry:2:18
  |
2 |   if x == 2 then break
  |                  ^^^^^ vient d'un autre langage
  |
  = aide: Rythme n'a pas de `break` : dites dans la condition quand la boucle continue (`while not trouve and i < n do`),
      ou mettez la boucle dans une fonction et quittez-la avec `return`
  = en savoir plus : `rythme explain E001`
```

**`null`.** Une valeur absente est `None` (voir [gérer les erreurs](erreurs.md)) :

```text
erreur[E001]: `null` n'est pas utilisé en Rythme
 --> main.ry:1:7
  |
1 | nom = null
  |       ^^^^ vient d'un autre langage
  |
  = aide: Rythme n'a pas de null : utilisez `None` pour « pas de valeur » et `Some(x)` pour une valeur
  = en savoir plus : `rythme explain E001`
```

**`++`.** Pour ajouter 1 à un nom, écrivez `+= 1` :

```text
erreur[E018]: `++` n'est pas un opérateur en Rythme
 --> main.ry:2:6
  |
2 | total++
  |      ^^
  |
  = aide: pour ajouter un, écrivez `x += 1` ;
      pour joindre deux listes ou deux textes, utilisez `+` : `[1] + [2]`
  = en savoir plus : `rythme explain E018`
```

```rythme
total = 0
total += 1

print(total)
```

```sortie
1
```

De même, `&&` reçoit l'aide « utilisez `and` », et `'bonjour'` l'aide
« les textes s'écrivent entre guillemets droits ».

## Le vérificateur devine ce que veulent vos fonctions

Le vérificateur regarde aussi **comment** une fonction utilise ses
paramètres. `cote * cote` demande des nombres : appeler `aire` avec un
texte échouerait à chaque fois, et c'est dit avant l'exécution.

```text
erreur[E005]: impossible d'utiliser `*` avec Text et Text
 --> main.ry:2:7
  |
2 | print(aire("grand"))
  |       ^^^^^^^^^^^^^ `aire` s'arrête sur cette erreur, à chaque fois
  |
1 | fn aire(cote) = cote * cote
  |                      - dans `aire` : Text "grand" * Text "grand"
  |
  = note: d'après la façon dont `aire` utilise `cote`, il doit être de type `Int` ou `Float`
  = en savoir plus : `rythme explain E005`
```

La note se lit ainsi : `cote` doit être un nombre, entier (`Int`) ou à
virgule (`Float`).

## Les codes et rythme explain

Chaque erreur et chaque avertissement a un code. `rythme explain CODE`
donne une explication plus longue, avec des exemples justes et faux :

```text
$ rythme explain E005
E005 — Mauvaise sorte de valeur

L'opération ne fonctionne pas avec cette sorte de valeur.

Faux :   "3" * 2                  ("3" est un texte)
Juste :  int("3") * 2             (le convertir d'abord)
Faux :   "majeur : " + true
Juste :  "majeur : {true}"        (insérer la valeur dans le texte)

Seul `+` assemble un texte et un nombre, en un texte : "âge : " + 36 donne
"âge : 36", et "1" + 1 donne "11". Ainsi "Total : " + a + b colle a, puis b :
pour les additionner d'abord, écrivez "Total : {a + b}".

Les conditions doivent être true ou false :
Faux :   if len(liste) then ... else ...
Juste :  if len(liste) > 0 then ... else ...

Quand la nature des valeurs est certaine, `rythme check` trouve cette erreur
avant l'exécution, même dans du code qui ne s'exécute pas à chaque fois, et
dans les appels qui donnent à une fonction ce qu'elle ne peut pas utiliser :
`aire("grand")` quand `aire(cote)` calcule `cote * cote`.

Certaines fonctions donnent une Option, `Some(valeur)` ou `None` (first, last,
find, get, index_of), ou un Result, `Ok(valeur)` ou `Err(raison)` (parse_int,
read_file). Sortez la valeur avant de vous en servir :
Faux :   parse_int("3") * 2
Juste :  unwrap_or(parse_int("3") 0) * 2     (0 après un échec)
Juste :  match parse_int("3")                (les deux cas)
           Ok(n) -> print(n * 2)
           Err(raison) -> print(raison)
         end
Dans une fonction, `parse_int(t)?` prend la valeur, ou renvoie l'Err aussitôt.
```

`rythme help E005` donne la même explication, et `rythme explain` sans code
liste tous les codes. Les plus fréquents :

| Code | En une ligne |
|------|--------------|
| E001 | erreur de syntaxe, ou mot d'un autre langage (`null`, `break`, `def`) |
| E002 | un texte jamais fermé : il manque un `"` |
| E003 | nom inconnu : faute de frappe, ou nom utilisé avant sa définition |
| E004 | mauvais nombre d'arguments |
| E005 | mauvaise sorte de valeur (`"a" * 2`, une condition qui n'est pas un Bool) |
| E006 | aucun cas d'un `match` ou d'une fonction ne correspond |
| E007 | indice hors limites (`liste[10]`) |
| E008 | division par zéro |
| E010 | champ inconnu dans un enregistrement |
| E011 | nom déjà pris par une fonction ou un type, ou changé depuis une fonction qui ne l'a pas défini |
| E013 | `unwrap` sur `None` ou `Err(...)` |
| E016 | `?` ou `return` hors d'une fonction, ou `?` sur autre chose qu'une Option ou un Result |
| E019 | `if` sans `else`, alors que sa valeur est utilisée |
| E020 | il manque un `end` |
| E024 | une ligne calcule une valeur dont rien ne se sert |
| E028 | une écriture retirée dans Rythme 3.0, comme `print x` sans parenthèses |
| W001 | un nom local jamais utilisé |
| W002 | un cas oublié dans un `match` ou une fonction |
| W003 | une définition cache une fonction intégrée (`len = 3`) |
| W005 | dans une fonction, `x.nom()` alors qu'aucune fonction ne s'appelle `nom` |
| W008 | le résultat d'une fonction est perdu (`push(liste x)` seul sur sa ligne) |
| W012 | un espace mal placé (`y = x -1`, `print(f (2))`) |

## Erreurs fréquentes

### Chercher l'erreur seulement à la ligne indiquée

```rythme norun
prix = "12"
remise = 2
print(prix - remise)
```

```text
erreur[E005]: impossible d'utiliser `-` avec Text et Int
 --> main.ry:3:12
  |
3 | print(prix - remise)
  |            ^ Text - Int
  |
  = aide: convertissez d'abord le texte en nombre, avec `int(t)` ou `float(t)`
  = en savoir plus : `rythme explain E005`
```

Le message montre la ligne 3. Pourtant cette ligne est juste : l'erreur est à
la ligne 1, où `12` est entre guillemets. C'est un texte, pas un nombre.
Rythme montre l'endroit où le calcul est impossible. Quand la ligne indiquée
semble juste, regardez d'où viennent ses valeurs. Correction : `prix = 12`.

### Ignorer un avertissement

```rythme
liste = [3 1 2]
push(liste 4)
print(liste)
```

```text
avertissement[W008]: le résultat de `push` est perdu
 --> main.ry:2:1
  |
2 | push(liste 4)
  | ^^^^^^^^^^^^^ cette valeur est perdue
  |
  = aide: `push(list x)` donne une nouvelle valeur, et ne modifie rien : `liste` reste comme il est.
      Pour changer `liste`, donnez-lui la nouvelle valeur :
        liste = push(liste 4)
```

Le programme tourne, mais affiche `[3 1 2]` : le 4 n'est pas là.
L'avertissement l'avait dit, et il donne la correction :
`liste = push(liste 4)`.

### Écrire une fonction avec une majuscule

```rythme norun
print(Upper("x"))
```

```text
erreur[E003]: nom inconnu `Upper`
 --> main.ry:1:7
  |
1 | print(Upper("x"))
  |       ^^^^^ non défini
  |
  = aide: vouliez-vous dire `upper` ? (majuscules et minuscules sont différentes)
  = en savoir plus : `rythme explain E003`
```

Un nom qui commence par une majuscule est un type ou un constructeur, pas
une fonction. Les fonctions s'écrivent en minuscules : `upper("x")`.

## Testez-vous

**Question 1 :** un programme a deux avertissements et aucune erreur.
S'exécute-t-il ?

> **Réponse**
>
> Oui. Les avertissements sont affichés, puis le programme s'exécute. Seule
> une erreur empêche le démarrage.

**Question 2 :** que veut dire `--> notes.ry:12:5` ?

> **Réponse**
>
> Le problème est dans le fichier `notes.ry`, à la ligne 12, colonne 5.

**Question 3 :** vous voyez `erreur[E016]` et ne comprenez pas le
message. Que faites-vous ?

> **Réponse**
>
> `rythme explain E016`, comme le propose la dernière ligne du message :
> vous obtenez une explication détaillée, avec des exemples.

## En résumé

- Rythme vérifie tout le programme avant de l'exécuter ; `rythme check` ne
  fait que cette vérification.
- Un message dit **pourquoi** (la première ligne), **où** (fichier, ligne,
  colonne, `^`) et **comment corriger** (`= aide:`).
- Une erreur `E…` empêche le démarrage ; un avertissement `W…` non, mais il
  signale souvent un vrai oubli.
- Les fautes de frappe et les mots d'autres langages (`break`, `null`, `def`,
  `x++`) reçoivent une suggestion.
- `rythme explain CODE` explique chaque code, avec des exemples.

Suite : [comprendre un calcul étape par étape](etapes.md).
