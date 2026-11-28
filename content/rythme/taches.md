# Faire plusieurs choses à la fois

Cette page montre comment lancer plusieurs tâches en même temps avec `async fn`, lire leurs résultats avec `await` et `await_all`, et pourquoi c'est sans danger en Rythme.

> **Objectifs :**
>
> - vous saurez écrire une `async fn` et lire son résultat avec `await` ;
> - vous saurez lancer plusieurs tâches, puis les attendre toutes avec `await_all` ;
> - vous saurez expliquer pourquoi les tâches de Rythme n'ont pas besoin de verrous ;
> - vous saurez ce qui se passe quand une tâche échoue, et ce que `rythme check` en dit ;
> - vous connaîtrez les limites des tâches.

## Attendre l'un après l'autre

Certaines choses sont lentes : un long calcul, une page à lire sur
[le web](web.md), une pause. Un programme ordinaire fait une chose à la
fois. Il finit la première avant de commencer la deuxième :

```rythme
fn preparer(chose secondes)
  sleep(secondes)
  "{chose} : prêt"
end

print(preparer("thé" 0.2))
print(preparer("pain grillé" 0.1))
```

```sortie
thé : prêt
pain grillé : prêt
```

`sleep(0.2)` fait une pause de 0,2 seconde. Dans cette page, ces pauses
jouent le rôle d'un travail lent. Le programme dure 0,3 seconde : 0,2 pour
le thé, **puis** 0,1 pour le pain.

Au petit déjeuner, vous ne faites pas comme lui. Vous ne restez pas devant
la bouilloire avant de mettre le pain à griller : vous lancez la
bouilloire, vous lancez le grille-pain, et vous attendez les deux en même
temps. Les **tâches** font cela dans un programme.

## Une tâche : async fn et await

Écrivez `async` devant `fn`. La fonction change de comportement : quand
vous l'appelez, elle **démarre**, et vous recevez tout de suite une tâche,
une valeur de type `Task`. Le résultat, lui, viendra plus tard. `await`
l'attend et vous le donne :

```rythme
async fn carre(x) = x * x

tache = carre(7)
print(tache)
print(await tache)
print(await tache)
```

```sortie
Task(0)
49
49
```

Ligne par ligne :

- `async fn carre(x) = x * x` définit une fonction qui tournera à part ;
- `carre(7)` lance le calcul et donne aussitôt la tâche, sans attendre ;
- `print(tache)` affiche la tâche elle-même (`Task(0)`, la tâche numéro 0),
  pas son résultat ;
- `await tache` attend que la tâche ait fini et donne 49 ;
- une tâche peut être attendue à nouveau : elle donne le même résultat.

Une tâche ressemble au ticket que vous donne le pressing. Vous recevez le
ticket tout de suite, et le travail se fait pendant que vous êtes ailleurs.
`await`, c'est revenir avec le ticket : si c'est prêt, vous repartez avec
vos habits, sinon vous attendez au comptoir.

`await tache` et `await(tache)` sont le même appel. Vous pouvez aussi
attendre tout de suite, sans nommer la tâche : `await carre(7)`.

## Lancer d'abord, attendre ensuite

Une seule tâche ne fait rien gagner. Le gain vient quand vous en lancez
**plusieurs**, et que vous attendez **après** :

```rythme
async fn preparer(chose secondes)
  sleep(secondes)
  "{chose} : prêt"
end

fn petit_dejeuner()
  the = preparer("thé" 0.2)
  pain = preparer("pain grillé" 0.1)
  print("tout est lancé")
  print(await the)
  print(await pain)
end

petit_dejeuner()
```

```sortie
tout est lancé
thé : prêt
pain grillé : prêt
```

Les deux tâches sont lancées avant le premier `await`. Elles attendent
donc en même temps, et le programme dure 0,2 seconde environ au lieu de
0,3 : le temps de la plus lente, pas la somme des deux.

