# Seguir un programa paso a paso

Esta página te enseña a ejecutar un programa Rythme «en tu cabeza», con una tabla que sigue los valores en cada paso, sobre siete pequeños programas cada vez más completos.

> **Objetivos:**
>
> - sabrás rellenar una tabla de seguimiento, una fila por paso;
> - sabrás seguir una condición, un bucle, una llamada a función y una función recursiva;
> - sabrás adivinar lo que muestra un programa **antes** de ejecutarlo;
> - sabrás hacer que un programa muestre sus pasos, con `print`, `debug`, `rythme steps` y `rythme debug`.

## Por qué seguir un programa a mano

Un ordenador sigue las instrucciones una por una, sin saltarse nunca una
línea. Para entender un programa, haz lo mismo: juega a ser el ordenador.

Es como seguir una receta de cocina con el dedo: lees una línea, haces lo
que dice, anotas por dónde vas y pasas a la siguiente.

Tu herramienta es una **tabla de seguimiento**: una columna por nombre, una
fila por paso. Necesitas una hoja y un lápiz.

```text
 ┌───────┬──────────────────────┬──────────┬──────────┐
 │ Línea │ Qué pasa             │ nombre 1 │ nombre 2 │
 ├───────┼──────────────────────┼──────────┼──────────┤
 │   1   │ ...                  │   ...    │          │
 │   2   │ ...                  │   ...    │   ...    │
 └───────┴──────────────────────┴──────────┴──────────┘
```

Cada ejemplo de esta página sigue el mismo método:

1. lee el código;
2. **antes de ejecutarlo, adivina lo que se muestra**, y anótalo;
3. rellena la tabla de seguimiento;
4. ejecuta el programa y compara.

> **Recuerda:** equivocarte al adivinar no es grave. Justamente ahí es
> donde se aprende: la tabla muestra dónde se separan tu idea y el
> ordenador.

## Un nombre puede cambiar, un valor no

En Rythme, un nombre puede recibir un **valor nuevo** por el camino:

```rythme
total = 10
total = total + 5
total += 1
print(total)
```

```sortie
16
```

En la segunda línea, el ordenador calcula **primero** lo que está a la
derecha del `=`, con el valor antiguo: `10 + 5`. Después, da el resultado al
nombre: `total` vale ahora 15. `total += 1` es la forma corta de escribir
`total = total + 1`.

