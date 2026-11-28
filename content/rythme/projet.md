# Organiser un projet : rythme new, fmt, doc et éditeurs

Cette page montre comment créer un vrai projet Rythme avec `rythme new`, puis profiter des outils du langage : paquets, mise en forme, documentation, éditeur et exercices.

> **Objectifs :**
>
> - créer un projet avec `rythme new`, et savoir ce que contient chaque fichier ;
> - lancer et tester un projet sans donner de nom de fichier ;
> - trouver un paquet avec `rythme search` et l'ajouter avec `rythme add` ;
> - mettre le code en forme avec `rythme fmt` et le documenter avec `rythme doc` ;
> - configurer son éditeur, et s'entraîner avec `rythme learn` et `rythme exercise`.

## Avant de commencer : modules et tests

Un projet rassemble deux choses que vous connaissez déjà :

- **plusieurs fichiers**, reliés par `use` : chaque fichier est un module.
  Tout est expliqué dans [les modules](modules.md).
- **des tests**, écrits avec `test "nom" = ...` et lancés par
  `rythme test`. Tout est expliqué dans [tester son code](tests.md).

Cette page montre comment les ranger ensemble dans un dossier bien organisé.

## Créer un projet

`rythme new` crée un dossier prêt à l'emploi :

```sh
rythme new bonjour
```

```text
Projet `bonjour` créé :
  bonjour/rythme.toml
  bonjour/src/main.ry
  bonjour/src/salutation.ry
  bonjour/tests/salutation_test.ry
  bonjour/README.md
  bonjour/.gitignore
  bonjour/AGENTS.md
Ensuite : `cd bonjour`, puis `rythme run` pour le lancer et `rythme test` pour le tester (voir `rythme help projects`)
```

Le nom d'un projet s'écrit en minuscules, avec des lettres, des chiffres et
`_` : `mon_jeu`, pas `mon-jeu`.

## Ce que contient le projet

```text
bonjour/
├── rythme.toml                 la carte d'identité du projet
├── README.md                   une présentation, pour les humains
├── .gitignore                  les fichiers que git ne garde pas
├── AGENTS.md                   des consignes pour les assistants d'IA
├── src/
│   ├── main.ry                 le programme
│   └── salutation.ry           un module
└── tests/
    └── salutation_test.ry      les tests du module
```

Le code va dans `src/`, les tests dans `tests/`. Voici `src/salutation.ry`,
un module avec une seule fonction :

```rythme norun
## Une salutation pour `nom`.
fn bonjour(nom) = "Bonjour, {nom} !"
```

Le programme, `src/main.ry`, l'utilise avec `use` :

```rythme norun
# Le programme : `rythme run` dans le dossier du projet.
use salutation

print(salutation.bonjour("le monde"))
```

Et le test, `tests/salutation_test.ry`, l'utilise aussi. Depuis `tests/`, on
écrit le nom du projet devant le module : `use bonjour/salutation` désigne
le fichier `src/salutation.ry` du projet `bonjour`.

```rythme norun
# Les tests : `rythme test` dans le dossier du projet.
use bonjour/salutation

test "bonjour" = assert_eq(salutation.bonjour("Ada") "Bonjour, Ada !")
```

`AGENTS.md` ne s'adresse pas à vous, mais aux assistants d'IA qui
écriraient du code dans le projet : il leur dit, en anglais, comment
apprendre Rythme et vérifier leur travail. Sans assistant, laissez-le de
côté.

## Lancer et tester le projet

Dans le dossier du projet, les commandes n'ont plus besoin de nom de
fichier :

```sh
cd bonjour
rythme run
```

```text
Bonjour, le monde !
```

```sh
rythme test
```

```text
Exécution de 1 test(s)
  ✓ bonjour
1 test(s) : 1 réussi(s), 0 échoué(s) (1 ms)
```

| Commande | Ce qu'elle fait dans un projet |
|----------|--------------------------------|
| `rythme run` | lance le programme, `src/main.ry` |
| `rythme test` | lance les tests de `src/` et de `tests/` |
| `rythme check` | vérifie tous les fichiers, sans rien lancer |
| `rythme fmt` | met en forme `src/` et `tests/` |
| `rythme doc` | écrit la documentation de `src/` |

## Le fichier rythme.toml

