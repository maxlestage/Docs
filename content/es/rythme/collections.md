# Listas, registros y diccionarios

Esta página presenta las formas de agrupar valores: las listas, los intervalos, los registros, los diccionarios y los conjuntos.

> **Objetivos:**
>
> - sabrás crear una lista, leer un elemento por su posición y «añadir» un elemento;
> - sabrás usar las funciones de listas más comunes: `sort`, `sum`, `filter`, `map`...;
> - sabrás describir una ficha con un registro, y fabricar una versión modificada;
> - sabrás encontrar un valor por su clave en un diccionario;
> - sabrás elegir la colección adecuada para tus datos.

## Las listas

Cuando tienes muchos valores del mismo tipo (las notas de una clase, los artículos
de una cesta), una variable por valor se volvería pronto inmanejable. Una lista los
guarda todos bajo un solo nombre.

Una [lista](../debuter/glossaire.md#lista) es una serie de valores, en un
orden preciso, como una lista de la compra. Se escribe entre corchetes, con un
espacio entre los elementos (las comas se permiten, pero no hacen falta).

Cada elemento tiene una **posición**, su
[índice](../debuter/glossaire.md#indice). Las posiciones empiezan en 0, y
`-1` indica el último elemento:

```rythme
frutas = ["manzana" "pera" "higo"]
print(frutas[0] frutas[-1] len(frutas))
```

```sortie
manzana higo 3
```

`frutas[0]` es la primera fruta, `frutas[2]` la tercera. `len` da el número
de elementos.

## Añadir un elemento sin modificar nada

Tus datos crecen: un artículo más en la cesta, un alumno más en la clase. Por eso
necesitas saber alargar una lista.

`push(lista x)` no modifica la lista que recibe. Fabrica una **nueva**, con un elemento
más, y la antigua se queda tal cual:

```rythme
frutas = ["manzana" "pera"]
mas = push(frutas "kiwi")
print(frutas)
print(mas)
print(frutas + ["melón"] [..frutas "ciruela"] ["cereza" ..frutas])
```

```sortie
["manzana" "pera"]
["manzana" "pera" "kiwi"]
["manzana" "pera" "melón"] ["manzana" "pera" "ciruela"] ["cereza" "manzana" "pera"]
```

Línea por línea:

- `frutas = ["manzana" "pera"]` guarda una lista de dos frutas con el nombre
  `frutas`;
- `push(frutas "kiwi")` fabrica una nueva lista de tres frutas, llamada `mas`;
- los dos `print` siguientes lo demuestran: `frutas` sigue teniendo dos elementos,
  `mas` tiene tres;
- la última línea fabrica otras tres listas, sin tocar nunca `frutas`.

Tres escrituras que conviene recordar:

- `push(lista x)` da la lista con `x` al final;
- `+` pone dos listas una detrás de otra;
- `..frutas` entre corchetes inserta todos los elementos de `frutas`, al
  principio, en medio o al final.

Es como fotocopiar la lista de la compra y escribir en la copia: el original
no se mueve.

Casi siempre, la lista antigua ya no hace falta. Dale entonces el **mismo nombre** a la
nueva, con `=`:

```rythme
frutas = ["manzana" "pera"]
frutas = push(frutas "kiwi")
print(frutas)
```

```sortie
["manzana" "pera" "kiwi"]
```

La segunda línea se lee: «`frutas` es ahora esta lista, con el kiwi además».
`frutas += ["kiwi"]` hace lo mismo.

**Te toca:** escribe un programa que guarde `["pan" "leche"]` con el nombre
`compra`, añada `"mantequilla"` al final conservando el mismo nombre, y luego muestre la
lista y su número de elementos.

> **Solución**
>
> ```rythme
> compra = ["pan" "leche"]
> compra = push(compra "mantequilla")
> print(compra len(compra))
> ```
>
> ```sortie
> ["pan" "leche" "mantequilla"] 3
> ```

## Reemplazar un elemento

Una nota estaba mal, un artículo cambia: quieres reemplazar un elemento, sin volver a
escribir toda la lista. Escribe su posición entre corchetes, y luego `=`:

```rythme
notas = [12 15 9]
antes = notas
notas[0] = 20
notas[-1] += 1
print(notas)
print(antes)
```

```sortie
[20 15 10]
[12 15 9]
```

Línea por línea:

- `antes = notas` da un segundo nombre a la misma lista;
- `notas[0] = 20` da al nombre `notas` una lista nueva: la misma, con 20 en la posición
  0;
- `notas[-1] += 1` suma 1 al último elemento;
- `antes` sigue siendo la lista antigua: no ha cambiado.

> **Recuerda:** `notas[0] = 20` da un valor nuevo al **nombre** `notas`. Otro nombre que
> tenía la misma lista no cambia.

La posición tiene que existir: `notas[3] = 8` es un error para una lista de 3 elementos.
Para alargar la lista, usa `push`.

**Te toca:** parte de `compra = ["pan" "leche" "arroz"]`. Reemplaza la leche por
mantequilla, y luego muestra la lista.

> **Solución**
>
> ```rythme
> compra = ["pan" "leche" "arroz"]
> compra[1] = "mantequilla"
> print(compra)
> ```
>
> ```sortie
> ["pan" "mantequilla" "arroz"]
> ```

## Leer sin riesgo con get

`frutas[10]` detiene el programa: el elemento no existe. `get` y `first` dan
en cambio una `Option`: `Some(valor)` si hay un valor, `None` si no.

```rythme
frutas = ["manzana" "pera"]
print(get(frutas 1) get(frutas 10) first(frutas) first([]))
```

```sortie
Some("pera") None Some("manzana") None
```

Para obtener el valor, da un valor por defecto con `unwrap_or`:

```rythme
frutas = ["manzana" "pera"]
print(get(frutas 10) |> unwrap_or("nada"))
```

```sortie
nada
```

Las opciones se explican en [gestionar los errores](erreurs.md).

## Los intervalos

Escribir `[1 2 3 ... 100]` a mano sería largo. Un intervalo fabrica de una vez
una serie de números, como los números de página de un libro.

`a..b` es la lista de los números enteros de `a` a `b`, ambos incluidos:

```rythme
print(1..5 len(1..100) 5..1)
print(0..20 |> step_by(5) reverse(1..3))
```

```sortie
[1 2 3 4 5] 100 []
[0 5 10 15 20] [3 2 1]
```

`5..1` está vacío. Para contar de tanto en tanto, usa `step_by`; para contar
hacia atrás, `reverse`.

## Las funciones de listas más comunes

Ordenar, sumar, quedarse con algunos elementos: son tareas que aparecen sin parar.
Rythme te da funciones ya hechas, como herramientas guardadas en una caja.

```rythme
numeros = [3 1 4 1 5 9 2 6]
print(sort(numeros) reverse(numeros) unique(numeros))
print(sum(numeros) max(numeros) min(numeros))
print(take(numeros 3) drop(numeros 5) contains(numeros 9))
print(filter(numeros is_even) map(numeros fn(x) = x * 10))
```

```sortie
[1 1 2 3 4 5 6 9] [6 2 9 5 1 4 1 3] [3 1 4 5 9 2 6]
31 9 1
[3 1 4] [9 2 6] true
[4 2 6] [30 10 40 10 50 90 20 60]
```

| Función | Lo que da |
|---------|-----------|
| `sort`, `reverse`, `unique` | la lista ordenada, invertida, sin duplicados |
| `sum`, `max`, `min` | la suma, el mayor, el menor |
| `take(xs n)`, `drop(xs n)` | los `n` primeros, o todo salvo los `n` primeros |
| `contains(xs x)` | `true` si `x` está en la lista |
| `filter(xs f)` | los elementos para los que `f` responde `true` |
| `map(xs f)` | el resultado de `f` para cada elemento |
| `is_empty(xs)` | `true` si la lista está vacía |

> **Consejo:** `rythme help lists` muestra todas las funciones de listas, y
> `rythme help sort_by` explica una de ellas.

**Te toca:** escribe un programa que guarde las notas `[12 8 15 10]` con el
nombre `notas`, y luego muestre la mejor nota, la suma de las notas y las notas
ordenadas.

> **Solución**
>
> ```rythme
> notas = [12 8 15 10]
> print(max(notas) sum(notas) sort(notas))
> ```
>
> ```sortie
> 15 45 [8 10 12 15]
> ```

## Los registros

Una persona tiene un nombre, un año de nacimiento, una ciudad. En una lista, esos
valores estarían mezclados, sin decir cuál es cuál. Un registro le da un nombre a cada
uno.

Un **registro** agrupa valores con nombre, sus **campos**. Es una ficha: una
casilla «nombre», una casilla «nacimiento»... Se escribe entre llaves, y un
campo se lee con un punto:

```rythme
ada = {nombre: "Ada" nacimiento: 1815 ciudad: "Londres"}
print(ada.nombre ada.nacimiento)
print(ada)
```

```sortie
Ada 1815
{nombre: "Ada" nacimiento: 1815 ciudad: "Londres"}
```

Línea por línea:

- la primera línea crea una ficha con tres campos y le da el nombre `ada`;
- `ada.nombre` lee el campo `nombre`, que vale `"Ada"`; `ada.nacimiento` lee `1815`;
- `print(ada)` muestra la ficha entera, con todos sus campos.

Rythme no tiene clases: un registro basta para describir una persona, un
producto o un punto. `keys` da los nombres de los campos, `contains` dice si un
campo existe, y `get` lee un campo que puede faltar:

```rythme
ada = {nombre: "Ada" edad: 36}
print(keys(ada) contains(ada "edad") get(ada "ciudad"))
```

```sortie
["nombre" "edad"] true None
```

## Actualizar un registro

Un dato cambia: una dirección, una edad, una nota corregida. Da un valor nuevo al campo,
con `=`:

```rythme
ada = {nombre: "Ada" edad: 36}
antes = ada
ada.edad = 37
ada.ciudad = "Londres"
print(ada)
print(antes)
```

```sortie
{nombre: "Ada" edad: 37 ciudad: "Londres"}
{nombre: "Ada" edad: 36}
```

Línea por línea:

- `ada.edad = 37` da al nombre `ada` una ficha nueva: la misma, con otra edad;
- `ada.ciudad = "Londres"` añade un campo, porque `ciudad` no existía;
- `antes` sigue siendo la ficha antigua: no ha cambiado.

`ada.edad += 1` también funciona. Y si la ficha contiene una lista `notas`,
`ada.notas[0] = 18` cambia su primera nota.

### Fabricar otra versión

A veces quieres conservar las dos fichas. `{..ada nacimiento: 1816}` copia todos los
campos de `ada` y luego reemplaza `nacimiento`:

```rythme
ada = {nombre: "Ada" nacimiento: 1815}
corregida = {..ada nacimiento: 1816}
con_ciudad = {..ada ciudad: "Londres"}
print(ada)
print(corregida)
print(con_ciudad)
```

```sortie
{nombre: "Ada" nacimiento: 1815}
{nombre: "Ada" nacimiento: 1816}
{nombre: "Ada" nacimiento: 1815 ciudad: "Londres"}
```

`ada` no ha cambiado.

Línea por línea:

- `ada` es una ficha con dos campos;
- `corregida` copia `ada`, pero su campo `nacimiento` vale 1816;
- `con_ciudad` copia `ada` y añade un campo `ciudad`;
- los tres `print` muestran tres fichas distintas: la primera no se ha movido.

Con un solo nombre, las dos escrituras valen lo mismo: `ada.nacimiento = 1816` quiere
decir `ada = {..ada nacimiento: 1816}`.

**Te toca:** escribe un programa que cree un registro `libro` con los campos
`titulo` (`"El principito"`) y `paginas` (96), fabrique una versión con 300 páginas, y
luego muestre las dos.

> **Solución**
>
> ```rythme
> libro = {titulo: "El principito" paginas: 96}
> grueso = {..libro paginas: 300}
> print(libro)
> print(grueso)
> ```
>
> ```sortie
> {titulo: "El principito" paginas: 96}
> {titulo: "El principito" paginas: 300}
> ```

## Descomponer un valor

> **Nota:** esta parte puede esperar. Léela cuando las bases estén firmes.

Se pueden nombrar de una vez las partes de una lista o de un registro:

```rythme
[primero ..resto] = [10 20 30]
{nombre nacimiento} = {nombre: "Ada" nacimiento: 1815}
print(primero resto nombre nacimiento)
```

```sortie
10 [20 30] Ada 1815
```

`[primero ..resto]` quiere decir «el primer elemento, y luego todo lo
demás». `{nombre nacimiento}` toma los campos con esos nombres. La misma
escritura sirve de patrón en `match` (ver [tus propios tipos](types.md)).

## Una lista de registros

Es la forma más común de los datos, como las filas de una tabla:

```rythme
alumnos = [
  {nombre: "Ada" nota: 17}
  {nombre: "Alan" nota: 12}
  {nombre: "Grace" nota: 19}
]

mejor = max_by(alumnos fn(a) = a.nota)
print(mejor.nombre)
print(alumnos |> map(fn(a) = a.nombre))
print(sort_by(alumnos fn(a) = a.nota) |> map(fn(a) = a.nota))
```

```sortie
Grace
["Ada" "Alan" "Grace"]
[12 17 19]
```

Línea por línea:

- `alumnos` es una lista de tres fichas, una por alumno;
- `fn(a) = a.nota` es una pequeña función: recibe un alumno `a` y da su nota;
- `max_by` se queda con el alumno que tiene la nota más alta: la ficha de Grace;
- `map(fn(a) = a.nombre)` sustituye cada ficha por el nombre del alumno;
- la última línea ordena los alumnos por nota, y luego se queda solo con las notas.

`max_by` y `sort_by` reciben una función que dice **qué** comparar: aquí, la
nota de cada alumno.

Para **hacer** algo con cada ficha, como mostrarla, usa un bucle `for` (ver
[los bucles](boucles.md)):

```rythme
alumnos = [{nombre: "Ada" nota: 17} {nombre: "Alan" nota: 12}]

for a in alumnos do
  print("{a.nombre} ha sacado {a.nota}")
end
```

```sortie
Ada ha sacado 17
Alan ha sacado 12
```

En la primera vuelta, `a` es la ficha de Ada; en la segunda, la de Alan.

## Los diccionarios

Un diccionario sirve para encontrar rápido un valor a partir de un nombre: la edad
de una persona, el precio de un artículo, como en una agenda de teléfonos.

Un [diccionario](../debuter/glossaire.md#diccionario) (`dict`) asocia un
valor a cada **clave**, igual que un diccionario de verdad asocia una
definición a cada palabra. Las claves pueden ser de cualquier tipo: textos,
números, símbolos... Se construye a partir de una lista de pares
`[clave valor]`:

```rythme
edades = dict([["Bob" 25] ["Ada" 36]])
print(edades["Ada"] get(edades "Eve") len(edades))
mayores = put(edades "Bob" 26)
print(mayores)
print(edades)
```

```sortie
36 None 2
dict("Ada" => 36 "Bob" => 26)
dict("Ada" => 36 "Bob" => 25)
```

Línea por línea:

- `dict(...)` construye el diccionario a partir de dos pares: Bob tiene 25 años, Ada
  36;
- `edades["Ada"]` busca la clave `"Ada"` y da 36; `get(edades "Eve")` da `None`,
  porque Eve no está;
- `put(edades "Bob" 26)` fabrica un nuevo diccionario donde Bob tiene 26 años;
- el último `print` muestra que `edades` no se ha movido: Bob sigue teniendo 25 años.

`put` da un **nuevo** diccionario, y `edades` no ha cambiado. Para conservar el cambio
con el mismo nombre, escribe `edades["Bob"] = 26`. Un diccionario siempre
está ordenado según sus claves.

Las claves suelen ser **símbolos**, nombres precedidos de `:`. Para pasar por cada par,
un bucle `for` con dos nombres da la clave y el valor:

```rythme
existencias = dict([[:manzana 3] [:pera 0]])
print(existencias[:manzana] contains(existencias :kiwi) keys(existencias))

for fruta n in existencias do
  print(fruta n)
end
```

```sortie
3 false [:manzana :pera]
:manzana 3
:pera 0
```

> **Nota:** cuando los nombres se conocen de antemano (`nombre`, `edad`), usa
> un registro. Cuando las claves llegan con los datos (nombres de pila,
> palabras), usa un diccionario.

**Te toca:** escribe un programa que construya un diccionario `precios` donde
`"manzana"` cuesta 2 y `"pan"` cuesta 1, muestre el precio del pan, y luego muestre
una versión donde la manzana cuesta 3.

> **Solución**
>
> ```rythme
> precios = dict([["manzana" 2] ["pan" 1]])
> print(precios["pan"])
> print(put(precios "manzana" 3))
> ```
>
> ```sortie
> 1
> dict("manzana" => 3 "pan" => 1)
> ```

## Los conjuntos

> **Nota:** esta parte puede esperar. Léela cuando las bases estén firmes.

Un **conjunto** (`set`) guarda cada valor una sola vez, como una colección de
sellos sin repetidos:

```rythme
vistos = set([3 1 3 2 1])
print(vistos len(vistos) contains(vistos 2))
```

```sortie
set(1 2 3) 3 true
```

## Qué colección elegir

Cada colección tiene su uso, como cada cajón de una cocina. Esta tabla te ayuda a
elegir.

| Necesidad | Elección | Ejemplo |
|-----------|----------|---------|
| valores en un orden | lista | `[1 2 3]` |
| números seguidos | intervalo | `1..10` |
| una «ficha» con campos fijos | registro | `{nombre: "Ada" edad: 36}` |
| encontrar un valor por su clave | diccionario | `dict([["Ada" 36]])` |
| valores sin duplicados | conjunto | `set([1 2])` |

## Errores frecuentes

### Leer después del último elemento

```rythme norun
frutas = ["manzana" "pera" "higo"]
print(frutas[3])
```

```text
error[E007]: el índice 3 está fuera de rango: la lista tiene 3 elemento(s)
 --> main.ry:2:14
  |
2 | print(frutas[3])
  |              ^ no hay ningún elemento aquí
  |
  = ayuda: los índices válidos van de 0 a 2 (o -1 para el último elemento)
  = ayuda: para obtener una Option en vez de un error, usa `get(x 3)`
  = más sobre este error: `rythme explain E007`
```

Las posiciones empiezan en 0: con 3 elementos, la última es 2. Escribe
`frutas[2]`, `frutas[-1]`, o `get(frutas 3)` si el elemento puede faltar.

### Creer que push modifica la lista

```rythme norun
frutas = ["manzana" "pera"]
push(frutas "kiwi")
print(frutas)
```

```text
advertencia[W008]: el resultado de `push` se pierde
 --> main.ry:2:1
  |
2 | push(frutas "kiwi")
  | ^^^^^^^^^^^^^^^^^^^ este valor se pierde
  |
  = ayuda: `push(list x)` da un valor nuevo, y no cambia nada: `frutas` se queda como está.
      Para cambiar `frutas`, dale el valor nuevo:
        frutas = push(frutas "kiwi")
```

El programa sigue mostrando `["manzana" "pera"]`. Dale el nombre
`frutas` a la nueva lista: `frutas = push(frutas "kiwi")`.

### Cambiar el nombre del bucle, no la lista

```rythme norun
enemigos = [{nombre: "lobo" vida: 5} {nombre: "oso" vida: 9}]
for e in enemigos do e.vida -= 1
print(enemigos)
```

```text
advertencia[W001]: el nuevo valor de `e` se pierde en la vuelta siguiente del bucle
 --> main.ry:2:22
  |
2 | for e in enemigos do e.vida -= 1
  |                      ^
  |
  = ayuda: `e` es un nombre aparte; para cambiar `enemigos`, escribe:
        for [i e] in enumerate(enemigos) do enemigos[i].vida -= 1
```

`e` es otro nombre que `enemigos`: cambiar `e` no cambia la lista. Pasa por la lista y la
posición, como dice la ayuda: `enemigos[i].vida -= 1`.

### Leer un campo que no existe

```rythme norun
ada = {nombre: "Ada" edad: 36}
print(ada.ciudad)
```

```text
error[E010]: este registro no tiene el campo `ciudad`
 --> main.ry:2:11
  |
2 | print(ada.ciudad)
  |           ^^^^^^ campo desconocido
  |
  = nota: sus campos son: `nombre`, `edad`
  = ayuda: ¿quisiste decir `edad`?
  = ayuda: para obtener una Option en vez de un error, usa `get(registro "ciudad")`
  = más sobre este error: `rythme explain E010`
```

Comprueba la ortografía del campo, o usa `get(ada "ciudad")` si el campo
puede faltar.

## Ponte a prueba

**Pregunta 1:** con `xs = [4 8 15 16]`, ¿cuánto valen `xs[1]`, `xs[-1]` y
`len(xs)`?

> **Respuesta**
>
> `8`, `16` y `4`. La posición 1 es el segundo elemento, `-1` el último.

**Pregunta 2:** ¿qué muestra este programa?

```rythme
p = {x: 1 y: 2}
q = {..p y: 5}
print(p.y q.y)
```

> **Respuesta**
>
> `2 5`. `q` es un registro nuevo; `p` no ha cambiado.

**Pregunta 3:** quieres contar cuántas veces aparece cada nombre de pila.
¿Qué colección eliges?

> **Respuesta**
>
> Un diccionario: cada nombre es una clave, y su valor es el número de veces
> que aparece.

## En resumen

- Una lista se escribe `[1 2 3]`; `xs[0]` es el primer elemento, `xs[-1]`
  el último.
- `get` y `first` dan una `Option`, sin riesgo de detener el programa.
- Un registro `{nombre: "Ada" edad: 36}` agrupa campos, que se leen con un
  punto: `ada.nombre`.
- Un diccionario encuentra un valor por su clave; un conjunto guarda cada
  valor una sola vez.
- `xs[0] = 9`, `ada.edad = 37` y `d["clave"] = 2` dan un valor nuevo al nombre; otro
  nombre que tenía el mismo valor no cambia.
- `push`, `put` y `{..r campo: valor}` no modifican nada: fabrican un valor nuevo, que
  puede volver a tomar el mismo nombre: `xs = push(xs 4)`.

Siguiente: [diccionarios y conjuntos](dictionnaires.md)