Où tournent-elles ? Le [processeur](../debuter/glossaire.md#processeur) de
votre machine a plusieurs **cœurs** : chacun peut travailler pendant que
les autres font autre chose. Votre programme occupe un cœur, et Rythme
place les tâches sur les autres.

Attention à l'ordre. Si vous écrivez `print(await preparer("thé" 0.2))`,
puis la même ligne pour le pain, chaque tâche est attendue dès qu'elle est
lancée. L'affichage est juste, mais rien ne tourne en même temps : le pain
n'est lancé qu'une fois le thé prêt, et le programme dure de nouveau
0,3 seconde.

> **À retenir :** lancez d'abord toutes les tâches, attendez-les ensuite.

> **Attention :** lancez vos tâches depuis une fonction, comme
> `petit_dejeuner`. Chaque tâche travaille avec sa propre copie du
> programme, et les noms du premier niveau y sont calculés à nouveau. Pour
> `tache = carre(7)`, cela ne se voit pas. Pour une tâche lente, le travail
> serait refait dans chaque copie, et le programme deviendrait plus lent
> que sans tâches. Gardez au premier niveau les valeurs simples, comme
> `tva = 0.2`.

## Toute une liste de tâches : await_all

Pour lancer la même tâche sur chaque élément d'une liste, utilisez `map` :
vous obtenez une liste de tâches. `await_all` les attend toutes et donne la
liste de leurs résultats :

```rythme
async fn cuire(plat)
  sleep(plat.minutes / 100)
  "{plat.nom} : cuit"
end

fn repas()
  plats = [{nom: "gratin" minutes: 30} {nom: "œuf" minutes: 3} {nom: "riz" minutes: 12}]
  plats |> map(cuire) |> await_all |> each(print)
end

repas()
```

```sortie
gratin : cuit
œuf : cuit
riz : cuit
```

Ici, une minute de cuisine dure un centième de seconde. L'œuf est prêt
bien avant le gratin, et pourtant le gratin est affiché en premier : les
résultats sont rangés **dans l'ordre de la liste**, pas dans l'ordre
d'arrivée. Votre programme affiche donc toujours la même chose.

Les tâches servent aussi aux longs calculs. Une `async fn` peut appeler vos
fonctions ordinaires. Ici, `fib` est une fonction
[récursive](recursion.md), lente pour les grands nombres : chacun des trois
calculs se fait sur un cœur différent.

```rythme
fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)

async fn fib_a_part(n) = fib(n)

fn calculer()
  taches = [24 25 26] |> map(fib_a_part)
  print(await_all(taches))
end

calculer()
```

```sortie
[46368, 75025, 121393]
```

Et pour lire plusieurs pages du web, la forme est la même. `http_get`
donne un `Result` (voir [Rythme et le web](web.md)), et chaque tâche le
transforme en une ligne de texte :

```rythme norun
async fn taille(adresse) = match http_get(adresse)
  Ok(page) -> "{adresse} : {len(page)} caractères"
  Err(e) -> "{adresse} : {e}"
end

fn mesurer()
  adresses = ["https://example.com" "https://example.org" "https://example.net"]
  adresses |> map(taille) |> await_all |> each(print)
end

mesurer()
```

```text
https://example.com : 577 caractères
https://example.org : 577 caractères
https://example.net : 577 caractères
```

Les trois pages sont demandées en même temps : le programme attend la
réponse la plus lente, au lieu d'attendre les trois l'une après l'autre.

## Pourquoi c'est sûr

Dans beaucoup de langages, faire plusieurs choses à la fois est risqué.
Imaginez deux personnes qui corrigent la même feuille en même temps :
chacune efface ce que l'autre vient d'écrire. Pour l'éviter, ces langages
demandent des **verrous** (« c'est mon tour, n'y touchez pas »), faciles à
oublier. Comparez avec la concurrence en [Ruby](../ruby/concurrence.md) et
en [Rust](../rust/concurrence.md).

En Rythme, ce problème n'existe pas, pour deux raisons :

- une valeur ne change jamais (elle est
  [immuable](../debuter/glossaire.md#immuable)) : personne ne peut modifier
  la feuille ;
- chaque tâche reçoit **sa copie** des arguments, et son résultat vous
  revient en copie : chacun a sa photocopie.

```rythme
async fn avec_total(notes) = notes + [sum(notes)]

fn essai()
  notes = [12 15 9]
  tache = avec_total(notes)
  print(await tache)
  print(notes)
end

essai()
```

```sortie
[12, 15, 9, 36]
[12, 15, 9]
```

La tâche a construit une nouvelle liste. La liste `notes` de départ n'a pas
bougé, et aucune tâche ne pourrait la changer.

> **À retenir :** pas de verrous en Rythme. Des tâches lancées ensemble
> donnent les mêmes résultats que si elles tournaient l'une après l'autre.

## Quand une tâche échoue

Une erreur dans une tâche n'arrête pas le programme tout de suite. Elle
apparaît à l'endroit où vous **attendez** la tâche :

```rythme norun
async fn lire_age(texte) = unwrap(parse_int(texte))

fn lire()
  tache = lire_age("douze")
  print("la tâche est lancée")
  print(await tache)
end

lire()
```

```text
erreur[E013]: `unwrap` a trouvé une erreur : "douze" n'est pas un nombre entier
 --> main.ry:6:9
  |
6 |   print(await tache)
  |         ^^^^^^^^^^^ dans la tâche attendue ici
  |
  = note: erreur[E013]: `unwrap` a trouvé une erreur : "douze" n'est pas un nombre entier
       --> main.ry:1:28
        |
      1 | async fn lire_age(texte) = unwrap(parse_int(texte))
        |                            ^^^^^^^^^^^^^^^^^^^^^^^^
        |
        = aide: traitez l'erreur avec `match`, transmettez-la avec `?`, ou donnez une valeur par défaut : `unwrap_or(x, defaut)`
        = en savoir plus : `rythme explain E013`
  = appels en cours (le plus récent d'abord) :
      dans `lire` appelée en main.ry:9:1
  = en savoir plus : `rythme explain E013`
```

Le programme affiche d'abord `la tâche est lancée`, puis s'arrête à la
ligne 6, celle du `await`. Le message contient deux endroits : le `await`
qui attendait, puis, dans la note, la ligne de la tâche où l'erreur s'est
produite.

Pour un échec que vous pouvez prévoir, faites comme d'habitude (voir
[gérer les erreurs](erreurs.md)) : la tâche renvoie un `Result`, et rien ne
s'arrête.

```rythme
async fn lire_age(texte) = parse_int(texte)

fn lire_tout()
  resultats = ["36" "douze" "7"] |> map(lire_age) |> await_all
  each(resultats print)
end

lire_tout()
```

```sortie
Ok(36)
Err("\"douze\" n'est pas un nombre entier")
Ok(7)
```

Les deux autres tâches ont donné leur résultat. À vous d'ouvrir chaque
`Result` avec `match` ou `unwrap_or`.

## Ce que rythme check sait dire

Une tâche n'est pas son résultat. L'oubli le plus courant : calculer avec
la tâche, sans `await`.

```rythme norun
async fn carre(x) = x * x

print(carre(7) + 1)
```

```text
erreur[E005]: impossible d'utiliser `+` avec Task et Int
 --> main.ry:3:16
  |
3 | print(carre(7) + 1)
  |                ^ Task + Int 1
  |
  = aide: c'est une tâche, l'appel d'une `async fn` : écrivez `await` devant pour utiliser son résultat, comme `await total(x) + 1`
  = en savoir plus : `rythme explain E005`
```

`rythme check main.ry` affiche ce message **sans rien lancer** : le
vérificateur sait que l'appel d'une `async fn` donne une `Task`, et qu'une
tâche ne s'additionne pas. La correction est dans l'aide :
`print(await carre(7) + 1)` affiche 50.

> **Astuce :** quand le calcul s'allonge, donnez d'abord un nom au
> résultat : `c = await carre(7)`, puis calculez avec `c`. Le code se lit
> mieux.

Le vérificateur ne voit pas tout. `print(carre(7))` est permis : il affiche
`Task(0)` au lieu de 49. Si vous lisez `Task` dans une sortie, cherchez le
`await` oublié.

## Les limites

Les tâches ne font pas de miracle. Voici ce qu'il faut savoir :

- **Autant de tâches à la fois que de cœurs.** Sur une machine à 4 cœurs,
  12 tâches tournent 4 par 4 : les autres attendent leur tour.
- **Le mode interactif et le playground du site** n'ont pas de place à
  côté. La tâche y tourne tout de suite, quand vous l'appelez. Le résultat
  est le même, sans gain de temps.
- **Un argument qui est une fonction** ne se copie pas. La tâche tourne
  alors tout de suite, elle aussi. Et une tâche ne peut pas renvoyer une
  fonction : c'est une erreur.
- **Une tâche que personne n'attend peut ne jamais finir** : quand le
  programme arrive au bout, il s'arrête sans elle. Attendez toujours vos
  tâches.
- **`print` dans une tâche** écrit quand la tâche y arrive : l'ordre des
  lignes peut changer d'une fois à l'autre. Renvoyez plutôt une valeur, et
  affichez-la après `await`.
- **Lancer une tâche a un coût**, celui des copies. Pour un tout petit
  calcul comme `carre`, une fonction ordinaire va plus vite.

## Erreurs fréquentes

### Oublier async devant fn

```rythme norun
fn carre(x) = x * x

print(await carre(7))
```

```text
erreur[E006]: `await` attend une Task, le résultat de l'appel d'une `async fn`, pas Int 49
 --> main.ry:3:7
  |
3 | print(await carre(7))
  |       ^^^^^^^^^^^^^^
  |
  = aide: définissez la fonction avec `async fn`, puis faites `await` sur ce que donne son appel
  = en savoir plus : `rythme explain E006`
```

`carre` est une fonction ordinaire : elle donne déjà 49, il n'y a rien à
attendre. Écrivez `async fn carre(x) = x * x`, ou enlevez le `await`.

### Attendre une liste avec await

```rythme norun
async fn carre(x) = x * x

[1 2 3] |> map(carre) |> await |> print
```

```text
erreur[E006]: `await` attend une Task, le résultat de l'appel d'une `async fn`, pas List [Task(0), Task(1), Task(2)]
 --> main.ry:3:1
  |
3 | [1 2 3] |> map(carre) |> await |> print
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = aide: définissez la fonction avec `async fn`, puis faites `await` sur ce que donne son appel
  = en savoir plus : `rythme explain E006`
```

`await` attend **une** tâche. Pour une liste de tâches, c'est `await_all` :
`[1 2 3] |> map(carre) |> await_all |> print` affiche `[1, 4, 9]`.

### Définir une async fn dans une fonction

```rythme norun
fn calculer()
  async fn carre(x) = x * x
  await carre(7)
end

print(calculer())
```

```text
erreur[E001]: une `async fn` ne peut être définie qu'au premier niveau d'un fichier
 --> main.ry:2:3
  |
2 |   async fn carre(x) = x * x
  |   ^^^^^
  |
  = aide: déplacez-la en dehors de la fonction ou du bloc : sa tâche tourne seule, à part des valeurs qui l'entourent
  = en savoir plus : `rythme explain E001`
```

Une tâche tourne à part : elle ne voit pas les valeurs de la fonction qui
l'entoure. Sortez `async fn carre` au premier niveau du fichier, et donnez
à la tâche ce dont elle a besoin en arguments.

## Testez-vous

**Question 1 :** avec `async fn carre(x) = x * x`, que vaut `carre(4)` ?
Et `await carre(4)` ?

> **Réponse**
>
> `carre(4)` est une tâche, de type `Task` : le calcul est lancé, mais vous
> n'avez pas encore son résultat. `await carre(4)` vaut 16.

**Question 2 :** trois tâches durent 0,1, 0,3 et 0,2 seconde. Vous les
lancez toutes, puis vous appelez `await_all`. Sur une machine à 4 cœurs,
combien de temps attendez-vous, et dans quel ordre sont les résultats ?

> **Réponse**
>
> Environ 0,3 seconde, le temps de la tâche la plus lente : elles tournent
> en même temps. Les résultats sont dans l'ordre de la liste des tâches,
> pas dans l'ordre où elles finissent.

**Question 3 :** pourquoi les tâches de Rythme n'ont-elles pas besoin de
verrous ?

> **Réponse**
>
> Parce qu'une valeur ne change jamais, et que chaque tâche reçoit sa copie
> des arguments. Deux tâches ne peuvent donc pas modifier la même chose en
> même temps.

## En résumé

- `async fn` définit une fonction qui démarre quand on l'appelle et donne
  tout de suite une tâche (`Task`).
- `await tache` attend la tâche et donne son résultat ; `await_all(taches)`
  donne ceux d'une liste de tâches, dans l'ordre de la liste.
- Lancez d'abord toutes les tâches, depuis une fonction, et attendez-les
  ensuite : elles tournent en même temps, sur les autres cœurs.
- Pas de verrous : les valeurs ne changent jamais, et chaque tâche a sa
  copie des arguments.
- Une erreur dans une tâche apparaît au `await` ; `rythme check` signale
  une tâche utilisée comme une valeur (E005).
- Autant de tâches à la fois que de cœurs ; en mode interactif et dans le
  playground, les tâches tournent tout de suite, l'une après l'autre.

Suite : [Écrire un outil en ligne de commande](ligne-de-commande.md)