Un [valor](../debuter/glossaire.md#valor), en cambio, es
[inmutable](../debuter/glossaire.md#inmutable). `push(xs 4)` da una lista
**nueva**, y `xs = push(xs 4)` se la da al nombre `xs`. `xs[0] = 9` también da una lista
nueva al nombre `xs`: otro nombre que tenía la antigua no cambia (mira
[las trampas](pieges.md)).

En tu tabla, no borres nunca nada: cuando un nombre recibe un valor nuevo,
escríbelo **en una fila nueva**, en la misma columna. El valor de un nombre
es siempre el último escrito en su columna.

Y cuando el programa se repite, con un bucle o una función recursiva, se
escribe una fila por **vuelta**.

## Programa 1: nombres uno tras otro

```rythme
precio = 8
cantidad = 3
total = precio * cantidad
descuento = total // 4
a_pagar = total - descuento
print("A pagar: {a_pagar} €")
```

**Antes de ejecutarlo, adivina lo que se muestra.** Recuerda: `//` es la
división entera, solo conserva la parte entera.

La tabla de seguimiento, línea por línea:

| Línea | Qué pasa | precio | cantidad | total | descuento | a_pagar |
|-------|----------|--------|----------|-------|-----------|---------|
| 1 | `precio` recibe 8 | 8 | | | | |
| 2 | `cantidad` recibe 3 | 8 | 3 | | | |
| 3 | `8 * 3` | 8 | 3 | 24 | | |
| 4 | `24 // 4` | 8 | 3 | 24 | 6 | |
| 5 | `24 - 6` | 8 | 3 | 24 | 6 | 18 |
| 6 | muestra el texto | 8 | 3 | 24 | 6 | 18 |

```sortie
A pagar: 18 €
```

En la línea 6, Rythme sustituye `{a_pagar}` por el valor de la columna
`a_pagar`: 18. Mira la escalera: aquí, cada fila da un valor a **un** nombre
nuevo, y los demás nombres conservan el suyo.

Prueba: pon `cantidad = 5`. Rellena primero la tabla: `total` vale 40,
`descuento` 10, y el programa muestra `A pagar: 30 €`.

> **Recuerda:** una línea del programa, una fila de la tabla. Para
> calcular, busca el valor de un nombre en **su columna**, más arriba.

## Programa 2: una condición

```rythme
temperatura = 18
lluvia = true

ropa = if temperatura >= 25 then "un pantalón corto"
  else if temperatura >= 15 then "un jersey"
  else "un abrigo"

accesorio = if lluvia then " y un paraguas" else ""
print("Hoy: {ropa}{accesorio}")
```

**Antes de ejecutarlo, adivina lo que se muestra.**

Para una [condición](../debuter/glossaire.md#condicion), añade dos
columnas: la **pregunta** que se hace, y la **respuesta**, `true` o `false`.

| Línea | Pregunta | Respuesta | Qué pasa | ropa | accesorio |
|-------|----------|-----------|----------|------|-----------|
| 1-2 | | | `temperatura` = 18, `lluvia` = true | | |
| 4 | ¿`18 >= 25`? | `false` | se pasa al `else` | | |
| 5 | ¿`18 >= 15`? | `true` | se toma `"un jersey"` | `"un jersey"` | |
| 8 | ¿`lluvia`? | `true` | se toma el texto del `then` | `"un jersey"` | `" y un paraguas"` |
| 9 | | | se pegan los dos textos | `"un jersey"` | `" y un paraguas"` |

```sortie
Hoy: un jersey y un paraguas
```

Las preguntas se hacen **de arriba abajo**, y la primera respuesta `true`
gana: la línea 6 (`"un abrigo"`) nunca se lee. Las líneas vacías también
cuentan, como en tu editor.

```text
 ¿18 >= 25? ── no ──► ¿18 >= 15? ── sí ──► "un jersey"   (se para ahí)
     │
     sí
     ▼
 "un pantalón corto"
```

Prueba: pon `temperatura = 30` y `lluvia = false`. El programa muestra
`Hoy: un pantalón corto`: la primera pregunta responde `true`, y
`accesorio` vale el texto vacío `""`.

> **Recuerda:** para una condición, escribe la pregunta y su respuesta en
> la tabla. Solo se calcula la rama elegida.

## Programa 3: sumar con un bucle

Un [bucle](../debuter/glossaire.md#bucle) `for` repite las mismas líneas
para **cada elemento** de una lista. Aquí, `total` es como una cesta que
llenas mientras avanzas por una tienda.

```rythme
compras = [4 10 3 7]
total = 0

for x in compras do
  total += x
end

print("Total: {total}")
```

**Antes de ejecutarlo, adivina lo que se muestra.**

El bucle da una vuelta **por elemento**. En cada vuelta, `x` toma el
elemento siguiente, y `total` recibe un valor nuevo:

| Vuelta | total (antes) | x | total (después) |
|--------|---------------|---|-----------------|
| inicio | | | 0 |
| 1 | 0 | 4 | 4 |
| 2 | 4 | 10 | 14 |
| 3 | 14 | 3 | 17 |
| 4 | 17 | 7 | 24 |
| fin | | | 24 |

```sortie
Total: 24
```

El secreto de una buena tabla para un bucle: el **total (antes)** de una
vuelta es el **total (después)** de la vuelta anterior. Sigue la flecha:

```text
 0 ──(+4)──► 4 ──(+10)──► 14 ──(+3)──► 17 ──(+7)──► 24
```

El `print` está después de `end`, o sea fuera del bucle: solo se hace una
vez, al final.

Cuando hayas entendido la tabla, aquí tienes la versión corta. `sum` hace la
misma suma en una línea:

```rythme
compras = [4 10 3 7]
print(sum(compras))
```

```sortie
24
```

Prueba: cambia `total = 0` por `total = 100`, como un monedero que ya tiene
100 €. La tabla empieza en 100, y el programa muestra `Total: 124`.

> **Recuerda:** para un bucle `for`, una fila por elemento; el valor inicial
> de una vuelta es siempre el resultado de la fila de arriba.

## Programa 4: una función llamada dos veces

```rythme
fn con_iva(neto) = neto + neto * 20 // 100

libro = con_iva(15)
boli = con_iva(5)
print(libro boli libro + boli)
```

**Antes de ejecutarlo, adivina lo que se muestra.** `con_iva` añade un 20 %
a un precio.

Una [función](../debuter/glossaire.md#funcion) es una pequeña máquina:
le metes un valor y sale otro. En cada llamada, su
[parámetro](../debuter/glossaire.md#parametro) `neto` toma el valor dado,
solo mientras dura la llamada.

```text
 programa                              función con_iva
 ────────                              ───────────────
 libro = con_iva(15)  ── neto = 15 ──►   15 + 15 * 20 // 100
                                         = 15 + 300 // 100
                                         = 15 + 3
                      ◄── 18 ─────────   = 18
 boli = con_iva(5)    ── neto = 5 ───►   5 + 5 * 20 // 100
                                         = 5 + 100 // 100
                                         = 5 + 1
                      ◄── 6 ──────────   = 6
```

La tabla de seguimiento tiene una columna para `neto`. Solo tiene valor
**durante** una llamada:

| Paso | Quién trabaja | neto | Cálculo | libro | boli |
|------|---------------|------|---------|-------|------|
| 1 | el programa llama a `con_iva(15)` | 15 | | | |
| 2 | `con_iva` | 15 | `15 + 300 // 100` = 18 | | |
| 3 | retorno: `libro` recibe 18 | | | 18 | |
| 4 | el programa llama a `con_iva(5)` | 5 | | 18 | |
| 5 | `con_iva` | 5 | `5 + 100 // 100` = 6 | 18 | |
| 6 | retorno: `boli` recibe 6 | | | 18 | 6 |
| 7 | `print`, con `18 + 6` = 24 | | | 18 | 6 |

```sortie
18 6 24
```

Las dos llamadas son independientes: el `neto` de la primera llamada se
olvida antes de la segunda. Es como una máquina de café: cada taza se
prepara desde cero.

Prueba: añade `cuaderno = con_iva(con_iva(10))`. Sigue primero la llamada
de **dentro**: `con_iva(10)` da 12, luego `con_iva(12)` da
`12 + 240 // 100`, o sea 14.

> **Recuerda:** en cada llamada, anota el valor del parámetro, calcula, y
> luego lleva el resultado al sitio donde estaba escrita la llamada.

## Programa 5: una lista, con una condición dentro

Contamos los alumnos aprobados (nota de 10 o más):

```rythme
notas = [12 7 15 9 10]
aprobados = 0

for nota in notas do
  if nota >= 10 then aprobados += 1
end

print("{aprobados} aprobados de {len(notas)}")
```

**Antes de ejecutarlo, adivina lo que se muestra.** Cuidado con la nota 10.

Es un bucle (programa 3) con una condición (programa 2) en cada vuelta.
Aquí, el `if` no tiene `else`: cuando la respuesta es `false`, no hace nada.
La tabla junta las dos cosas:

| Vuelta | aprobados (antes) | nota | ¿`nota >= 10`? | aprobados (después) |
|--------|-------------------|------|----------------|---------------------|
| inicio | | | | 0 |
| 1 | 0 | 12 | `true` | 1 |
| 2 | 1 | 7 | `false` | 1 |
| 3 | 1 | 15 | `true` | 2 |
| 4 | 2 | 9 | `false` | 2 |
| 5 | 2 | 10 | `true` | 3 |

```sortie
3 aprobados de 5
```

En la vuelta 5, `10 >= 10` es verdadero: `>=` quiere decir «mayor **o
igual**». Con `>`, el alumno que tiene 10 no se contaría.

Cuando hayas entendido la tabla, aquí tienes la versión corta. `count` hace
el mismo trabajo en una línea:

```rythme
notas = [12 7 15 9 10]
print(count(notas fn(n) = n >= 10))
```

```sortie
3
```

Prueba: cambia `>=` por `>` en el bucle. Solo cambia la fila de la vuelta 5
en la tabla (`false`, `aprobados` se queda en 2), y el programa muestra
`2 aprobados de 5`.

> **Recuerda:** una condición dentro de un bucle añade una columna
> «¿pregunta?» en cada vuelta. Cuando la respuesta es `false`, el contador
> conserva su valor.

## Programa 6: un bucle while

Un bucle `while` repite sus líneas **mientras** su condición es verdadera.
Ahorras 30 € al mes para una bici de 100 €:

```rythme
ahorros = 0
meses = 0

while ahorros < 100 do
  ahorros += 30
  meses += 1
end

print("{meses} meses, {ahorros} €")
```

**Antes de ejecutarlo, adivina lo que se muestra.**

La pregunta se hace **antes de cada vuelta**. Ponla la primera en la tabla:

| Vuelta | ¿`ahorros < 100`? | ahorros (después) | meses (después) |
|--------|-------------------|-------------------|-----------------|
| inicio | | 0 | 0 |
| 1 | `0 < 100`: `true` | 30 | 1 |
| 2 | `30 < 100`: `true` | 60 | 2 |
| 3 | `60 < 100`: `true` | 90 | 3 |
| 4 | `90 < 100`: `true` | 120 | 4 |
| fin | `120 < 100`: `false` | 120 | 4 |

```sortie
4 meses, 120 €
```

La pregunta se hace 5 veces, pero solo hay 4 vueltas: la última respuesta,
`false`, para el bucle.

Prueba: cambia `ahorros = 0` por `ahorros = 100`. La primera respuesta ya es
`false`: el bucle no da ninguna vuelta, y el programa muestra
`0 meses, 100 €`.

> **Recuerda:** para un bucle `while`, escribe la pregunta y su respuesta en
> cada vuelta, sin olvidar la última, la que responde `false`.

## Programa 7: una función recursiva

Una función [recursiva](../debuter/glossaire.md#recursion) se llama a sí
misma, sobre una lista más corta, hasta llegar a la lista vacía (mira
[la recursión](recursion.md)). Es otra forma de repetir. Aquí tienes la suma
del programa 3, escrita así:

```rythme
fn sumar([] total) = total
fn sumar([x ..resto] total) = sumar(resto total + x)

print(sumar([4 10 3 7] 0))
```

La primera definición sirve para `[]`, la lista vacía. En la segunda,
`[x ..resto]` quiere decir: `x` es el primer elemento, y `resto` es la lista
de todos los demás.

**Antes de ejecutarlo, adivina lo que se muestra.**

Para cada llamada, anota **qué definición** se elige, y los valores de los
parámetros:

| Llamada | Lista recibida | total recibido | Definición elegida | x | resto | Llamada siguiente |
|---------|----------------|----------------|--------------------|---|-------|-------------------|
| 1 | `[4 10 3 7]` | 0 | `[x ..resto]` | 4 | `[10 3 7]` | `sumar([10 3 7] 4)` |
| 2 | `[10 3 7]` | 4 | `[x ..resto]` | 10 | `[3 7]` | `sumar([3 7] 14)` |
| 3 | `[3 7]` | 14 | `[x ..resto]` | 3 | `[7]` | `sumar([7] 17)` |
| 4 | `[7]` | 17 | `[x ..resto]` | 7 | `[]` | `sumar([] 24)` |
| 5 | `[]` | 24 | `[]`: se para | | | resultado: 24 |

```sortie
24
```

Compara con el programa 3: la columna `total` contiene exactamente los
mismos números. El bucle da un valor nuevo al nombre `total`; la recursión
pasa ese valor a la llamada siguiente.

```text
 sumar([4 10 3 7] 0)
   └─► sumar([10 3 7] 4)
         └─► sumar([3 7] 14)
               └─► sumar([7] 17)
                     └─► sumar([] 24)  ──►  24
```

Prueba: llama a `sumar([] 0)`. La tabla solo tiene una fila: se elige
enseguida la primera definición, y el programa muestra `0`.

> **Recuerda:** para una recursión, una fila por llamada. Anota qué
> definición se elige: es ella la que decide si se sigue.

## Hacer que el programa muestre sus pasos

¿Tu tabla y el programa no están de acuerdo? Pide al programa que muestre
sus pasos.

### print, con etiquetas

Añade un `print` **con una etiqueta**: el nombre de lo que muestras. Un
número solo, en medio de otros, no dice nada. En un bucle, ponlo justo antes
de `end`: muestra los valores al final de cada vuelta.

```rythme
notas = [12 7 15]
aprobados = 0

for nota in notas do
  if nota >= 10 then aprobados += 1
  print("nota = {nota}, aprobados = {aprobados}")
end

print("Al final: aprobados = {aprobados}")
```

```sortie
nota = 12, aprobados = 1
nota = 7, aprobados = 1
nota = 15, aprobados = 2
Al final: aprobados = 2
```

Cada línea mostrada es una fila de tu tabla. Compáralas una por una: la
primera que difiere muestra tu error.

> **Consejo:** cuando lo hayas encontrado, quita esos `print`. Sirven para
> buscar, no para quedarse.

### debug: mostrar sin cambiar nada

`debug(valor)` muestra un valor **y lo devuelve tal cual**. Así que puedes
añadirlo en medio de un cálculo sin romperlo:

```rythme
precio = 8
total = debug(precio * 3) - 6
print("total = {total}")
```

```sortie
total = 18
```

El programa también muestra, aparte, la posición del `debug` en el archivo
(línea 2, columna 9) y el valor:

```text
[debug main.ry:2:9] 24
```

Este mensaje va a la **salida de error**, un canal separado de la salida
normal: no se mezcla con los resultados de tu programa.

### rythme steps: el cálculo completo

`rythme steps archivo.ry` muestra cada paso de cada línea, como tu tabla.
Con el programa 1 guardado en `compras.ry`:

```text
$ rythme steps compras.ry
precio = 8

cantidad = 3

total = precio * cantidad
  → 8 * cantidad
  → 8 * 3
  → 24

descuento = total // 4
  → 24 // 4
  → 6

a_pagar = total - descuento
  → 24 - descuento
  → 24 - 6
  → 18

print("A pagar: {a_pagar} €")
  → print("A pagar: 18 €")
A pagar: 18 €
  → ()
```

Cada `→` es un paso: un nombre sustituido por su valor, o una operación
hecha. Para una sola expresión, dala entre comillas. Con el programa 7 en
`suma.ry`:

```text
$ rythme steps suma.ry "sumar([4 10 3 7] 0)"
sumar([4 10 3 7] 0)
  → sumar([10 3 7] 4)
  → sumar([3 7] 14)
  → sumar([7] 17)
  → sumar([] 24)
  → 24
```

Es exactamente la columna «Llamada siguiente» de tu tabla.

Un bucle se sigue **vuelta a vuelta**. Con el programa 3 en `total.ry`:

```text
$ rythme steps total.ry
compras = [4 10 3 7]

total = 0

for x in compras do
  total += x
end
  • x = 4
    → total = 4
  • x = 10
    → total = 14
  • x = 3
    → total = 17
  • x = 7
    → total = 24
  → ()

print("Total: {total}")
  → print("Total: 24")
Total: 24
  → ()
```

Cada `•` es una vuelta, con el valor de `x`. Debajo, `→ total = 4` da el nuevo
valor del nombre: son las columnas «x» y «total (después)» de tu tabla. En un
bucle `while`, el `•` muestra la pregunta y su respuesta, como
`• 120 < 100 → false` al final del programa 6.

El botón «Pasos» del playground y `:steps` en modo interactivo muestran los
mismos pasos. El capítulo [entender un cálculo paso a paso](etapes.md)
explica todas las opciones.

### rythme debug: el depurador

Un **depurador** pone el programa en pausa donde tú le pidas, para mirar el
valor de cada nombre en ese momento. Con el programa 3 en `total.ry`, hagamos
una pausa en la línea 5, la de `total += x`:

```text
$ rythme debug total.ry
Depurando total.ry. Haz una pausa en algún sitio con `break 12` o `break función`, luego `run`; `help` lista los comandos.
(debug) break 5
punto de interrupción 1 en total.ry:5
(debug) run
● punto de interrupción 1
→ total.ry:5  nivel principal
  5 |   total += x
(debug) locals
  x = 4
  compras = [4 10 3 7]
  total = 0
(debug) continue
● punto de interrupción 1
→ total.ry:5  nivel principal
  5 |   total += x
(debug) locals
  x = 10
  compras = [4 10 3 7]
  total = 4
(debug) quit
depurador detenido
```

Tú escribes lo que sigue a `(debug)`. `break 5` elige la línea, `run` ejecuta
el programa, `locals` muestra los nombres y sus valores, `continue` sigue
hasta la pausa siguiente, `quit` lo para todo. En cada pausa, la línea 5
**todavía no** se ha hecho: `x` y `total` son las columnas «x» y
«total (antes)» de tu tabla.

`rythme help debug` da la lista de los comandos, y
[depurar](../debuter/deboguer.md) un método para buscar un error.

### scan: todas las vueltas de un fold

> **Nota:** esta parte puede esperar. Léela cuando conozcas
> [fold](fonctionnel.md).

`fold` escribe el bucle del programa 3 en una sola expresión: empieza en 0,
y una pequeña función da el nuevo total en cada vuelta. Cambia `fold` por
`scan`, y obtienes **todos** los totales, es decir, la última columna de tu
tabla:

```rythme
compras = [4 10 3 7]
print(fold(compras 0 fn(total x) = total + x))
print(scan(compras 0 fn(total x) = total + x))
```

```sortie
24
[4 14 17 24]
```

> **Recuerda:** `print` con etiquetas para seguir un bucle, `debug` en medio
> de un cálculo, `rythme steps` para ver un cálculo o un bucle entero,
> `rythme debug` para pararse en una línea.

## Errores frecuentes

Estos errores se cometen **al rellenar la tabla**. Los programas de abajo
muestran lo que pasa cuando se escribe el código con la misma idea
equivocada.

### Calcular sin guardar el resultado

Piensas «en cada vuelta, sumo `x` a `total`», y escribes solo el cálculo:

```rythme norun
compras = [4 10 3]
total = 0

for x in compras do
  total + x
end

print(total)
```

```text
error[E024]: esta línea calcula un valor pero no hace nada con él
 --> main.ry:5:3
  |
5 |   total + x
  |   ^^^^^^^^^ este valor se pierde
  |
  = ayuda: para cambiar `total`, escribe `total += x`
  = ayuda: para conservar el valor, dale un nombre: `resultado = ...`; para mostrarlo: `print(...)`.
      Por sí sola, la línea `x + 1` calcula un resultado que nada conserva.
  = más sobre este error: `rythme explain E024`
```

`total + x` calcula un número, pero no se lo da a nadie. En la tabla, la
columna `total` se quedaría en 0. Solo un `=` rellena una casilla: escribe
`total = total + x` o, más corto, `total += x`.

Eso quiere decir la última frase del mensaje: `x + 1` da un número nuevo, pero
nada lo conserva. El nombre `x` conserva su valor mientras ningún `=` le dé
otro.

### Volver al valor inicial en vez del último

El valor inicial se da **antes** del bucle. Dentro del bucle, vuelve en cada
vuelta:

```rythme
compras = [4 10 3 7]
total = 0

for x in compras do
  total = 0
  total += x
end

print(total)
```

```sortie
7
```

Queríamos 24. Aquí, cada vuelta pone `total` otra vez a `0` y luego suma `x`:
el resultado es el último elemento. La tabla lo muestra enseguida: la
columna «total (antes)» nunca se usa. Quita el `total = 0` del bucle, y
conserva el de antes.

### Olvidar una vuelta, o contar una de más

`1..5` contiene **5** números: 1 y 5 incluidos. Pero `slice(lista 1 3)`
se para **antes** de la posición 3, y las posiciones empiezan en 0.

```rythme
print(len(1..5) 1..5)
print(slice([10 20 30 40] 1 3))
```

```sortie
5 [1 2 3 4 5]
[20 30]
```

Antes de rellenar la tabla, escribe la lista entera y numera sus
posiciones empezando en 0. Cuenta las filas al final: tiene que haber una
por elemento.

### Confundir lo que se muestra con lo que se devuelve

`print` **muestra** un texto, pero lo que **devuelve** es `()`, el valor
«nada interesante».

```rythme
x = print("hola")
print(x)
```

```sortie
hola
()
```

En la tabla, mantén separadas dos cosas: la columna del valor, y lo que
aparece en la pantalla.

## Ponte a prueba

**Pregunta 1:** rellena la tabla de este programa. ¿Qué muestra?

```rythme
a = 5
b = a * 2
c = b - a
print(a + b + c)
```

> **Respuesta**
>
> | Línea | a | b | c |
> |-------|---|---|---|
> | 1 | 5 | | |
> | 2 | 5 | 10 | |
> | 3 | 5 | 10 | 5 |
>
> Muestra `20`: 5 + 10 + 5.

**Pregunta 2:** ¿qué muestra este bucle? Haz la tabla de las vueltas.
(`producto *= x` quiere decir `producto = producto * x`.)

```rythme
producto = 1

for x in [2 3 4] do
  producto *= x
end

print(producto)
```

> **Respuesta**
>
> | Vuelta | producto (antes) | x | producto (después) |
> |--------|------------------|---|--------------------|
> | inicio | | | 1 |
> | 1 | 1 | 2 | 2 |
> | 2 | 2 | 3 | 6 |
> | 3 | 6 | 4 | 24 |
>
> Muestra `24`. Se empieza en 1, no en 0: con 0, todo se
> multiplicaría por cero.

**Pregunta 3:** con `fn f(n) = if n > 3 then n - 3 else n + 3`, ¿cuánto
vale `f(f(2))`?

> **Respuesta**
>
> Se empieza por la llamada de dentro. `f(2)`: la pregunta `2 > 3`
> responde `false`, así que 2 + 3 = 5. Luego `f(5)`: `5 > 3` responde
> `true`, así que 5 - 3 = 2. El resultado es `2`.

## En resumen

- Para entender un programa, juega a ser el ordenador: una línea de
  código, una fila de la tabla de seguimiento.
- Adivina la salida **antes** de ejecutar, y luego compara: la diferencia
  muestra lo que te queda por entender.
- Cuando un nombre recibe un valor nuevo (`total += x`), escríbelo en una
  fila nueva: el último valor de la columna es el bueno.
- Para un bucle o una recursión, una fila por vuelta o por llamada; el valor
  inicial es el de la fila de arriba.
- Para un bucle `while`, escribe también la última pregunta, la que responde
  `false`.
- `print` con etiquetas, `debug`, `rythme steps` y `rythme debug` muestran
  los pasos del programa.

Siguiente: [las trampas del principiante en Rythme](pieges.md).
