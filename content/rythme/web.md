# Rythme et le web

Cette page montre comment un programme Rythme découpe une adresse web, lit une page ou une API avec `read` et `http_get`, envoie des données avec `http_post`, puis traite la réponse.

> **Objectifs :**
>
> - vous saurez découper une adresse web avec `parse_url` et lire ses paramètres ;
> - vous saurez écrire des paramètres avec `format_query` et encoder un texte avec `url_encode` ;
> - vous saurez lire une page ou une API avec `read` et `http_get`, et traiter le cas `Err` ;
> - vous saurez envoyer des données avec `http_post` ;
> - vous connaîtrez trois outils du web : Base64, `sha256` et `uuid`.

Sur le web, un programme Rythme joue le rôle du **client** : il demande, un
serveur répond. Rythme n'a pas de serveur web : il n'est pas fait pour cela.
Si les mots client, serveur, URL, HTTP ou API ne vous disent rien, lisez
d'abord [comment marche le web](../debuter/web.md).

## Une adresse en morceaux avec parse_url

Une adresse web (une [URL](../debuter/glossaire.md#url)) est un texte fait
de plusieurs morceaux. `parse_url(texte)` les sépare et les range dans un
enregistrement :

```rythme
print(parse_url("https://www.exemple.fr:443/recettes/crepes?portions=4#ingredients"))
```

```sortie
Ok({scheme: "https", user: "", password: "", host: "www.exemple.fr", port: Some(443), path: "/recettes/crepes", query: "portions=4", fragment: "ingredients"})
```

Les champs portent des noms anglais (`user` et `password` servent
rarement : ils sont vides ici) :

| Champ | Ce qu'il contient | Ici |
|-------|-------------------|-----|
| `scheme` | le protocole (le « schéma ») | `"https"` |
| `host` | la machine, le nom de domaine | `"www.exemple.fr"` |
| `port` | le port, dans une Option | `Some(443)` |
| `path` | le chemin | `"/recettes/crepes"` |
| `query` | les paramètres, après `?` | `"portions=4"` |
| `fragment` | l'ancre, après `#` | `"ingredients"` |

Un texte n'est pas toujours une adresse : `parse_url` donne donc un
`Result`. On l'ouvre avec `match`, comme dans
[gérer les erreurs](erreurs.md) :

```rythme
match parse_url("https://www.exemple.fr/recettes/crepes?portions=4")
  Ok(u) -> print("machine : {u.host}, chemin : {u.path}, port : {u.port}")
  Err(e) -> print("Adresse illisible : {e}")
end

print(parse_url("www.exemple.fr/recettes"))
```

```sortie
machine : www.exemple.fr, chemin : /recettes/crepes, port : None
Err("cette adresse web ne commence pas par son schéma : écrivez-la comme `https://example.com/page`")
```

Un morceau qui manque est un texte vide, et le port qui manque vaut `None`.
La deuxième adresse n'a pas de protocole : c'est une erreur, et le message
dit comment l'écrire.

## Lire les paramètres avec parse_query

Les paramètres sont des `nom=valeur` séparés par des `&`.
`parse_query(texte)` les range dans un
[dictionnaire](dictionnaires.md) :

```rythme
q = parse_query("portions=4&mot=cr%C3%AApe")
print(q)
print(q["mot"])
print(get(q "page"))
```

```sortie
dict("mot" => "crêpe", "portions" => "4")
crêpe
None
```

Trois choses à voir :

- `cr%C3%AApe` est devenu `crêpe` : `parse_query` **décode** les valeurs
  (voir [plus bas](#encoder-un-texte-url-encode-et-url-decode)) ;
- `"4"` est un texte, pas un nombre : pour calculer, lisez-le avec
  `parse_int` ;
- `get` donne `None` pour un paramètre absent, sans arrêter le programme.

## Écrire les paramètres avec format_query

`format_query` fait le chemin inverse : il écrit un enregistrement (ou un
dictionnaire) sous forme de paramètres, prêts à être collés après le `?`.

```rythme
requete = format_query({mot: "crème brûlée" page: 2})
print(requete)
print("https://www.exemple.fr/recherche?{requete}")
print(format_query({tag: ["sucré" "salé"]}))
```

```sortie
mot=cr%C3%A8me%20br%C3%BBl%C3%A9e&page=2
https://www.exemple.fr/recherche?mot=cr%C3%A8me%20br%C3%BBl%C3%A9e&page=2
tag=sucr%C3%A9&tag=sal%C3%A9
```

Les accents et l'espace sont encodés, le nombre `2` est écrit tel quel, et
une liste répète le nom une fois par élément. Ne fabriquez pas les
paramètres à la main : avec `format_query`, un `&` ou une espace dans une
valeur ne casse jamais l'adresse.

## Encoder un texte : url_encode et url_decode

Une adresse web n'accepte ni espace ni accent. On les remplace par un `%`
suivi de deux chiffres : une espace devient `%20`. `url_encode` fait ce
travail, et `url_decode` le défait.

```rythme
print(url_encode("crème brûlée & café"))
print(url_decode("cr%C3%A8me%20br%C3%BBl%C3%A9e"))
print(url_decode("100%"))

recette = "pâte à crêpes"
print("https://www.exemple.fr/recettes/{url_encode(recette)}")
```

```sortie
cr%C3%A8me%20br%C3%BBl%C3%A9e%20%26%20caf%C3%A9
Ok("crème brûlée")
Err("un `%` doit être suivi de deux chiffres hexadécimaux, comme `%20`")
https://www.exemple.fr/recettes/p%C3%A2te%20%C3%A0%20cr%C3%AApes
```

`url_encode` réussit toujours. `url_decode` donne un `Result`, car un texte
reçu peut être mal encodé. Pour les paramètres, `format_query` et
`parse_query` encodent et décodent déjà : `url_encode` sert surtout pour un
morceau du **chemin**, comme à la dernière ligne.

Tout ce que vous avez vu jusqu'ici travaille sur des textes : rien n'est
encore parti sur le réseau.

## Lire une page avec read

`read(source)` lit un texte, d'où qu'il vienne. Avec un chemin, il lit un
fichier, exactement comme `read_file` (voir [fichiers](fichiers.md)) :

```rythme
write_file("notes.txt" "pain\nlait")

print(read("notes.txt"))
print(read("oubli.txt"))
```

```sortie
Ok("pain\nlait")
Err("fichier introuvable : oubli.txt")
```

Avec une adresse qui commence par `http://` ou `https://`, le même mot va
chercher la page sur le web. La réponse a la même forme : `Ok(texte)` ou
`Err(message)`.

```rythme norun
match read("https://example.com")
  Ok(page) -> print("Page reçue : {len(page)} caractères")
  Err(e) -> print("Pas de page : {e}")
end
```

`example.com` est une vraie page, faite pour les essais. Lancez ce
programme chez vous : il affiche la taille de la page, ou la raison de
l'échec.

> **Note :** les exemples qui vont sur le réseau ne sont pas lancés sur ce
> site, et leur réponse n'est pas montrée : elle dépend du serveur et de
> votre connexion. Essayez-les chez vous avec `rythme run`. Dans le
> playground du site, le navigateur ne laisse pas Rythme faire de
> requêtes : elles y donnent un `Err`.

## Demander à une API avec http_get

Pour une adresse web, `read` appelle `http_get(url)`. Une
[API](../debuter/glossaire.md#api) répond presque toujours avec un texte
[JSON](../debuter/web.md#les-api-et-json), qui se lit avec `parse_json`
(voir [données JSON](formats.md)).

Pour mettre au point ce traitement, pas besoin de réseau : écrivez dans le
programme le texte que l'API renverrait, et travaillez dessus.

```rythme
fn resumer(texte)
  donnees = parse_json(texte)?
  Ok("{donnees.ville} : {donnees.temperature} degrés")
end

reponse = "\{\"ville\": \"Lyon\", \"temperature\": 18, \"pluie\": false\}"
print(resumer(reponse))
print(resumer("<html>Page introuvable</html>"))
```

```sortie
Ok("Lyon : 18 degrés")
Err("JSON, ligne 1, colonne 1 : on attendait une valeur, mais on trouve `<`")
```

La deuxième ligne montre un cas courant : le serveur envoie une page HTML
au lieu du JSON attendu. `parse_json` donne alors un `Err`, et le programme
continue.

Il reste à ajouter, sous `resumer`, la vraie requête. `?` transmet l'erreur
de `http_get` comme celle de `parse_json` :

```rythme norun
fn meteo(ville)
  requete = format_query({ville: ville})
  texte = http_get("https://api.example.com/meteo?{requete}" {accept: "application/json"})?
  resumer(texte)
end

match meteo("Lyon")
  Ok(phrase) -> print(phrase)
  Err(e) -> print("Pas de météo : {e}")
end
```

- L'adresse `api.example.com` est inventée pour l'exemple : remplacez-la
  par celle d'une vraie API.
- Le deuxième argument de `http_get` est facultatif : un enregistrement
  d'[en-têtes](../debuter/web.md#la-requete-et-la-reponse-http), des
  informations jointes à la requête. Ici, `accept` dit au serveur : « je
  préfère une réponse en JSON ».
- Un seul `match`, à la fin, traite tous les échecs : pas de réseau,
  serveur en panne ou JSON illisible.

> **Astuce :** gardez à part la fonction qui traite le texte, comme
> `resumer`. Vous pouvez la [tester](tests.md) sans réseau, avec une réponse
> écrite à la main.

## Quand la requête échoue

Sur le réseau, l'échec est normal. `read` et `http_get` donnent un `Err`,
avec un message qui en dit la raison :

- le serveur est introuvable, ou vous n'avez pas de connexion ;
- le serveur répond par un
  [code d'erreur](../debuter/web.md#les-codes-d-etat) : le message commence
  par ce code, comme `le serveur a répondu 404 : ...` ;
- le serveur ne répond pas en 30 secondes ;
- la connexion sécurisée (le **s** de `https`) échoue ;
- le programme `curl`, à qui Rythme confie la requête, n'est pas installé
  (il est fourni avec Windows 10 et après, macOS et la plupart des Linux) ;
- le texte donné n'est pas une adresse web.

Le dernier cas ne touche pas au réseau : on peut le montrer ici.

```rythme
print(http_get("www.exemple.fr/recettes"))
```

```sortie
Err("une adresse web commence par http:// ou https://, pas \"www.exemple.fr/recettes\"")
```

Pour les autres cas, le message dépend de votre machine et de votre
réseau. Avec un nom de serveur qui n'existe pas, il commence en général par
`serveur introuvable`. Derrière le proxy d'une école ou d'une entreprise,
il peut être différent.

> **Attention :** n'ouvrez pas la réponse du réseau avec `unwrap` : un jour
> sans connexion, votre programme s'arrêterait net. Prévoyez toujours le
> cas `Err`, avec `match`, `?` ou `unwrap_or`.

## Envoyer des données avec http_post

`http_get` demande. `http_post(url, corps, entetes)` **envoie** : le corps
est le texte que vous donnez au serveur, souvent du JSON écrit avec
`to_json`. La réponse a la même forme : `Ok(texte)` ou `Err(message)`.

```rythme norun
note = {nom: "Ada" note: 17}
entetes = {"content-type": "application/json"}

match http_post("https://api.example.com/notes" to_json(note) entetes)
  Ok(reponse) -> print("Le serveur a répondu : {reponse}")
  Err(e) -> print("Envoi raté : {e}")
end
```

L'en-tête `content-type` dit au serveur que le corps est du JSON. Son nom
contient un tiret : on l'écrit entre guillemets. Comme pour `http_get`, les
en-têtes sont facultatifs.

## Trois outils du web

### Base64

Base64 réécrit un texte avec des lettres, des chiffres et quelques signes
seulement. On le rencontre dans les e-mails et dans certains en-têtes.

```rythme
print(base64_encode("Bonjour !"))
print(base64_decode("Qm9uam91ciAh"))
print(base64_decode("pas du base64 !"))
```

```sortie
Qm9uam91ciAh
Ok("Bonjour !")
Err("`!` n'est pas un caractère Base64")
```

Base64 ne cache rien : n'importe qui peut le décoder. Ce n'est pas une
façon de protéger un secret.

### Une empreinte avec sha256

`sha256(texte)` calcule une **empreinte** : 64 chiffres et lettres qui
changent du tout au tout si le texte change, même d'une seule lettre.

```rythme
print(sha256("bonjour"))
print(sha256("Bonjour"))
```

```sortie
2cb4b1431b84ec15d35ed83bb927e27e8967d75f4bcd9cc4b25c8d879ae23e18
9172e8eec99f144f72eca9a568759580edadb2cfd154857f07e657569493bc44
```

Le même texte donne toujours la même empreinte. Elle sert à vérifier qu'un
texte ou un fichier téléchargé n'a pas changé. Pour les mots de passe, une
empreinte seule ne suffit pas : lisez
[les bases de la sécurité](../debuter/securite.md).

### Un identifiant avec uuid

`uuid()` fabrique un identifiant de 36 caractères, tiré au hasard. Il est
si long que deux tirages ne tombent pratiquement jamais sur le même : on
peut nommer une fiche ou un fichier sans vérifier si le nom est déjà pris.

Il change à chaque lancement. Ici, `random_seed(7)` rend les tirages
identiques d'une fois sur l'autre, pour que la sortie reste la même :

```rythme
random_seed(7)
print(uuid())
print(uuid())
```

```sortie
14eaa7d1-f828-443a-821d-9d8fff2d1844
5aa548bb-d8c6-41d5-8da9-f11abe191404
```

Dans un vrai programme, n'écrivez pas `random_seed` : chaque identifiant
doit être nouveau. Et un `uuid` n'est pas fait pour servir de mot de passe
ou de clé secrète.

## Politesse et prudence

Un serveur est un ordinateur partagé avec d'autres. Quelques règles :

- **n'appelez pas une API en boucle.** Lisez ses conditions d'usage, gardez
  la réponse dans un fichier avec `write_file` au lieu de la redemander, et
  attendez entre deux appels : `sleep(1)` fait une pause d'une seconde ;
- **n'écrivez jamais un mot de passe ou une clé d'API dans le code** : le
  code se partage, le secret partirait avec lui ;
- **préférez `https://`** : avec `http://`, ce que vous envoyez circule en
  clair ;
- **ne faites pas confiance à ce que vous recevez** : c'est pour cela que
  `parse_json` et `url_decode` donnent un `Result`.

Un secret se range dans une variable d'environnement, que `env(nom)` lit
sous forme d'Option :

```rythme norun
match env("CLE_METEO")
  Some(cle) -> print(http_get("https://api.example.com/meteo?ville=Lyon" {authorization: "Bearer {cle}"}))
  None -> print("Définissez d'abord la variable CLE_METEO.")
end
```

Pour définir cette variable, et pour le reste, lisez
[les secrets hors du code](../debuter/securite.md#les-secrets-hors-du-code).

## Erreurs fréquentes

### Oublier que http_get donne un Result

```rythme norun
page = http_get("https://example.com")
print(len(page))
```

```text
erreur[E005]: `len` attend un texte, une liste, un enregistrement, un dictionnaire ou un ensemble comme argument 1, mais a reçu une valeur de type Result
 --> main.ry:2:11
  |
2 | print(len(page))
  |           ^^^^ mauvaise sorte de valeur
  |
  = aide: utilisation : `len(x)`
  = en savoir plus : `rythme explain E005`
```

`page` est `Ok("...")` ou `Err("...")`, pas le texte lui-même : la requête
peut échouer. Ouvrez le `Result` avec `match`, ou avec `?` dans une
fonction. L'erreur est trouvée avant le lancement : aucune requête n'est
partie.

### Envoyer un enregistrement au lieu d'un texte

```rythme norun
note = {nom: "Ada" note: 17}
print(http_post("https://api.example.com/notes" note))
```

```text
erreur[E005]: `http_post` attend un texte comme argument 2, mais a reçu une valeur de type Record
 --> main.ry:2:49
  |
2 | print(http_post("https://api.example.com/notes" note))
  |                                                 ^^^^ mauvaise sorte de valeur
  |
  = aide: utilisation : `http_post(url, body, headers)`
  = en savoir plus : `rythme explain E005`
```

Sur le réseau, tout voyage sous forme de texte. Transformez d'abord
l'enregistrement : `http_post(adresse to_json(note))`.

### Coller une valeur dans l'adresse sans l'encoder

Ici, pas de message d'erreur, mais un résultat faux :

```rythme
mot = "poivre&sel"
adresse = "https://www.exemple.fr/recherche?mot={mot}"

match parse_url(adresse)
  Ok(u) -> print(parse_query(u.query))
  Err(e) -> print(e)
end
```

```sortie
dict("mot" => "poivre", "sel" => "")
```

Le `&` de la valeur a été pris pour un séparateur : le serveur chercherait
`poivre`, et recevrait un paramètre `sel` vide. Avec une espace dans la
valeur, `parse_url` refuserait même l'adresse. Laissez `format_query`
encoder : `format_query({mot: mot})` donne `mot=poivre%26sel`, où le `&`
de la valeur est devenu `%26`.

## Testez-vous

**Question 1 :** que vaut `parse_query("page=2")["page"]` : le nombre `2`
ou le texte `"2"` ?

> **Réponse**
>
> Le texte `"2"`. Dans une adresse, tout est du texte : pour calculer,
> lisez-le avec `parse_int`, qui donne un `Result`.

**Question 2 :** quelle est la différence entre `read("notes.txt")` et
`read("https://example.com")` ?

> **Réponse**
>
> Le premier lit un fichier, le second va chercher une page sur le web,
> parce que le texte commence par `https://`. Les deux donnent un
> `Result` : `Ok(texte)` ou `Err(message)`.

**Question 3 :** votre programme a besoin d'une clé d'API. Où la
mettez-vous ?

> **Réponse**
>
> Dans une variable d'environnement, lue avec `env("NOM")`, jamais dans le
> code. `env` donne une Option : prévoyez le cas `None`, quand la variable
> n'est pas définie.

## En résumé

- `parse_url` découpe une adresse en morceaux (un `Result`), `parse_query`
  lit ses paramètres dans un dictionnaire de textes, `format_query` les
  écrit.
- `url_encode` et `url_decode` remplacent les espaces et les accents par
  des `%20` et autres, et inversement.
- `read("https://...")` et `http_get(url, entetes)` lisent une page ou une
  API ; `http_post(url, corps, entetes)` envoie un texte. Les trois donnent
  `Ok(texte)` ou `Err(message)`.
- La réponse d'une API se lit avec `parse_json` ; `?` enchaîne la requête
  et la lecture, et un seul `match` traite tous les échecs.
- `base64_encode`, `sha256` et `uuid` rendent service, mais aucun ne
  protège un secret : les clés restent hors du code, dans `env`.

Suite : [Textes avancés : nombres, colonnes et rapports](textes-avances.md)
