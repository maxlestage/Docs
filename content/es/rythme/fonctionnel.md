# Pensar de forma funcional

Esta página explica la forma de pensar de Rythme: valores que nunca se modifican, cadenas de funciones con `|>` o con puntos, y la buena elección entre un bucle y una función de listas.

> **Objetivos:**
>
> - sabrás por qué una función de Rythme nunca modifica lo que recibe;
> - sabrás encadenar pasos con `|>` o con puntos;
> - sabrás dar una pequeña función `fn(x) = ...` a otra función;
> - sabrás elegir entre un bucle y `map`, `filter`, `fold`, `find`...;
> - sabrás llevar un total, en un bucle o con `fold`.

## Valores que no cambian

Una función de Rythme nunca modifica lo que recibe. Da un valor
**nuevo**:

```rythme
numeros = [3 1 2]
ordenados = sort(numeros)
print(numeros ordenados)
```

```sortie
[3 1 2] [1 2 3]
```

`sort` no ha tocado `numeros`. Si quieres guardar la lista ordenada con el
mismo nombre, dale al **nombre** el valor nuevo:

```rythme
numeros = [3 1 2]
numeros = sort(numeros)
numeros = push(numeros 4)
print(numeros)
```

```sortie
[1 2 3 4]
```

El nombre cambia, el valor nunca. Es como una etiqueta: puedes despegarla de
una caja y pegarla en otra, pero la primera caja se queda como estaba. También
es así cuando cambias una sola parte: `numeros[0] = 9` da al nombre `numeros` una
lista nueva, y otro nombre de la lista antigua no cambia.

Así es más fácil de seguir: cuando das una lista a una función, sabes que la
encontrarás intacta después. Y una función que solo mira sus argumentos
siempre da el mismo resultado, como una tecla de calculadora: `√9` vale 3
hoy, mañana, y en cualquier orden.

Esto se llama **programación funcional**: construyes un programa juntando
funciones, que reciben un valor y dan uno nuevo.

## Encadenar con |>

`|>` se lee «luego». `x |> f` quiere decir `f(x)`. Y `x |> f(a)` quiere
decir `f(x a)`: el valor se convierte en el **primer argumento**. Así lees
el cálculo en el orden en que se hace:

```rythme
resultado = [1 2 3 4 5 6]
  |> filter(is_even)
  |> map(fn(x) = x * x)
  |> sum

print(resultado)
```

```sortie
56
```

Paso a paso: `[1 2 3 4 5 6]`, luego nos quedamos con los pares
`[2 4 6]`, luego los elevamos al cuadrado `[4 16 36]`, luego los
sumamos: 56. Sin `|>`, habría que leer al revés: `sum(map(filter(...) ...))`.

## Encadenar con puntos

El mismo cálculo, con llamadas en estilo método. Cada
línea que empieza por `.` continúa la anterior:

```rythme
resultado = [1 2 3 4 5 6]
  .filter(is_even)
  .map(fn(x) = x * x)
  .sum

print(resultado)
```

```sortie
56
```

`xs.filter(f)` y `xs |> filter(f)` quieren decir lo mismo. Elige el estilo
que prefieras, y mantenlo en todo tu programa.

## Dar una pequeña función

`map` y `filter` necesitan saber **qué hacer** con cada elemento. Se lo dices
con una función. Hay dos formas:

- una función sin nombre, `fn(x) = ...`, escrita ahí mismo, cuando el cálculo
  es corto;
- el nombre de una función, sin paréntesis, cuando ya existe o cuando merece
  un nombre.

```rythme
fn precio_rebajado(precio) = precio - precio * 20 // 100

precios = [50 120 80]
print(precios.map(fn(p) = p + 5))
print(precios.map(precio_rebajado))
```

```sortie
[55 125 85]
[40 96 64]
```

En `fn(p) = p + 5`, `p` es el nombre que das al elemento recibido: 50, luego
120, luego 80.

## map, filter y reject

- `map` transforma cada elemento;
- `filter` conserva aquellos para los que la función responde
  `true`;
- `reject` quita aquellos para los que la función responde `true`.

