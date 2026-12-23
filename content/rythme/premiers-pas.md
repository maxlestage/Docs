# Premiers pas

Cette page présente les bases de Rythme : donner un nom à une valeur, changer la valeur d'un nom, les sortes de valeurs, les calculs, les textes, l'affichage et les commentaires.

> **Objectifs :**
>
> - vous saurez donner un nom à une valeur, puis donner à ce nom une nouvelle valeur ;
> - vous saurez reconnaître les sortes de valeurs simples : `Int`, `Float`, `Text`, `Bool` ;
> - vous saurez calculer avec `+`, `-`, `*`, `/`, `//`, `%` et `**` ;
> - vous saurez insérer une valeur dans un texte et l'afficher ;
> - vous saurez écrire un commentaire.

## Donner un nom à une valeur

Une [valeur](../debuter/glossaire.md#valeur) est une donnée : un nombre, un
texte... Pour la retrouver plus tard, on lui donne un **nom**. On écrit le
nom, `=`, puis la valeur :

```rythme
nom = "Ada"
naissance = 1815
print(nom naissance)
```

```sortie
Ada 1815
```

Ligne par ligne :

- `nom = "Ada"` range le texte `"Ada"` sous le nom `nom` ;
- `naissance = 1815` fait de même avec le nombre 1815 ;
- `print(nom naissance)` retrouve les deux valeurs grâce à leurs noms, puis
  les affiche.

Imaginez une étiquette collée sur une boîte : `nom` est l'étiquette, `"Ada"`
est ce qu'il y a dans la boîte. Ailleurs, on appelle cela une
[variable](../debuter/glossaire.md#variable).

`print` affiche ses valeurs séparées par une espace, puis passe à la ligne.

## Donner une nouvelle valeur à un nom

Un score monte, un total grandit, un compte à rebours descend : un programme
a souvent besoin de changer la valeur d'un nom. Écrivez de nouveau le nom,
`=`, puis la nouvelle valeur :

```rythme
total = 10
print(total)
total = total + 5
print(total)
```

```sortie
10
15
```

Ligne par ligne :

- `total = 10` : le nom `total` désigne 10, et `print` l'affiche ;
- `total = total + 5` : Rythme calcule d'abord ce qui est à droite du `=`,
  avec l'ancienne valeur : 10 + 5. Puis il donne le résultat, 15, au nom
  `total` ;
- le dernier `print` affiche la nouvelle valeur, 15.

L'étiquette `total` a été décollée de la première boîte, puis collée sur une
autre. Le signe `=` ne veut donc pas dire « est égal à », comme en
mathématiques : il veut dire « reçoit la valeur ».

Changer un nom ainsi est si courant qu'il existe une forme courte :

```rythme
score = 10
score += 5
score -= 3
score *= 2
print(score)
```

```sortie
24
```

Ligne par ligne :

- `score += 5` est la forme courte de `score = score + 5` : `score` vaut 15 ;
- `score -= 3` enlève 3 : `score` vaut 12 ;
- `score *= 2` multiplie par 2 : `score` vaut 24. Il existe aussi `/=`, qui
  divise.

**À vous :** donnez le nom `pommes` à la valeur 4, ajoutez 3 à `pommes`,
puis affichez `pommes`.

> **Solution**
>
> ```rythme
> pommes = 4
> pommes += 3
> print(pommes)
> ```
>
> ```sortie
> 7
> ```

### Le nom change, pas la valeur

L'étiquette peut changer de boîte, mais ce qu'il y a **dans** une boîte ne
change jamais. On dit qu'une valeur est
[immuable](../debuter/glossaire.md#immuable). Par exemple, la fonction
`upper` met un texte en majuscules. Elle ne touche pas au texte de départ :
elle en donne un nouveau.

```rythme
nom = "ada"
print(upper(nom))
print(nom)
nom = upper(nom)
print(nom)
```

```sortie
ADA
ada
ADA
```

Ligne par ligne :

- `print(upper(nom))` affiche le nouveau texte, `ADA` ;
- `print(nom)` affiche toujours `ada` : le nom `nom` n'a pas changé ;
- `nom = upper(nom)` donne le nouveau texte au nom `nom` : cette fois, il a
  changé, et `print` affiche `ADA`.

> **À retenir :** pour garder un résultat, donnez-lui un nom, avec `=`. Ce
> peut être un nouveau nom, ou un nom qui existe déjà.

## Les sortes de valeurs

On ne fait pas la même chose avec toutes les valeurs : on additionne deux
nombres, on met un texte en majuscules, mais un nombre en majuscules n'a pas
de sens. Connaître la sorte d'une valeur, c'est savoir ce qu'on peut en faire.

Chaque valeur a une sorte, son [type](../debuter/glossaire.md#type). Voici
les quatre plus simples :

| Sorte | Exemples | Pour quoi |
|-------|----------|-----------|
| `Int` | `42`, `-7`, `1_000_000` | les nombres [entiers](../debuter/glossaire.md#entier) |
| `Float` | `3.14`, `2.0` | les nombres à virgule, ou [flottants](../debuter/glossaire.md#flottant) |
| `Text` | `"bonjour"` | les textes, ou [chaînes de caractères](../debuter/glossaire.md#chaine-de-caracteres) |
| `Bool` | `true`, `false` | vrai ou faux, les [booléens](../debuter/glossaire.md#booleen) |

Le `_` dans `1_000_000` sert seulement à lire plus facilement. Un nombre à
virgule s'écrit avec un **point** : `3.14`, pas `3,14`.

`type_of` donne la sorte d'une valeur :

```rythme
print(type_of(42) type_of(3.14) type_of("salut") type_of(true))
```

```sortie
Int Float Text Bool
```

Un `Float` s'affiche toujours avec un point, même quand il est rond : `2.0`.
On ne le confond donc jamais avec l'`Int` `2`.

## Calculer

Un programme sert très souvent à calculer : le total des courses, une
moyenne, un partage. Comme sur une calculatrice, vous écrivez le calcul et
Rythme donne le résultat.

Voici les **opérateurs** de calcul :

| Opérateur | Veut dire | Exemple | Résultat |
|-----------|-----------|---------|----------|
| `+` | plus | `7 + 2` | `9` |
| `-` | moins | `7 - 2` | `5` |
| `*` | fois | `7 * 2` | `14` |
| `/` | divisé par | `7 / 2` | `3.5` |
| `//` | division entière | `7 // 2` | `3` |
| `%` | reste de la division | `7 % 2` | `1` |
| `**` | puissance | `7 ** 2` | `49` |

```rythme
print(2 + 3 * 4 (2 + 3) * 4)
print(7 / 2 6 / 3 7 // 2 7 % 3 2 ** 10)
```

```sortie
14 20
3.5 2.0 3 1 1024
```

Quelques règles à connaître :

- `*`, `/`, `//` et `%` passent avant `+` et `-`, comme à l'école. Les
  parenthèses changent l'ordre.
- `/` donne **toujours** un `Float`, même quand la division tombe juste :
  `6 / 3` vaut `2.0`.
- `//` donne la **division entière** : combien de fois 2 entre dans 7 ?
  3 fois. `%` donne ce qui reste : 7 = 3 × 2 + **1**.
- `%` sert souvent à savoir si un nombre est pair : `n % 2 == 0`.

Pensez à des bonbons : 7 bonbons pour 2 enfants, chacun en a `7 // 2`,
donc 3, et il en reste `7 % 2`, donc 1.

Les nombres entiers n'ont pas de limite de taille :

```rythme
print(2 ** 100)
```

```sortie
1267650600228229401496703205376
```

Pour arrondir ou convertir un nombre :

```rythme
print(round(3.7) round(3.14159 2) int(3.9) float(2))
```

```sortie
4 3.14 3 2.0
```

`round(x)` arrondit à l'entier le plus proche, `round(x 2)` garde deux
décimales, `int` coupe les décimales, `float` donne un nombre à virgule.

**À vous :** 17 bonbons sont partagés entre 5 enfants. Écrivez un programme
qui affiche combien chaque enfant en reçoit, puis combien il en reste.

> **Solution**
>
> ```rythme
> bonbons = 17
> enfants = 5
> print(bonbons // enfants bonbons % enfants)
> ```
>
> ```sortie
> 3 2
> ```

## Les textes et l'insertion

Un programme parle souvent à la personne qui l'utilise : « Bonjour, Ada »,
« Total : 15 euros ». Il doit donc fabriquer des phrases qui contiennent des
valeurs, un peu comme un formulaire à trous qu'on remplit.

Un texte s'écrit entre guillemets droits `"`. Pour mettre une valeur dans un
texte, écrivez-la entre accolades `{...}` : c'est l'**insertion**.

```rythme
nom = "Ada"
age = 36
print("{nom} a {age} ans.")
print("Dans dix ans : {age + 10} ans.")
```

```sortie
Ada a 36 ans.
Dans dix ans : 46 ans.
```

Ligne par ligne :

- `nom` désigne `"Ada"` et `age` désigne 36 ;
- dans `"{nom} a {age} ans."`, Rythme remplace `{nom}` par Ada et `{age}` par
  36, puis affiche la phrase ;
- à la dernière ligne, il calcule d'abord `age + 10`, soit 46, puis l'insère
  dans le texte.

Entre les accolades, on peut donc écrire un calcul, pas seulement un nom.

`+` met deux textes bout à bout. Il colle aussi un nombre à un texte :

```rythme
age = 36
print("Bon" + "jour")
print("âge : " + age)
```

```sortie
Bonjour
âge : 36
```

Pour une phrase entière, les accolades se lisent mieux : `"{nom} a {age} ans."`.

> **Attention :** seul `+` accepte un texte et un nombre. `"3" * 2` est une
> erreur, car `"3"`, avec ses guillemets, est un texte (voir
> [les erreurs fréquentes](#erreurs-frequentes)).

Quelques fonctions utiles sur les textes (la page
[travailler avec du texte](texte.md) en montre bien d'autres) :

```rythme
print(upper("salut") len("été") trim("  ok  ") split("a,b,c" ","))
```

```sortie
SALUT 3 ok ["a" "b" "c"]
```

`upper` met en majuscules, `len` compte les caractères, `trim` enlève les
espaces autour, `split` découpe en morceaux.

**À vous :** donnez le nom `croissants` à 3 et le nom `prix_unitaire` à 2.
Avec l'insertion, affichez la phrase `3 croissants coûtent 6 euros.`

> **Solution**
>
> ```rythme
> croissants = 3
> prix_unitaire = 2
> print("{croissants} croissants coûtent {croissants * prix_unitaire} euros.")
> ```
>
> ```sortie
> 3 croissants coûtent 6 euros.
> ```

## Afficher avec print

Afficher, c'est votre seule façon de voir ce que fait un programme : sans
`print`, il calcule en silence et vous ne voyez rien.

Les parenthèses sont obligatoires : `print(...)`. Entre elles, vous pouvez
donner une ou plusieurs valeurs :

```rythme
print("une seule valeur")
print("deux valeurs :" 1 + 1)
print("trois valeurs :" 10 20)
```

```sortie
une seule valeur
deux valeurs : 2
trois valeurs : 10 20
```

Ligne par ligne :

- la première ligne donne une valeur à `print` : un texte ;
- la deuxième en donne deux : un texte et le calcul `1 + 1`. Rythme calcule 2,
  puis affiche les deux ;
- la dernière en donne trois : un texte et deux nombres.

Une espace suffit pour séparer les valeurs, et elles s'affichent aussi
séparées par une espace. (Vous pouvez écrire une virgule entre elles, mais
elle ne sert à rien.)

> **Attention :** mettez une espace **de chaque côté** du signe moins.
> `print(10 - 4)` affiche `6`. Mais `print(10 -4)` affiche `10 -4` : Rythme y
> voit deux valeurs, 10 et -4.

## Les commentaires

`#` commence un **commentaire**, jusqu'à la fin de la ligne. Rythme
l'ignore : c'est une note pour les humains, vous compris dans trois mois.

```rythme
# Un commentaire ordinaire.
prix = 12  # un commentaire après du code
print(prix * 2)
```

```sortie
24
```

Ligne par ligne :

- la première ligne n'est qu'un commentaire : Rythme la saute ;
- `prix = 12` est exécuté, et le commentaire qui le suit est ignoré ;
- `print(prix * 2)` calcule 12 × 2 et affiche 24.

Vous croiserez aussi `##`, deux dièses : c'est un commentaire qui décrit la
fonction écrite juste en dessous (voir
[documenter avec rythme doc](projet.md#documenter-avec-rythme-doc)).

## Des accents dans les noms

> **Note :** cette partie peut attendre. Lisez-la quand les bases seront solides.

Un nom bien choisi rend un programme facile à relire. Il doit cependant
suivre quelques règles.

Un nom commence par une lettre ou `_`, puis contient des lettres, des
chiffres et des `_`. Les accents sont permis :

```rythme
prénom = "Élise"
âge = 28
print("{prénom} a {âge} ans.")
```

```sortie
Élise a 28 ans.
```

Majuscules et minuscules comptent : `age` et `Age` sont deux noms
différents. Un nom qui commence par une majuscule est réservé aux types et
à leurs variantes (voir [vos propres types](types.md)).

## Erreurs fréquentes

### Ajouter à un nom qui n'a pas encore de valeur

```rythme norun
score += 10
print(score)
```

```text
erreur[E003]: `score` n'a pas encore de valeur
 --> main.ry:1:1
  |
1 | score += 10
  | ^^^^^ utilisé ici
  |
  = aide: donnez-lui une première valeur avant cette ligne, par exemple :
        score = 0
  = en savoir plus : `rythme explain E003`
```

`score += 10` veut dire `score = score + 10` : il faut donc une valeur de
départ. Écrivez `score = 0` avant. L'erreur est trouvée avant même de lancer
le programme.

### Se tromper de majuscule

```rythme norun
nom = "Ada"
print(Nom)
```

```text
erreur[E003]: nom inconnu `Nom`
 --> main.ry:2:7
  |
2 | print(Nom)
  |       ^^^ non défini
  |
  = aide: vouliez-vous dire `nom` ? (majuscules et minuscules sont différentes)
  = en savoir plus : `rythme explain E003`
```

Pour Rythme, `nom` et `Nom` sont deux noms différents. Écrivez un nom
toujours de la même façon : `print(nom)`.

### Calculer avec un nombre entre guillemets

```rythme norun
prix = "12"
print(prix * 2)
```

```text
erreur[E005]: impossible d'utiliser `*` avec Text et Int
 --> main.ry:2:12
  |
2 | print(prix * 2)
  |            ^ Text * Int 2
  |
  = aide: convertissez d'abord le texte en nombre, avec `int(t)` ou `float(t)`
  = aide: pour répéter un texte ou une liste, utilisez `repeat(x n)`
  = en savoir plus : `rythme explain E005`
```

Avec des guillemets, `"12"` est un texte, pas un nombre. Enlevez-les :
`prix = 12`.

### Écrire let ou var devant un nom

```rythme norun
let age = 36
print(age)
```

```text
erreur[E001]: `let` n'est pas utilisé en Rythme
 --> main.ry:1:1
  |
1 | let age = 36
  | ^^^ vient d'un autre langage
  |
  = aide: écrivez simplement `nom = valeur` : aucun mot-clé n'est nécessaire, et `nom = autre` le change plus tard
  = en savoir plus : `rythme explain E001`
```

Aucun mot n'est nécessaire : `age = 36`.

## Testez-vous

**Question 1 :** que valent `9 / 2`, `9 // 2` et `9 % 2` ?

> **Réponse**
>
> `4.5`, `4` et `1`. `/` donne toujours un nombre à virgule, `//` la
> division entière, `%` le reste.

**Question 2 :** qu'affiche ce programme ?

```rythme
prix = 5
quantite = 3
print("Total : {prix * quantite} euros")
```

> **Réponse**
>
> `Total : 15 euros`. Le calcul entre accolades est fait, puis inséré dans
> le texte.

**Question 3 :** vous avez `points = 10` et vous voulez 5 points de plus.
Que faut-il écrire ?

> **Réponse**
>
> `points = points + 5`, ou sa forme courte `points += 5`. Le nom `points`
> désigne alors 15. Écrire seulement `points + 5` est une erreur (E024) :
> la ligne calcule 15 mais n'en fait rien, et Rythme refuse de lancer le programme.

## En résumé

- `nom = valeur` donne un nom à une valeur. Plus tard, `nom = autre_valeur`
  lui en donne une nouvelle ; `nom += 1` est la forme courte de
  `nom = nom + 1`.
- Une valeur, elle, ne change jamais : une fonction comme `upper` en donne
  une nouvelle.
- Les sortes de valeurs simples sont `Int`, `Float`, `Text` et `Bool` ;
  `type_of` donne la sorte d'une valeur.
- `/` donne toujours un nombre à virgule, `//` la division entière, `%` le
  reste, `**` la puissance.
- `"Bonjour {nom}"` insère une valeur dans un texte ; `+` met bout à bout
  deux textes, ou un texte et un nombre.
- `print(a b)` affiche des valeurs, et `#` commence un commentaire.

Suite : [Nombres et calculs](nombres.md)
