# Écrire les types dans le code

Rythme trouve les types tout seul, mais vous pouvez aussi les écrire dans votre code : cette page montre où les écrire, lesquels existent, et comment `rythme check` s'en sert pour vous prévenir plus tôt.

> **Objectifs :**
>
> - vous saurez écrire le type des paramètres et du résultat d'une fonction ;
> - vous saurez écrire le type d'un nom, des champs d'un type et des paramètres d'un bloc ;
> - vous saurez nommer les types courants : `Int`, `Text`, `List(Int)`, `Option(Int)`... ;
> - vous saurez lire une erreur E027, et ce que l'exécution fait des types écrits ;
> - vous saurez décider quand écrire un type, et quand vous en passer.

## Des types facultatifs

Chaque valeur a un [type](../debuter/glossaire.md#type) : `12` est un
`Int`, `"Ada"` est un `Text`. Jusqu'ici, vous ne l'avez jamais écrit :
Rythme le trouve tout seul.

```rythme
print(type_of(12) type_of(2.5) type_of("Ada") type_of(true) type_of([1 2]))
```

```sortie
Int Float Text Bool List
```

Vous pouvez aussi **écrire** un type dans le code, après un `:` ou après
une flèche `->`. C'est toujours facultatif : tout ce que vous avez écrit
jusqu'ici reste juste.

Pensez à l'étiquette collée sur un bocal. Le bocal sert aussi bien sans
elle, mais avec l'étiquette, on sait ce qu'il contient sans l'ouvrir.

> **Note :** les types écrits sont récents dans Rythme. Si votre Rythme ne
> les comprend pas, installez la dernière version (voir
> [installer Rythme](introduction.md#installer-rythme)).

## Les types d'une fonction

Après chaque paramètre, écrivez `: Type`. Après la parenthèse, écrivez
`-> Type` pour le résultat :

```rythme
fn aire(l: Int h: Int) -> Int = l * h

print(aire(3 4))
```

```sortie
12
```

Lisez : « `aire` prend `l`, un Int, et `h`, un Int, et donne un Int ».
Sans les types, `fn aire(l h) = l * h` calcule exactement la même chose.

Vous pouvez n'écrire qu'une partie des types. Ici, `pourcent` n'en a pas,
et `remise` n'annonce pas son résultat :

```rythme
fn ttc(prix: Float taux: Float) -> Float = prix * (1 + taux)
fn remise(prix: Float pourcent) = prix - prix * pourcent / 100

print(ttc(10.0 0.2) remise(80.0 25))
```

```sortie
12.0 60.0
```

## Le type d'un nom

Un nom peut aussi porter son type, entre le nom et le `=` :

```rythme
total: Float = 0.0
eleve: Text = "Ada"
notes: List(Int) = [12 15 9]

print(total eleve notes)
```

```sortie
0.0 Ada [12, 15, 9]
```

`List(Int)` se lit « une liste de Int ». La section suivante présente les
autres types.

> **Attention :** mettez une espace après le `:`. Collé, `total:Float` est
> une erreur de syntaxe (E001), et son message vous rappelle l'espace.

## Les types que vous pouvez écrire

Ce sont les noms que vous lisez déjà dans les messages d'erreur et dans
`type_of`. Les plus utiles :

| Type écrit | Ce qu'il décrit | Une valeur de ce type |
|------------|-----------------|-----------------------|
| `Int` | un nombre entier | `12` |
| `Float` | un nombre avec des décimales | `2.5` |
| `Text` | un texte | `"Ada"` |
| `Bool` | vrai ou faux | `true` |
| `List(Int)` ou `[Int]` | une liste de Int | `[12 15 9]` |
| `Option(Int)` | un Int qui peut manquer | `Some(12)`, `None` |
| `Result(Int Text)` | un Int, ou une erreur qui est un Text | `Ok(12)`, `Err("vide")` |
| `{nom: Text}` | un enregistrement qui a au moins un champ `nom` | `{nom: "Ada" note: 19}` |
| `fn(Int) -> Bool` | une fonction qui prend un Int et donne un Bool | `fn(n) = n >= 10` |
| `Forme` | un type à vous, créé avec `type` | `Cercle(1.0)` |
| `a` | n'importe quel type | voir la fin de cette page |

Voici quatre fonctions pour des notes d'élèves, chacune avec ses types :

```rythme
fn moyenne(notes: List(Int)) -> Float = sum(notes) / len(notes)
fn premiere(notes: [Int]) -> Option(Int) = first(notes)
fn presenter(eleve: {nom: Text note: Int}) -> Text = "{eleve.nom} : {eleve.note}/20"
fn garder(notes: List(Int) critere: fn(Int) -> Bool) -> List(Int) = filter(notes critere)

notes = [12 15 9]
print(moyenne(notes) premiere(notes))
print(presenter({nom: "Ada" note: 19 classe: "3B"}))
print(garder(notes fn(n) = n >= 10))
```

```sortie
12.0 Some(12)
Ada : 19/20
[12, 15]
```

Sans lire le corps de `premiere`, vous savez déjà qu'elle donne une
[Option](erreurs.md) : il faudra ouvrir la boîte. La fiche d'Ada a un
champ `classe` en plus : c'est permis, `{nom: Text note: Int}` demande
**au moins** ces deux champs.

> **Astuce :** il existe d'autres types, comme `Dict(Text Int)` pour un
> dictionnaire. `rythme help types` en donne la liste complète.

## rythme check vérifie les types écrits

Un type écrit est une promesse. `rythme check` la vérifie avant de lancer
quoi que ce soit. Ici, la fonction attend un prix, et le deuxième appel
lui donne un texte. `rythme check main.ry` affiche :

```rythme norun
fn etiquette(prix: Float) -> Text = "{prix} €"

print(etiquette(12.5))
print(etiquette("douze"))
```

```text
erreur[E027]: `etiquette` attend `Float` pour `prix`, mais reçoit Text "douze"
 --> main.ry:4:17
  |
4 | print(etiquette("douze"))
  |                 ^^^^^^^ pas `Float`
  |
1 | fn etiquette(prix: Float) -> Text = "{prix} €"
  |                    ----- le type écrit pour `prix`
  |
  = aide: changez la valeur, ou le type écrit pour elle ; les types écrits dans le code sont vérifiés avant l'exécution, et ne sont jamais obligatoires (voir `rythme help types`)
  = en savoir plus : `rythme explain E027`

✗ main.ry : 1 erreur(s)
```

Le code **E027** veut dire : un type écrit ne correspond pas. Le message
montre deux endroits : avec `^^^`, la valeur qui ne va pas ; avec `---`,
le type que vous aviez écrit pour elle.

Retirez les deux types, et ce programme tourne sans aucune erreur : sa
deuxième ligne affiche `douze €`, une étiquette fausse. Le type écrit a
permis à Rythme de voir le problème.

## Ce que fait l'exécution

`rythme run main.ry` commence par la même vérification. Sur le programme
précédent, il affiche le même message E027, et ne lance rien.

Mais une fois le programme lancé, plus personne ne regarde les types
écrits. Et le vérificateur ne signale que ce dont il est **sûr**. Quand
il ne peut pas savoir, il se tait, et le programme tourne :

```rythme
notes = [12 "absent" 15]
note: Int = notes[1]

print(note type_of(note))
```

```sortie
absent Text
```

La liste mélange des nombres et un texte : pour le vérificateur,
`notes[1]` peut être l'un ou l'autre. Il laisse passer, et `note`, écrit
`Int`, contient un texte. Si ce texte sert plus tard à un calcul, l'erreur
arrivera à ce moment-là, comme dans un programme sans types.

> **À retenir :** un type écrit est vérifié avant le départ, quand Rythme
> est sûr de lui. Ce n'est pas une barrière pendant l'exécution : retirer
> un type ne change jamais ce que fait un programme qui tourne.

## Les champs d'un type et les blocs

Dans un `type`, chaque champ d'une variante peut avoir son type :

```rythme
type Forme = Cercle(rayon: Float) | Point

fn aire(forme: Forme) -> Float = match forme
  Cercle(r) -> pi * r * r
  Point -> 0.0
end

print(round(aire(Cercle(1.0)) 2) aire(Point))
```

```sortie
3.14 0.0
```

`Forme` sert ici de type pour le paramètre de `aire`. Et `Cercle("grand")`
serait une erreur E027 : le rayon est écrit `Float`.

Les paramètres d'un bloc et d'une fonction anonyme s'écrivent pareil :

```rythme
notes = [12 15 9]

print(notes.map do |n: Int| n + 1 end)
print(notes.filter(fn(n: Int) = n >= 10))
```

```sortie
[13, 16, 10]
[12, 15]
```

## Pourquoi les écrire, et quand s'en passer

Les types écrits rendent trois services :

- **Ils documentent.** `fn premiere(notes: [Int]) -> Option(Int)` dit ce
  qu'il faut donner et ce qu'on reçoit, sans lire le corps de la fonction.
  [`rythme doc`](projet.md#documenter-avec-rythme-doc) les recopie dans la
  documentation.
- **Ils vous préviennent plus tôt.** `rythme check` signale la valeur
  fausse à l'endroit où elle est donnée, avant l'exécution, même quand le
  programme aurait tourné sans erreur, comme pour l'étiquette `douze €`.
- **Ils aident votre éditeur.** Quand vous passez la souris sur une
  fonction, [l'éditeur](projet.md#votre-editeur) affiche ses types.

Et il vaut mieux s'en passer :

- dans un petit programme d'essai, ou pour un nom évident :
  `eleve = "Ada"` n'a pas besoin de `: Text` ;
- dans un bloc court, comme `notes.map do |n| n + 1 end` ;
- quand une fonction doit accepter les entiers **et** les décimaux. Il
  n'existe pas de type « Int ou Float » : `fn aire(l h) = l * h` sans types
  accepte `aire(3 4)` comme `aire(2.5 4)`.

> **Astuce :** commencez par les fonctions que vous appelez souvent, ou
> que quelqu'un d'autre utilisera. C'est là que les types aident le plus.

## Les types à paramètres

> **Note :** cette partie peut attendre. Lisez-la quand les bases seront solides.

Une lettre minuscule, comme `a`, est une **variable de type** : elle veut
dire « n'importe quel type, mais le même partout dans la définition ».

```rythme
fn premier(xs: List(a)) -> a = xs[0]

print(premier([12 15]) + 1 premier(["Ada" "Léa"]))
```

```sortie
13 Ada
```

Avec une liste de Int, `premier` donne un Int ; avec une liste de Text, un
Text. Le vérificateur le sait : `premier(["Ada"]) + 1` est une erreur
trouvée avant l'exécution.

Vos propres types peuvent aussi prendre un type entre parenthèses, comme
`List(Int)`. Voici un arbre : c'est soit une `Feuille`, vide, soit un
`Noeud` qui porte une valeur, un arbre à sa gauche et un arbre à sa
droite.

```rythme
type Arbre(a) = Feuille | Noeud(gauche: Arbre(a) valeur: a droite: Arbre(a))

fn total(t: Arbre(Int)) -> Int = match t
  Feuille -> 0
  Noeud(g v d) -> total(g) + v + total(d)
end

notes = Noeud(Noeud(Feuille 9 Feuille) 12 Noeud(Feuille 15 Feuille))
print(total(notes))
```

```sortie
36
```

`Arbre(a)` est un arbre dont toutes les valeurs ont le type `a`.
`Arbre(Int)` est donc un arbre de nombres entiers, et `total` n'accepte que
ceux-là. Un arbre de prénoms est un `Arbre(Text)` : le donner à `total` est
une erreur E027.

## Erreurs fréquentes

### Un type écrit comme dans un autre langage

```rythme norun
fn double(x: int) = x * 2

print(double(4))
```

```text
erreur[E027]: type inconnu `int`
 --> main.ry:1:14
  |
1 | fn double(x: int) = x * 2
  |              ^^^
  |
  = note: les noms de types commencent par une majuscule ; une variable de type, qui désigne n'importe quel type, est une seule lettre minuscule, comme `a`
  = aide: en Rythme, écrivez `Int`
  = en savoir plus : `rythme explain E027`
```

Les types commencent par une majuscule : `Int`. De même, `String` s'écrit
`Text` en Rythme, et le message vous donne le bon nom.

### Un nombre entier pour un Float

```rythme norun
prix: Float = 12

print(prix * 2)
```

```text
erreur[E027]: `prix` est écrit `Float`, mais sa valeur est Int 12
 --> main.ry:1:15
  |
1 | prix: Float = 12
  |               ^^ pas `Float`
  |
1 | prix: Float = 12
  |       ----- le type écrit pour `prix`
  |
  = aide: un nombre entier est un Int, pas un Float : écrivez-le avec un point décimal (`2.0`), ou convertissez-le avec `float(...)`
  = en savoir plus : `rythme explain E027`
```

Pour les types écrits, `12` est un Int et `12.0` un Float : écrivez
`prix: Float = 12.0`. C'est pareil pour un argument : avec `prix: Float`,
appelez `etiquette(12.0)`, pas `etiquette(12)`.

### Oublier l'Option dans le résultat

```rythme norun
fn premiere(notes: List(Int)) -> Int = first(notes)

print(premiere([12 15]))
```

```text
erreur[E027]: `premiere` est écrite pour donner `Int`, mais donne une valeur de type Option(Int)
 --> main.ry:1:40
  |
1 | fn premiere(notes: List(Int)) -> Int = first(notes)
  |                                        ^^^^^^^^^^^^ pas `Int`
  |
1 | fn premiere(notes: List(Int)) -> Int = first(notes)
  |                                  --- le type écrit pour le résultat de `premiere`
  |
  = aide: changez la valeur, ou le type écrit pour elle ; les types écrits dans le code sont vérifiés avant l'exécution, et ne sont jamais obligatoires (voir `rythme help types`)
  = en savoir plus : `rythme explain E027`
```

`first` donne une boîte, `Some(12)` ou `None`. Dites-le dans le type,
`-> Option(Int)`, ou ouvrez la boîte : `unwrap_or(first(notes) 0)`.

## Testez-vous

**Question 1 :** ajoutez les types à `fn moyenne(notes) = sum(notes) / len(notes)`,
pour une liste de notes entières.

> **Réponse**
>
> `fn moyenne(notes: List(Int)) -> Float = sum(notes) / len(notes)`. La
> division `/` donne un Float. `[Int]` convient aussi pour la liste.

**Question 2 :** ce programme passe-t-il `rythme check` ?

```rythme norun
fn aire(l: Int h: Int) -> Int = l * h

print(aire(3 4.5))
```

> **Réponse**
>
> Non : erreur E027. `4.5` est un Float, et `h` est écrit `Int`. Pour
> accepter les deux, retirez les types.

**Question 3 :** un type écrit peut-il changer ce qu'affiche un programme
qui tourne ?

> **Réponse**
>
> Non. L'exécution ne regarde jamais les types écrits. Ils servent avant :
> `rythme check`, et la vérification que fait `rythme run` en commençant,
> refusent un programme quand un type écrit est sûrement faux.

## En résumé

- Les types sont facultatifs : `fn aire(l: Int h: Int) -> Int`,
  `total: Float = 0.0`, `Cercle(rayon: Float)`, `do |n: Int|`.
- Les types courants : `Int`, `Float`, `Text`, `Bool`, `List(Int)`,
  `Option(Int)`, `Result(Int Text)`, `{nom: Text}`, `fn(Int) -> Bool`, et
  vos propres types.
- `rythme check` signale avec E027 une valeur qui a sûrement un autre type
  que celui écrit ; `rythme run` fait la même vérification avant de lancer.
- Pendant l'exécution, les types écrits ne comptent plus : en retirer un ne
  change rien.
- Écrivez-les sur les fonctions importantes ; passez-vous-en pour un essai,
  un nom évident ou un bloc court.

Suite : [Modules : un programme en plusieurs fichiers](modules.md)