```rythme
palabras = ["gato" "elefante" "pez" "jirafa"]
print(palabras.map(fn(p) = p.upper))
print(palabras.filter(fn(p) = len(p) > 3))
print(palabras.reject(fn(p) = len(p) > 3))
```

```sortie
["GATO" "ELEFANTE" "PEZ" "JIRAFA"]
["gato" "elefante" "jirafa"]
["pez"]
```

Piensa en un colador: `filter` conserva lo que se queda en el colador,
`reject` conserva lo que pasa a través.

## Reunirlo todo con fold

`fold(lista inicio f)` recorre la lista guardando un **acumulador**, un
valor que crece con cada elemento. `f` recibe el acumulador y el elemento,
y da el nuevo acumulador:

```rythme
total = fold([1 2 3 4] 0 fn(acc x) = acc + x)
mas_larga = ["kiwi" "plátano" "higo"].fold("" fn(mejor p) = if len(p) > len(mejor) then p else mejor)
print(total mas_larga)
```

```sortie
10 plátano
```

Para `total`, el acumulador vale 0 al principio, luego 0 + 1 = 1, luego
1 + 2 = 3, luego 3 + 3 = 6, luego 6 + 4 = 10. `scan` muestra estos pasos:

```rythme
print(scan([1 2 3 4] 0 fn(acc x) = acc + x))
```

```sortie
[1 3 6 10]
```

`fold` sirve cuando no existe una función más simple. Para estos dos cálculos,
`sum([1 2 3 4])` y `max_by(["kiwi" "plátano" "higo"] len)` ya hacen el trabajo.

## Bucle o función de listas

Rythme tiene bucles, `for` y `while` (mira [los bucles](boucles.md)), y
funciones de listas. Hazte una pregunta: ¿quieres **hacer** algo, o
**calcular** un valor?

- Para hacer algo con cada elemento, como mostrarlo, escribe un bucle `for`.
- Para calcular un valor a partir de una lista, una función de listas es más
  corta, y su nombre dice lo que hace.

| Quieres... | Escribe |
|------------|---------|
| mostrar cada elemento | `for x in xs do print(x)` |
| una lista nueva, elemento a elemento | `map` |
| conservar o quitar algunos elementos | `filter`, `reject` |
| sumar | `sum` |
| contar | `count` |
| buscar | `find`, `any`, `all` |
| tomar el principio de la lista | `take_while` |
| otro cálculo sobre toda la lista | `fold`, o un bucle `for` |
| repetir mientras una condición es verdadera | `while` |

```rythme
numeros = [4 8 15 16 23 42]
print(find(numeros is_odd) any(numeros fn(x) = x > 40) all(numeros fn(x) = x > 0))
print(take_while(numeros is_even) count(numeros is_even))
```

```sortie
Some(15) true true
[4 8] 4
```

- `find` da el primer elemento que cumple, dentro de una `Option`;
- `any` responde `true` si **al menos un** elemento cumple, `all` si
  **todos** cumplen;
- `take_while` toma los elementos mientras cumplen, y luego se detiene;
- `count` cuenta los que cumplen.

## Llevar un total en un bucle

Esta es la misma suma, escrita de tres formas:

```rythme
precios = [12 5 8]

total = 0

for p in precios do
  total += p
end

print(total)

print(fold(precios 0 fn(acc p) = acc + p))
print(sum(precios))
```

```sortie
25
25
25
```

- El bucle da un valor nuevo al nombre `total` en cada vuelta: 0, luego 12,
  luego 17, luego 25.
- `fold` hace el mismo camino: el acumulador `acc` hace el papel de `total`.
- `sum` es la más corta, y la más clara.

> **Consejo:** cuando existe una función ya hecha, prefiérela. Si no, usa la
> forma que te resulte más fácil de leer: el bucle es muy buena elección, sobre
> todo si el cálculo ocupa varias líneas.

## Un bucle mientras

A veces no hay lista, y no sabes cuántas vueltas harán falta. Ese es el
trabajo de `while`. Esta es la sucesión de Collatz: mientras `n` no valga 1,
lo divides entre 2 si es par; si no, calculas `3 * n + 1`. Cuentas los pasos:

```rythme
n = 27
pasos = 0

while n != 1 do
  n = if is_even(n) then n // 2 else 3 * n + 1
  pasos += 1
end

print(pasos)
```