`rythme.toml` décrit le projet. Le nom et la version sont obligatoires :

```toml
name = "bonjour"
version = "0.1.0"
entry = "src/main.ry"
```

- `name` : le nom du projet, celui qu'on écrit dans `use bonjour/...` ;
- `version` : trois nombres, que vous augmentez à chaque nouvelle version ;
- `entry` : le fichier lancé par `rythme run`.

Le fichier créé par `rythme new` contient aussi une section
`[dependencies]`, avec des exemples en commentaire : elle sert à utiliser
le code d'autres projets, les **dépendances**. La section suivante la
remplit avec `rythme add` ; `rythme help projects` montre les autres
façons de faire.

## Ajouter un paquet avec rythme add

Un [paquet](../debuter/glossaire.md#paquet) est un projet Rythme écrit par
quelqu'un d'autre, que le vôtre utilise. L'**index des paquets** est leur
liste publique : `rythme search` y cherche, `rythme info` décrit un paquet,
`rythme add` l'ajoute à votre projet.

> **Note :** l'index public est tout nouveau. Au moment où cette page est
> écrite, son adresse ne répond pas encore : `rythme search` affiche alors
> l'erreur E025, « impossible de télécharger l'index des paquets ». Les
> sorties de cette section viennent d'un index d'essai, avec un paquet
> d'exemple, `mathlib`.

```text
$ rythme search vecteurs
mathlib 1.2.0   Vecteurs, matrices et quelques nombres
1 paquet(s) trouvé(s) pour `vecteurs` dans https://github.com/maxlestage/rythme-index (copie du 2026-11-28)
Plus sur l'un d'eux : `rythme info mathlib` ; l'ajouter à un projet : `rythme add mathlib`
`rythme search --update vecteurs` cherche dans la copie la plus récente de l'index
```

`rythme search` cherche vos mots dans le nom, la description et les
mots-clés des paquets ; sans mot, il les liste tous. La première fois,
Rythme télécharge une copie de l'index et la garde sur votre ordinateur :
ensuite, la recherche marche sans réseau, et `--update` va chercher la
copie la plus récente. `rythme info mathlib`
affiche la description du paquet, son dépôt, sa licence, ses mots-clés et
ses versions.

Dans le dossier du projet, `rythme add` ajoute le paquet et le télécharge
(il a besoin du programme [git](../debuter/git.md)) :

```text
$ rythme add mathlib
Installation des dépendances de `bonjour`
  ✓ mathlib 1.2.0 : ^1.2.0 depuis l'index, commit 6633823 (téléchargé)
1 paquet(s) prêt(s)
Ajouté `mathlib = { version = "^1.2.0" }` à rythme.toml (1.2.0)
  mathlib: Vecteurs, matrices et quelques nombres
  utilisez-le avec `use mathlib/FICHIER` (voir `rythme info mathlib`)
```

Il écrit dans deux fichiers :

- dans `rythme.toml`, la ligne `mathlib = { version = "^1.2.0" }`, à la
  fin de `[dependencies]`, sans toucher au reste. `^1.2.0` est un
  **intervalle de versions** : la 1.2.0 ou une version plus récente, mais
  avant la 2.0.0. Pour en choisir un autre, écrivez-le après `@` :
  `rythme add mathlib@=1.2.0` demande exactement la 1.2.0 ;
- dans `rythme.lock`, qu'il crée, ce qui a été installé : la version
  (`version = "1.2.0"`), l'index, le dépôt git du paquet, son tag, le
  commit exact et une somme de contrôle de ses fichiers (`checksum`).

Gardez `rythme.lock` avec le projet : sur un autre ordinateur,
`rythme install` installe alors exactement le même code.

Le paquet s'utilise ensuite comme vos propres modules, avec son nom
devant : `use mathlib/vecteurs` désigne le fichier `src/vecteurs.ry` du
paquet `mathlib`. Voici `src/main.ry`, avec deux lignes de plus :

```rythme norun
# Le programme : `rythme run` dans le dossier du projet.
use salutation
use mathlib/vecteurs

print(salutation.bonjour("le monde"))
print(vecteurs.ajouter({x: 1 y: 2} {x: 3 y: 4}))
```

```text
Bonjour, le monde !
{x: 4, y: 6}
```

Plus tard, l'auteur publie `mathlib` 1.3.0. `rythme install` garde la
version notée dans `rythme.lock` ; `rythme update` prend la plus récente
que l'intervalle permet :

```text
$ rythme update
Mise à jour des dépendances de `bonjour`
  ✓ mathlib 1.3.0 : ^1.2.0 depuis l'index, commit ee0a5d3 (téléchargé)
1 paquet(s) prêt(s)
Mis à jour :
  mathlib 1.2.0 → 1.3.0
```

`rythme.toml` ne change pas : seul `rythme.lock` reçoit la nouvelle version.

## Publier un paquet avec rythme publish

Votre projet peut devenir un paquet à son tour. `rythme.toml` doit d'abord
le présenter, avec trois clés de plus, en haut du fichier :

```toml
name = "bonjour"
version = "0.1.0"
description = "Des salutations polies"
license = "MIT"
repository = "https://github.com/vous/bonjour"
entry = "src/main.ry"
```

- `description` : à quoi sert le paquet, en une phrase ;
- `license` : sa licence, qui dit ce que les autres ont le droit d'en
  faire (voir [l'open source](../debuter/open-source.md)) ;
- `repository` : l'adresse de son dépôt git, d'où il sera téléchargé.

`rythme publish` vérifie ensuite que tout est prêt. Ici, il manque encore
le dépôt git :

```text
$ rythme publish
Vérification de `bonjour` 0.1.0 avant son entrée dans l'index des paquets
erreur[E025]: `bonjour` n'est pas dans un dépôt git
  = note: l'index des paquets donne le commit de chaque version : un paquet se publie depuis son dépôt git
  = aide: `git init`, `git add .`, `git commit`, puis poussez-le vers son `repository`
  = en savoir plus : `rythme explain E025`

Lancement de `rythme check`
✓ src/main.ry : aucun problème trouvé
✓ src/salutation.ry : aucun problème trouvé
✓ tests/salutation_test.ry : aucun problème trouvé
Lancement de `rythme test`
Exécution de 1 test(s)
  ✓ bonjour
1 test(s) : 1 réussi(s), 0 échoué(s) (0 ms)

1 problème(s) à corriger avant de publier : rien n'a été envoyé nulle part
```

`rythme publish` **n'envoie jamais rien** : il vérifie, c'est tout. Quand
il ne trouve plus de problème (le code enregistré dans git, la version
étiquetée avec `git tag v0.1.0` et envoyée en ligne), il affiche le texte
à proposer à l'index, et les étapes pour le faire vous-même.

## Mettre en forme avec rythme fmt

`rythme fmt` réécrit le code dans le style officiel : espaces, retraits,
lignes vides. Il ne change jamais ce que fait le programme.

```rythme norun
fn  aire(l h)=l*h
print( aire(2 3) )
```

Après `rythme fmt brouillon.ry` :

```rythme
fn aire(l h) = l * h
print(aire(2 3))
```

```sortie
6
```

`rythme fmt --check .` liste les fichiers à mettre en forme sans les
changer.

## Documenter avec rythme doc

`rythme doc` écrit la documentation d'un fichier, en Markdown, à partir de
ses commentaires `##`. Avec le fichier `points.ry` de
[la page sur les modules](modules.md) :

```sh
rythme doc points.ry            # du Markdown
rythme doc --html points.ry     # une page web
```

```text
# points.ry

## Fonctions

### distance

~~~rythme
fn distance(a b)
~~~

La distance entre deux points {x, y}.

## Valeurs

### origine

~~~rythme
origine = {x: 0 y: 0}
~~~

Le point de départ, au centre.
```

Les noms privés (comme `_carre`) sont laissés de côté.

## Votre éditeur

Un bon éditeur souligne les erreurs pendant que vous tapez, et affiche
l'aide d'une fonction quand vous passez la souris dessus. Pour cela, il
utilise `rythme lsp` : vous ne le lancez pas vous-même, l'éditeur le fait.

- **VS Code** : une extension existe, dans le dossier `editors/vscode` du
  dépôt de Rythme.
- **Les autres éditeurs** (Neovim, Helix, Zed...) : `rythme help editors`
  explique comment faire.

Pour choisir un éditeur, voir [l'éditeur de code](../debuter/editeur.md).

## L'aide dans le terminal

Le terminal aide aussi :

- `--help` (ou `-h`) après une commande rappelle comment l'écrire, avec
  ses options : `rythme fmt --help`, `rythme add --help`. Presque toutes
  les commandes répondent ainsi ; pour `new` et `install`, lisez
  `rythme help projects`.
- `rythme completions bash` écrit un script de complétion : une fois
  installé, la touche Tab complète les commandes, leurs options et vos
  fichiers `.ry`. Remplacez `bash` par `zsh`, `fish` ou `powershell` ;
  `rythme completions --help` dit où ranger le script.
- `rythme upgrade` affiche votre version de Rythme et la commande à taper
  pour installer la dernière. Il ne télécharge rien lui-même.

## Apprendre avec learn et exercise

`rythme learn` est une visite guidée du langage, en 13 sujets.

`rythme exercise` propose 36 exercices gradués, corrigés par des tests :

```sh
rythme exercise list                       # la liste
rythme exercise start 1                    # écrit 01-valeurs.ry ici
rythme exercise check 01-valeurs.ry        # vérifie votre solution
```

Chaque exercice contient un énoncé, des indices et des tests. Vous
remplacez les `0` ou les `fail("à faire")` par votre code, puis vous
vérifiez. Pour commencer en douceur, essayez d'abord les
[exercices corrigés](exercices.md) de ce site.

## Erreurs fréquentes

### Un tiret dans le nom du projet

```sh
rythme new mon-app
```

```text
erreur[E025]: `mon-app` ne peut pas être le nom d'un paquet : il sert dans `use mon-app/fichier`, donc ce doit être un nom Rythme en minuscules (lettres, chiffres, `_`)
  = aide: essayez `rythme new mon_app`
  = en savoir plus : `rythme explain E025`
```

Correction : `rythme new mon_app`, avec `_` à la place du tiret.

### Un dossier qui existe déjà

```sh
rythme new bonjour
```

```text
erreur[E025]: `bonjour` existe déjà
  = aide: choisissez un autre nom, ou un autre dossier
  = en savoir plus : `rythme explain E025`
```

Rythme ne touche jamais un dossier qui contient déjà quelque chose : vos
fichiers sont en sécurité. Choisissez un autre nom. Seul un dossier vide
est accepté : il reçoit alors le projet.

### rythme run en dehors d'un projet

Dans un dossier qui n'a pas de `rythme.toml`, `rythme run` ne sait pas quoi
lancer :

```text
quel fichier ? Exemple : rythme run bonjour.ry
```

Correction : donnez le nom du fichier (`rythme run jeu.ry`), ou placez-vous
d'abord dans le dossier du projet (`cd bonjour`).

## Testez-vous

1. Dans un projet, où va le code, et où vont les tests ?

> **Réponse**
>
> Le code va dans `src/` (le programme est `src/main.ry`), les tests dans
> `tests/`.

2. Que fait `rythme fmt` à ce que fait le programme ?

> **Réponse**
>
> Rien : il change seulement la présentation (espaces, retraits, lignes
> vides). Le programme fait exactement la même chose après.

3. Quels commentaires `rythme doc` utilise-t-il ?

> **Réponse**
>
> Les commentaires de documentation, qui commencent par `##`, juste au-dessus
> d'une fonction, d'une valeur ou d'un type. Les noms privés (`_nom`) sont
> laissés de côté.

## En résumé

- `rythme new nom` crée un projet : `rythme.toml`, le code dans `src/`, les
  tests dans `tests/`.
- Dans le dossier du projet, `rythme run`, `rythme test` et `rythme check`
  marchent sans nom de fichier.
- `rythme search` trouve un paquet, `rythme add` l'ajoute à `rythme.toml`
  et note sa version exacte dans `rythme.lock` ; `rythme update` prend les
  versions plus récentes, et `rythme publish` vérifie sans rien envoyer.
- `rythme fmt` met le code en forme, `rythme doc` écrit sa documentation à
  partir des commentaires `##`.
- Votre éditeur vous aide grâce à `rythme lsp`.
- `rythme learn` et `rythme exercise` permettent de s'entraîner.

Suite : [projets pas à pas](projets.md). Comparez avec les projets en
[Ruby](../ruby/projet.md) et en [Rust](../rust/projet.md).
