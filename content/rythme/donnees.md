# Analyser des données

Cette page suit un tableau de notes du début à la fin : le lire dans un fichier CSV avec `csv_records`, compter et regrouper ses lignes, le résumer avec `stats`, le dessiner avec `histogram` et `plot`, puis écrire le résultat avec `csv_format`.

> **Objectifs :**
>
> - vous saurez lire un tableau CSV avec `csv_parse` et `csv_records`, guillemets et points-virgules compris ;
> - vous saurez transformer les textes d'un tableau en nombres ;
> - vous saurez compter, regrouper et classer des lignes ;
> - vous saurez résumer une liste de nombres : moyenne, médiane, écart type ;
> - vous saurez dessiner un graphique en texte et écrire un fichier CSV.

## Le fil rouge : les notes d'une classe

Une professeure tient ses notes dans un tableur. Pour chaque élève, elle
écrit son nom, son club, ses heures de révision et sa note sur 20. Son
tableur enregistre ce tableau au format **CSV** : un fichier texte, une
ligne par rangée, des virgules entre les colonnes.

```text
nom,club,heures,note
Ada,sport,6,18
Alan,musique,4,14.5
...
```

La première ligne est l'**en-tête** : elle donne le nom de chaque colonne.

Dans [les fichiers](fichiers.md#un-petit-fichier-csv), vous avez lu un petit
CSV avec `lines` et `split`. Cela suffit pour un fichier très simple. Un
vrai fichier de tableur contient aussi des guillemets, des virgules dans
les textes, des lignes vides : Rythme a des fonctions faites pour cela.

## Lire un tableau : csv_parse et csv_records

`csv_parse(texte, separateur)` lit un texte CSV et donne la liste de ses
lignes, chacune une liste de textes. `csv_records` va plus loin : il se
sert de l'en-tête et donne un
[enregistrement](../debuter/glossaire.md#enregistrement) par ligne.

Pour essayer, on écrit le début du tableau dans un texte sur plusieurs
lignes :

```rythme
texte = "nom,club,heures,note
Ada,sport,6,18
Alan,musique,4,14.5"

print(csv_parse(texte))
print(csv_records(texte))
```

```sortie
Ok([["nom", "club", "heures", "note"], ["Ada", "sport", "6", "18"], ["Alan", "musique", "4", "14.5"]])
Ok([{nom: "Ada", club: "sport", heures: "6", note: "18"}, {nom: "Alan", club: "musique", heures: "4", note: "14.5"}])
```

Trois choses à voir :

- le résultat est un [Result](../debuter/glossaire.md#result) : `Ok(...)`
  si le texte est du CSV correct, `Err(message)` sinon ;
- pour `csv_parse`, l'en-tête est une ligne comme les autres. Pour
  `csv_records`, il donne les noms des champs : on lira `ligne.nom` ;
- **tout est du texte**, même `"18"`. Un fichier ne contient que des
  caractères.

Sans deuxième argument, le séparateur est la virgule.

## Des textes aux nombres

`heures: "6"` et `note: "18"` sont entre guillemets : ce sont des textes,
pas des nombres. `parse_int` lit un entier dans un texte, `parse_float` un
nombre à virgule :

```rythme
print(parse_int("6") parse_float("14.5"))
print(parse_int("six"))
print("18" + "14")
```

```sortie
Ok(6) Ok(14.5)
Err("\"six\" n'est pas un nombre entier")
1814
```

La dernière ligne est un piège : avec des textes, `+` colle. Il n'y a pas
d'erreur, mais 18 et 14 ne font pas 1814 !

Voici donc le programme qui lit vraiment le fichier. Pour l'exemple, il
crée d'abord `notes.csv` ; chez vous, le fichier viendra de votre tableur.

```rythme
write_file("notes.csv" "nom,club,heures,note
Ada,sport,6,18
Alan,musique,4,14.5
Grace,sport,5,16
Linus,dessin,1,8
Margaret,dessin,3,13
Dennis,sport,2,9.5
Barbara,musique,6,17
Ken,sport,1,6
")

fn eleve(ligne)
  heures = parse_int(ligne.heures)?
  note = parse_float(ligne.note)?
  Ok({..ligne heures: heures note: note})
end

fn charger(chemin)
  texte = read_file(chemin)?
  lignes = csv_records(texte)?
  all_ok(map(lignes eleve))
end

match charger("notes.csv")
  Ok(eleves) -> do
    print(len(eleves) eleves[0])
    print(eleves |> map(fn(e) = e.club))
    print(eleves |> map(fn(e) = e.note))
  end
  Err(message) -> print("Problème : {message}")
end

print(charger("absent.csv"))
```

```sortie
8 {nom: "Ada", club: "sport", heures: 6, note: 18.0}
["sport", "musique", "sport", "dessin", "dessin", "sport", "musique", "sport"]
[18.0, 14.5, 16.0, 8.0, 13.0, 9.5, 17.0, 6.0]
Err("fichier introuvable : absent.csv")
```

Ligne par ligne :

- `eleve` transforme une ligne du fichier en un élève avec de vrais
  nombres. `{..ligne heures: heures note: note}` recopie la ligne et
  remplace deux champs (voir
  [mettre à jour un enregistrement](collections.md#mettre-a-jour-un-enregistrement)) ;
- dans `charger`, chaque `?` transmet l'erreur de son étape (voir
  [gérer les erreurs](erreurs.md)) ;
- `map(lignes eleve)` donne une liste de `Result`, un par élève. `all_ok`
  en fait un seul : `Ok(liste)` si tout est bon, sinon la première erreur ;
- une **colonne** est une liste : `eleves |> map(fn(e) = e.note)` donne
  toutes les notes.

Un seul `Result` sort donc de `charger`. Il dit que tout va bien, ou ce qui
ne va pas : le fichier manque, le CSV est mal écrit, ou une note n'est pas
un nombre. Avec `absent` à la place d'une note, le message serait
`"absent" n'est pas un nombre`.

> **Note :** pour rester courts, les exemples suivants repartent de la
> liste `eleves` ou de ses colonnes, écrites directement dans le code.

## Guillemets et points-virgules

Un vrai fichier de tableur français ressemble plutôt à ceci :

```text
nom;note;avis
Ada;18,5;"Bien ; continue"
Alan;14;"Dit ""bonjour"" en entrant"
```

Deux nouveautés :

- en français, la virgule sert déjà aux décimales (`18,5`). Les colonnes
  sont donc séparées par des **points-virgules** : donnez `";"` en deuxième
  argument ;
- un champ qui contient le séparateur est mis **entre guillemets**. Un
  guillemet à l'intérieur s'écrit alors deux fois.

`csv_parse` et `csv_records` connaissent ces règles :

```rythme
texte = "nom;note;avis
Ada;18,5;\"Bien ; continue\"
Alan;14;\"Dit \"\"bonjour\"\" en entrant\""

fn note(ligne) = parse_float(replace(ligne.note "," "."))

match csv_records(texte ";")
  Ok(lignes) -> each(lignes fn(l) = print(l.nom note(l) l.avis))
  Err(message) -> print("Problème : {message}")
end
```

```sortie
Ada Ok(18.5) Bien ; continue
Alan Ok(14.0) Dit "bonjour" en entrant
```

`parse_float` attend un point : `replace` change d'abord la virgule de
`"18,5"` en point. Les barres obliques `\"` ne servent qu'ici, parce que le
CSV est écrit dans un texte Rythme. Dans un fichier lu avec `read_file`, il
n'y en a pas.

> **Astuce :** pour des colonnes séparées par des tabulations, le
> séparateur est `"\t"`.

## Quand le CSV est mal écrit

Un fichier corrigé à la main contient vite une faute. Le message de `Err`
dit **où** : la ligne, et la colonne quand c'est utile.

```rythme
fn essayer(texte) = match csv_records(texte)
  Ok(lignes) -> print("{len(lignes)} lignes lues")
  Err(message) -> print("CSV invalide, {message}")
end

essayer("nom,avis
Ada,dit \"bonjour\" à tous")

essayer("nom,note
Ada,18
Alan")
```

```sortie
CSV invalide, ligne 2, colonne 9 : un guillemet au milieu d'un champ : mettez tout le champ entre guillemets, et écrivez deux fois chaque guillemet qu'il contient ("écran 5""")
CSV invalide, ligne 3 : 1 champ(s), mais l'en-tête a 2 colonne(s)
```

Dans le premier texte, le guillemet est le 9e caractère de la ligne 2 : il
arrive au milieu du champ. Dans le second, la ligne d'Alan n'a pas de note.
`csv_records` refuse une ligne qui n'a pas autant de champs que l'en-tête.

## Compter : tally, most_common et count_by

Les données sont lues. Première question : combien d'élèves dans chaque
club ? Trois fonctions comptent pour vous.

```rythme
clubs = ["sport" "musique" "sport" "dessin" "dessin" "sport" "musique" "sport"]
notes = [18.0 14.5 16.0 8.0 13.0 9.5 17.0 6.0]

fn mention(note) =
  if note >= 15 then "très bien"
  else if note >= 10 then "bien"
  else "à revoir"

print(tally(clubs))
print(most_common(clubs))
print(most_common(clubs 1))
print(count_by(notes mention))
```

```sortie
dict("dessin" => 2, "musique" => 2, "sport" => 4)
[["sport", 4], ["musique", 2], ["dessin", 2]]
[["sport", 4]]
dict("bien" => 2, "très bien" => 3, "à revoir" => 3)
```

| Fonction | Ce qu'elle donne |
|----------|------------------|
| `tally(liste)` | un [dictionnaire](dictionnaires.md) : chaque valeur, et combien de fois elle apparaît |
| `most_common(liste)` | une liste de paires `[valeur, nombre]`, la plus fréquente d'abord |
| `most_common(liste, n)` | seulement les `n` premières |
| `count_by(liste, f)` | comme `tally`, mais on compte ce que `f` répond pour chaque élément |

`tally(clubs)["sport"]` vaut 4. Avec `count_by`, pas besoin de fabriquer
d'abord la liste des mentions : la fonction dit quoi compter.

## Regrouper et classer

Compter ne suffit pas toujours : quelle est la moyenne de chaque club ?
`group_by(liste, f)` range les éléments en paquets, selon ce que `f`
répond. `sort_by_desc(liste, f)` trie du plus grand au plus petit.

```rythme
eleves = [
  {nom: "Ada" club: "sport" heures: 6 note: 18.0}
  {nom: "Alan" club: "musique" heures: 4 note: 14.5}
  {nom: "Grace" club: "sport" heures: 5 note: 16.0}
  {nom: "Linus" club: "dessin" heures: 1 note: 8.0}
  {nom: "Margaret" club: "dessin" heures: 3 note: 13.0}
  {nom: "Dennis" club: "sport" heures: 2 note: 9.5}
  {nom: "Barbara" club: "musique" heures: 6 note: 17.0}
  {nom: "Ken" club: "sport" heures: 1 note: 6.0}
]

fn moyenne(membres) = sum(membres fn(e) = e.note) / len(membres)

fn resume(paire)
  [club membres] = paire
  "{club} : {len(membres)} élèves, moyenne {round(moyenne(membres) 1)}"
end

par_club = group_by(eleves fn(e) = e.club)
print(par_club.musique |> map(fn(e) = e.nom))
entries(par_club) |> map(resume) |> each(print)

podium = sort_by_desc(eleves fn(e) = e.note) |> take(3)
print(podium |> map(fn(e) = e.nom))
```

```sortie
["Alan", "Barbara"]
sport : 4 élèves, moyenne 12.4
musique : 2 élèves, moyenne 15.8
dessin : 2 élèves, moyenne 10.5
["Ada", "Barbara", "Grace"]
```

`group_by` donne un enregistrement : un champ par club, et dans chaque
champ la liste des élèves de ce club. `entries(par_club)` en donne les
paires `[club, membres]`, et `resume` fabrique une ligne de texte pour
chacune. Enfin `take(3)` garde les trois premiers du classement.

> **À retenir :** `tally` et `count_by` donnent des **nombres** par
> groupe ; `group_by` garde les **éléments** de chaque groupe, pour
> calculer ensuite ce que vous voulez.

## Résumer une liste de nombres

Huit notes se lisent encore à l'œil. Trois cents, non. `stats(xs)` résume
une liste de nombres en un seul enregistrement :

```rythme
notes = [18.0 14.5 16.0 8.0 13.0 9.5 17.0 6.0]

resume = stats(notes)
print(resume)
print("moyenne {resume.mean}, médiane {resume.median}")
```

```sortie
{count: 8, mean: 12.75, median: 13.75, std_dev: 4.153311931459037, min: 6.0, max: 18.0}
moyenne 12.75, médiane 13.75
```

| Champ | Ce qu'il dit |
|-------|--------------|
| `count` | combien de nombres |
| `mean` | la **moyenne** : la somme divisée par le nombre de notes |
| `median` | la **médiane** : la note du milieu. La moitié de la classe a moins, l'autre moitié a plus |
| `std_dev` | l'**écart type** : à quelle distance de la moyenne se trouvent les notes, en général |
| `min`, `max` | la plus petite et la plus grande |

Avec un nombre pair de notes, la médiane est le milieu entre les deux
notes du centre : ici, entre 13 et 14,5. Elle dépasse la moyenne (12,75) :
quelques notes très basses tirent la moyenne vers le bas, mais ne changent
pas la note du milieu.

L'écart type se comprend en comparant deux classes qui ont la même
moyenne :

```rythme
calme = [11 12 12 13]
agitee = [4 20 6 18]
print(stats(calme).mean round(stats(calme).std_dev 2))
print(stats(agitee).mean round(stats(agitee).std_dev 2))
```

```sortie
12.0 0.71
12.0 7.07
```

Même moyenne, 12. Mais dans la première classe les notes sont serrées
(écart type petit), dans la seconde elles sont très dispersées (écart type
grand).

### Aller plus loin : percentile et correlation

`percentile(xs, p)` donne la valeur sous laquelle se trouvent `p` pour cent
des nombres. `correlation(xs, ys)` dit si deux listes varient ensemble :
ici, les heures de révision et les notes.

```rythme
notes = [18.0 14.5 16.0 8.0 13.0 9.5 17.0 6.0]
heures = [6 4 5 1 3 2 6 1]

print(percentile(notes 50) percentile(notes 25))
print(round(correlation(heures notes) 2))
```

```sortie
13.75 9.125
0.98
```

`percentile(notes 50)` est la médiane, et un quart de la classe a moins de
9,125. La corrélation va de -1 à 1 : près de 1, les deux listes montent
ensemble ; près de -1, l'une monte quand l'autre descend ; près de 0, on ne
voit pas de lien. Ici, 0,98 : plus on révise, meilleure est la note.

> **Attention :** une corrélation montre que deux choses vont ensemble.
> Elle ne dit pas pourquoi.

## Dessiner un graphique en texte

Un dessin se lit plus vite qu'une liste. `histogram(xs, barres)` découpe
les nombres en tranches de même largeur et dessine une barre par tranche.
Il donne un texte : affichez-le avec `print`.

```rythme
notes = [18.0 14.5 16.0 8.0 13.0 9.5 17.0 6.0]
print(histogram(notes 4))
```

```sortie
 6 –  9 │██████████████████████████▋ 2
 9 – 12 │█████████████▎ 1
12 – 15 │██████████████████████████▋ 2
15 – 18 │████████████████████████████████████████ 3
```

À gauche, la tranche ; à droite, le nombre de notes dedans. Deux élèves
ont entre 6 et 9, trois ont 15 ou plus. Sans deuxième argument,
`histogram` fait 10 barres.

`plot(xs, ys)` place un point par paire de nombres. Avec les heures en bas
et les notes à gauche, chaque point est un élève :

```rythme
notes = [18.0 14.5 16.0 8.0 13.0 9.5 17.0 6.0]
heures = [6 4 5 1 3 2 6 1]
print(plot(heures notes))
```

```sortie
18 ┤                                                 •
   │                                                 •
   │                                       •
   │                             •
   │                    •
12 ┤
   │
   │          •
   │•
   │
 6 ┤•
   └──────────────────────────────────────────────────
    1                                                6
```

Les points montent de gauche à droite : c'est la corrélation de 0,98, en
image. Avec une seule liste, `plot(notes)` place les notes dans l'ordre,
aux positions 0, 1, 2...

## Écrire le résultat

`csv_format(lignes, separateur)` fait le chemin inverse de `csv_parse` : il
transforme des lignes en texte CSV. Les lignes sont des listes, ou des
enregistrements : il écrit alors l'en-tête tout seul, avec les noms des
champs.

Terminons le fil rouge : un bulletin classé, prêt pour un tableur
français, enregistré avec `write_file`.

```rythme
eleves = [
  {nom: "Ada" club: "sport" heures: 6 note: 18.0}
  {nom: "Alan" club: "musique" heures: 4 note: 14.5}
  {nom: "Grace" club: "sport" heures: 5 note: 16.0}
  {nom: "Linus" club: "dessin" heures: 1 note: 8.0}
  {nom: "Margaret" club: "dessin" heures: 3 note: 13.0}
  {nom: "Dennis" club: "sport" heures: 2 note: 9.5}
  {nom: "Barbara" club: "musique" heures: 6 note: 17.0}
  {nom: "Ken" club: "sport" heures: 1 note: 6.0}
]

fn mention(note) =
  if note >= 15 then "très bien"
  else if note >= 10 then "bien"
  else "à revoir"

fn ligne(e) = {nom: e.nom note: format_number(e.note 1 "fr") mention: mention(e.note)}

bulletin = sort_by_desc(eleves fn(e) = e.note) |> map(ligne)
write_file("bulletin.csv" csv_format(bulletin ";"))
print(read_file("bulletin.csv") |> unwrap_or(""))
```

```sortie
nom;note;mention
Ada;18,0;très bien
Barbara;17,0;très bien
Grace;16,0;très bien
Alan;14,5;bien
Margaret;13,0;bien
Dennis;9,5;à revoir
Linus;8,0;à revoir
Ken;6,0;à revoir
```

`format_number(e.note 1 "fr")` écrit la note à la française (voir
[textes avancés](textes-avances.md)). Avec la virgule comme séparateur,
`csv_format` aurait écrit `"18,0"` entre guillemets : il en met là où il
en faut, et seulement là.

## Erreurs fréquentes

### Calculer avec un champ resté texte

```rythme norun
lignes = unwrap(csv_records("nom,note\nAda,18\nAlan,14"))
print(stats(map(lignes fn(l) = l.note)))
```

```text
erreur[E005]: `stats` attend une liste de nombres comme argument 1, mais son élément 0 est Text "18"
 --> main.ry:2:7
  |
2 | print(stats(map(lignes fn(l) = l.note)))
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = aide: utilisation : `stats(xs)`
  = aide: un texte n'est pas un nombre : `parse_float(texte)` en lit un
  = en savoir plus : `rythme explain E005`
```

Un champ lu dans un CSV est toujours un texte. Convertissez d'abord, avec
`parse_int` ou `parse_float`, comme la fonction `eleve` plus haut.

### Oublier le séparateur

```rythme norun
lignes = unwrap(csv_records("nom;note\nAda;18"))
print(lignes[0].nom)
```

```text
erreur[E010]: cet enregistrement n'a pas de champ `nom`
 --> main.ry:2:17
  |
2 | print(lignes[0].nom)
  |                 ^^^ champ inconnu
  |
  = note: ses champs sont : `nom;note`
  = aide: pour obtenir une Option au lieu d'une erreur, utilisez `get(enregistrement "nom")`
  = en savoir plus : `rythme explain E010`
```

La note le montre : il n'y a qu'un seul champ, nommé `nom;note`. Sans
virgule dans le fichier, chaque ligne est une seule colonne. Écrivez
`csv_records(texte ";")`.

## Testez-vous

**Question 1 :** que donne `csv_records("nom,age\nAda,36")` ? L'âge est-il
un nombre ?

> **Réponse**
>
> `Ok([{nom: "Ada", age: "36"}])` : un `Result` qui contient une liste d'un
> enregistrement. L'âge est le **texte** `"36"` : `parse_int` en fait un
> nombre.

**Question 2 :** votre tableur écrit des lignes comme `Ada;18,5`. Que
faut-il changer pour lire ce fichier et calculer avec les notes ?

> **Réponse**
>
> Donner le séparateur, `csv_records(texte ";")`, puis remplacer la virgule
> par un point avant de lire le nombre :
> `parse_float(replace(l.note "," "."))`.

**Question 3 :** la moyenne d'une classe est 10, sa médiane est 14. Que
s'est-il passé ?

> **Réponse**
>
> La moitié de la classe a 14 ou plus. Mais quelques notes très basses
> tirent la moyenne vers le bas. La médiane ne bouge pas quand une note
> basse devient encore plus basse ; la moyenne, si.

## En résumé

- `csv_parse(texte)` donne `Ok(lignes)`, des listes de textes ;
  `csv_records(texte)` donne un enregistrement par ligne, nommé par
  l'en-tête. Le séparateur se donne en deuxième argument : `";"` pour les
  tableurs français.
- Tout champ lu est un texte : `parse_int` et `parse_float` en font des
  nombres, et `all_ok` réunit une liste de `Result` en un seul.
- Un CSV mal écrit donne un `Err` qui dit la ligne, et souvent la colonne.
- `tally`, `most_common` et `count_by` comptent ; `group_by` regroupe ;
  `sort_by_desc` classe du plus grand au plus petit.
- `stats(xs)` résume une liste de nombres : moyenne, médiane, écart type,
  minimum et maximum. `histogram` et `plot` la dessinent en texte.
- `csv_format(lignes)` écrit du CSV, avec des guillemets là où il en faut ;
  `write_file` l'enregistre.

Suite : [Rythme et le web](web.md)