```sortie
111
```

En cada vuelta, `n` y `pasos` reciben un valor nuevo. Cuando `n` vale 1, la
condición `n != 1` es falsa y el bucle se detiene.

Existe otra herramienta para repetir, la
[recursión](../debuter/glossaire.md#recursion): una función que se llama a sí
misma. Es el tema del [capítulo siguiente](recursion.md).

## Errores frecuentes

### Olvidar fn en map

```rythme norun
print([1 2 3] |> map(x * 2))
```

```text
error[E003]: nombre desconocido `x`
 --> main.ry:1:22
  |
1 | print([1 2 3] |> map(x * 2))
  |                      ^ no definido
  |
  = ayuda: `map` quiere una función: `fn(x) = x * 2`
  = más sobre este error: `rythme explain E003`
```

`map` espera una **función**, no un cálculo. Escribe
`map(fn(x) = x * 2)`.

### Poner los argumentos de fold en desorden

```rythme norun
total = fold([1 2 3] fn(acc x) = acc + x 0)
print(total)
```

```text
error[E005]: `fold` espera una función como argumento 3, pero recibió Int 0
 --> main.ry:1:42
  |
1 | total = fold([1 2 3] fn(acc x) = acc + x 0)
  |                                          ^ tipo de valor incorrecto
  |
  = ayuda: uso: `fold(list start f)`
  = más sobre este error: `rythme explain E005`
```

El orden es: la lista, el valor inicial y luego la función.
`fold([1 2 3] 0 fn(acc x) = acc + x)`.

### Un filtro que no responde true o false

```rythme norun
print([1 2 3].filter(fn(x) = x % 2))
```

```text
error[E005]: la función dada a `filter` debe devolver true o false, pero devolvió un valor de tipo Int
 --> main.ry:1:22
  |
1 | print([1 2 3].filter(fn(x) = x % 2))
  |                      ^^^^^^^^^^^^^ devuelve un valor de tipo Int
  |
  = ayuda: uso: `filter(list f)`
  = más sobre este error: `rythme explain E005`
```

En Python, `1` cuenta como verdadero. En Rythme no: haz una pregunta de
verdad, `x % 2 == 1`.

### Calcular justo después de una cadena

```rythme norun
print([1 2 3] |> sum + 1)
```

```text
error[E001]: `+` no puede seguir directamente a un paso `|>`
 --> main.ry:1:22
  |
1 | print([1 2 3] |> sum + 1)
  |                      ^
  |
  = ayuda: `|>` va después de los cálculos: pon la cadena entre paréntesis,
      como `(x |> f) + 1`, o continúala con una función: `x |> f |> fn(v) = v + 1`
  = más sobre este error: `rythme explain E001`
```

Pon la cadena entre paréntesis: `([1 2 3] |> sum) + 1`.

## Ponte a prueba

**Pregunta 1:** reescribe `upper(trim("  hola "))` con `|>`.

> **Respuesta**
>
> `"  hola " |> trim |> upper`. Se lee en orden: primero `trim`, luego
> `upper`.

**Pregunta 2:** ¿cuánto vale `fold([2 3 4] 1 fn(acc x) = acc * x)`?

> **Respuesta**
>
> `24`: 1 × 2 = 2, luego 2 × 3 = 6, luego 6 × 4 = 24.

**Pregunta 3:** ¿qué función sustituye a un bucle que busca el primer
número negativo de una lista?

> **Respuesta**
>
> `find(numeros fn(x) = x < 0)`. Da `Some(numero)`, o `None` si no hay
> ninguno.

## En resumen

- Una función nunca modifica lo que recibe: da un valor nuevo, que puedes
  guardar con el mismo nombre.
- `x |> f(a)` quiere decir `f(x a)`: lees el cálculo en orden.
- `fn(x) = ...` es una pequeña función sin nombre, que se da a `map` o a
  `filter`.
- Para calcular un valor a partir de una lista: `map`, `filter`, `sum`,
  `find`, `count`, `fold`.
- Para hacer algo con cada elemento: `for`; para repetir «mientras»: `while`.

Siguiente: [la recursión](recursion.md)
