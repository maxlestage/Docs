# Las trampas del principiante en Rythme

Esta página reúne las doce sorpresas que más a menudo bloquean a los principiantes en Rythme, sobre todo a quienes vienen de otro lenguaje, cada una con el mensaje real y la forma correcta de escribirlo.

> **Objetivos:**
>
> - sabrás por qué `push` no modifica una lista, y cómo cambiar un valor sin sorpresas;
> - sabrás escribir un bucle sin equivocarte, y reemplazar un valor `null`;
> - sabrás evitar las trampas de los números: `/`, `//` y `0.1 + 0.2`;
> - sabrás qué hace `+` entre un texto y un número;
> - sabrás leer los mensajes de Rythme cuando caigas en una trampa.

## Cómo leer esta página

Cada trampa sigue el mismo orden:

```text
1. Lo que esperas            (la costumbre de otro lenguaje)
2. Lo que hace Rythme        (el código y su mensaje real)
3. Por qué                   (una o dos frases)
4. La corrección             (el código que funciona)
```

No hace falta leerlo todo de una vez. Vuelve aquí cuando un mensaje te
sorprenda.

> **Recuerda:** Rythme casi siempre te avisa. Lee la línea `ayuda:` del
> mensaje: a menudo da la corrección.

## Las trampas de los valores

### 1. Una función no cambia un nombre de fuera

**Esperas:** que una función `sumar` pueda aumentar el `total` escrito encima
de ella.

```rythme norun
total = 10

fn sumar(n)
  total += n
end

sumar(5)
print(total)
```

```text
error[E011]: `total` está definido fuera de esta función, que no puede cambiarlo
 --> main.ry:4:3
  |
4 |   total += n
  |   ^^^^^ cambiado aquí
  |
1 | total = 10
  | ----- definida aquí
  |
  = ayuda: una función no puede cambiar el `total` de fuera: haz que el valor nuevo sea la última línea de `sumar`, y guárdalo donde la llamas:
        total = sumar(...)
  = más sobre este error: `rythme explain E011`
```

**Por qué:** un nombre es una etiqueta pegada en un
[valor](../debuter/glossaire.md#valor). Puedes moverla cuando quieras:
`total = total + 5` y `total += 5` funcionan muy bien.

```text
 total ──► [ 10 ]     luego total += 5     total ──► [ 15 ]
```

Pero una función trabaja en su rincón: recibe valores y devuelve uno. No toca
las etiquetas de los demás. Así, una llamada nunca cambia nada a escondidas.

**La corrección:** la función **devuelve** el nuevo total, y el código que la
llama lo guarda.

```rythme
fn sumar(total n) = total + n

total = 10
total = sumar(total 5)
print(total)
```

```sortie
15
```

Prueba: añade la línea `total += 1` antes del `print`. Obtienes 16.

### 2. push y put no cambian nada

**Esperas:** que `push(compras "huevos")` añada los huevos a la lista.

```rythme
compras = ["pan" "leche"]
push(compras "huevos")
print(compras)
```

```sortie
["pan" "leche"]
```

¡Los huevos han desaparecido! Y eso que Rythme te había avisado, con una
advertencia:

```text
advertencia[W008]: el resultado de `push` se pierde
 --> main.ry:2:1
  |
2 | push(compras "huevos")
  | ^^^^^^^^^^^^^^^^^^^^^^ este valor se pierde
  |
  = ayuda: `push(list x)` da un valor nuevo, y no cambia nada: `compras` se queda como está.
      Para cambiar `compras`, dale el valor nuevo:
        compras = push(compras "huevos")
```

**Por qué:** una función nunca modifica lo que recibe. `push` fabrica una lista **nueva**.
Como nadie le da un nombre, se pierde. Lo mismo pasa con `put` en un
[diccionario](../debuter/glossaire.md#diccionario).

**La corrección:** da la lista nueva al nombre.

```rythme
compras = ["pan" "leche"]
compras = push(compras "huevos")
print(compras)
```

```sortie
["pan" "leche" "huevos"]
```

Es como una fotocopia de la lista de la compra: escribes en la copia, y luego
pegas la etiqueta `compras` en la copia.

**También esperas (en Python):** `copia = notas` da dos nombres a la misma lista, así que
cambiar una cambia la otra. En Rythme, no:

```rythme
notas = [12 15 9]
copia = notas
notas[0] = 20
print(notas copia)

ada = {nombre: "Ada" edad: 36}
antes = ada
ada.edad = 37
print(ada antes)
```

```sortie
[20 15 9] [12 15 9]
{nombre: "Ada" edad: 37} {nombre: "Ada" edad: 36}
```

`notas[0] = 20` da una lista nueva al **nombre** `notas`. `copia` conserva la antigua. Lo
mismo pasa con un campo de un [registro](../debuter/glossaire.md#registro).

El nombre de un bucle `for` también es un nombre aparte:

```rythme norun
alumnos = [{nombre: "Ada" nota: 12} {nombre: "Bob" nota: 9}]
for a in alumnos do a.nota += 1
print(alumnos)
```

```text
advertencia[W001]: el nuevo valor de `a` se pierde en la vuelta siguiente del bucle
 --> main.ry:2:21
  |
2 | for a in alumnos do a.nota += 1
  |                     ^
  |
  = ayuda: `a` es un nombre aparte; para cambiar `alumnos`, escribe:
        for [i a] in enumerate(alumnos) do alumnos[i].nota += 1
```

El programa sigue mostrando las notas antiguas.

**La corrección:** cambia la lista, con la posición del elemento.

```rythme
alumnos = [{nombre: "Ada" nota: 12} {nombre: "Bob" nota: 9}]
for [i a] in enumerate(alumnos) do alumnos[i].nota += 1
print(alumnos)
```

```sortie
[{nombre: "Ada" nota: 13} {nombre: "Bob" nota: 10}]
```

> **Recuerda:** `=` da un valor nuevo a **un** nombre, incluso cuando solo cambia una parte
> (`notas[0] = 20`, `ada.edad = 37`). Los demás nombres no cambian.

### 3. Un bucle necesita do, y break necesita un bucle

**Esperas (en Python):** que dos puntos abran el
[bucle](../debuter/glossaire.md#bucle).

```rythme norun
for x in [1 2 3]:
  print(x)
```

```text
error[E001]: se esperaba `do`, pero se encontró `:`
 --> main.ry:1:17
  |
1 | for x in [1 2 3]:
  |                 ^ se esperaba `do` aquí
  |
  = ayuda: el cuerpo de un bucle empieza con `do` y termina con `end`, no con `:` ni con llaves
  = ayuda: un bucle `for` se escribe:
        for x in lista do
          print(x)
        end
  = más sobre este error: `rythme explain E001`
```

**Por qué:** en Rythme, el cuerpo de un bucle va de `do` a `end`. Es así para
`for` y para `while`.

**La corrección:**

```rythme
for x in [1 2 3] do
  print("elemento {x}")
end

n = 3

while n > 0 do
  print("otra vez {n}")
  n -= 1
end
```

```sortie
elemento 1
elemento 2
elemento 3
otra vez 3
otra vez 2
otra vez 1
```

> **Atención:** sin la línea `n -= 1`, la condición `n > 0` seguiría siendo
> verdadera y el bucle no terminaría nunca. Si te pasa, `Ctrl+C` detiene el
> programa.

**También esperas:** `break` detiene `each`, como un bucle.

```rythme norun
each(["Ada" "Bob" "Eva"] fn(nombre)
  if nombre == "Bob" then break
  print(nombre)
end)
```

```text
error[E016]: `break` solo se puede usar en un bucle
 --> main.ry:2:27
  |
2 |   if nombre == "Bob" then break
  |                           ^^^^^ ningún bucle alrededor
  |
  = ayuda: una función dada a `each` o a `map` no puede pararlo: usa un bucle, del que `break` sale:
        for x in xs do
          if x > 3 then break
          print(x)
        end
  = más sobre este error: `rythme explain E016`
```

**Por qué:** `each` llama a una [función](../debuter/glossaire.md#funcion) para cada
elemento. En esa función, no hay ningún bucle del que salir.

**La corrección:** un bucle de verdad. `break` sale de él, y `continue` pasa a la vuelta
siguiente.

```rythme
for nombre in ["Ada" "Bob" "Eva"] do
  if nombre == "Bob" then break
  print(nombre)
end
```

```sortie
Ada
```

Por último, para **calcular** una lista nueva no hace falta un bucle: `map` es
más corto.

```rythme
dobles = [1 2 3] |> map(fn(x) = x * 2)
print(dobles)
```

```sortie
[2 4 6]
```

Esto es lo que hace `map`, elemento por elemento:

| Paso | x | x * 2 | Lista fabricada |
|------|---|-------|-----------------|
| 1 | 1 | 2 | `[2]` |
| 2 | 2 | 4 | `[2 4]` |
| 3 | 3 | 6 | `[2 4 6]` |

Todo se explica en [los bucles](boucles.md).

Prueba: reemplaza `x * 2` por `x * x`. Obtienes `[1 4 9]`.

### 4. No hay null

**Esperas:** `null` (o `nil`, `None` en Python) para decir «ningún
valor».

```rythme norun
respuesta = null
```

```text
error[E001]: `null` no se usa en Rythme
 --> main.ry:1:13
  |
1 | respuesta = null
  |             ^^^^ viene de otro lenguaje
  |
  = ayuda: Rythme no tiene null: usa `None` para «ningún valor» y `Some(x)` para un valor
  = más sobre este error: `rythme explain E001`
```

**Por qué:** un [null](../debuter/glossaire.md#null) olvidado es la causa
de muchos fallos. Rythme guarda más bien el valor en una caja, una
[opción](../debuter/glossaire.md#option): `Some(valor)` cuando hay algo,
`None` cuando la caja está vacía.

```rythme
print(first(["a" "b"]) first([]))
```

```sortie
Some("a") None
```

No se calcula directamente con la caja: `first([]) + 1` es un error. Se
abre con `unwrap_or`, dando un valor de reserva:

```rythme
vacia = first([]) |> unwrap_or(0)
llena = first([5 6]) |> unwrap_or(0)
print(vacia + 1 llena + 1)
```

```sortie
1 6
```

Las opciones se explican en detalle en [gestionar los errores](erreurs.md).

> **Recuerda:** nada de `:` para abrir un bucle, nada de `null`. Rythme te dice qué
> escribir en su lugar, en la línea `ayuda:`.

## Las trampas de los números y los textos

### 5. La división / siempre da un número decimal

**Esperas:** que `6 / 3` valga `2`.

```rythme
print(6 / 3 7 / 2 7 // 2)
```

```sortie
2.0 3.5 3
```

**Por qué:** `/` da **siempre** un número decimal, un
[flotante](../debuter/glossaire.md#flotante) (`Float`), incluso cuando la
división es exacta. Para un [entero](../debuter/glossaire.md#entero)
(`Int`), usa la división entera `//`.

La trampa aparece cuando usas el resultado como posición:

```rythme norun
notas = [12 15 9 18]
medio = len(notas) / 2
print(notas[medio])
```

```text
error[E005]: un índice debe ser un número entero (Int), pero recibió un valor de tipo Float
 --> main.ry:3:13
  |
3 | print(notas[medio])
  |             ^^^^^
  |
  = ayuda: `/` siempre da un Float: para un número entero, divide con `//`, como `(a + b) // 2`, o corta los decimales: `int(medio)`
  = más sobre este error: `rythme explain E005`
```

**La corrección:** `//` da un entero.

```rythme
notas = [12 15 9 18]
medio = len(notas) // 2
print(medio notas[medio])
```

```sortie
2 9
```

Prueba: muestra `type_of(4 / 2)` y luego `type_of(4 // 2)`. Lees `Float` y
luego `Int`.

### 6. 0.1 + 0.2 no vale exactamente 0.3

**Esperas:** que `0.1 + 0.2 == 0.3` valga `true`.

```rythme
print(0.1 + 0.2 0.1 + 0.2 == 0.3)
```

```sortie
0.30000000000000004 false
```

**Por qué:** el ordenador guarda los números decimales en binario, con un
número limitado de cifras. Algunos números, como 0.1, no salen exactos,
igual que 1/3, que se escribe 0.3333... en decimal. No es cosa de Rythme:
Python, JavaScript y Ruby hacen lo mismo.

**La corrección:** redondea antes de comparar, o cuenta con enteros
(céntimos en lugar de euros).

```rythme
print(round(0.1 + 0.2 2) == 0.3 10 + 20 == 30)
```

```sortie
true true
```

### 7. Con un texto, + pega en lugar de sumar

**Esperas:** que `"3" + 4` dé `7`.

```rythme
print("3" + 4)
print("edad: " + 36)
```

```sortie
34
edad: 36
```

**Por qué:** entre un texto y un número, `+` **pega** los dos y da un texto. Es
práctico para mostrar `edad: 36`. Pero `"3"`, entre comillas, es un texto, no
el número 3. Y `input` siempre da un texto, aunque escribas cifras.

La misma trampa, menos visible: `+` avanza de izquierda a derecha.

```rythme
a = 2
b = 3
print("Total: " + a + b)
print("Total: {a + b}")
```

```sortie
Total: 23
Total: 5
```

La primera línea pega `2`, y luego `3`. La segunda calcula `a + b` entre las
llaves, y luego inserta el resultado.

Solo `+` acepta esta mezcla. Los demás cálculos se rechazan:

```rythme norun
precio = "12"
print(precio - 2)
```

```text
error[E005]: no se puede usar `-` con Text y Int
 --> main.ry:2:14
  |
2 | print(precio - 2)
  |              ^ Text - Int 2
  |
  = ayuda: convierte antes el texto en número, con `int(t)` o `float(t)`
  = más sobre este error: `rythme explain E005`
```

Y un texto nunca es igual a un número:

```rythme
print("1" == 1 1 == 1.0)
```

```sortie
false true
```

**La corrección:** convierte antes el texto en número con `int`.

```rythme
precio = "12"
print(int(precio) - 2 int("3") + 4)
```

```sortie
10 7
```

Si puede que el texto no sea un número, `int` podría detener el programa. Usa
entonces `parse_int`. Da una caja `Ok(42)`, no `42`: ábrela con `unwrap_or`.

```rythme
print(parse_int("42") parse_int("hola"))
n = parse_int("42") |> unwrap_or(0)
print(n + 1)
```

```sortie
Ok(42) Err("\"hola\" no es un número entero")
43
```

> **Recuerda:** para mostrar un valor en un texto, escribe `"{x}"`. Para
> calcular con un texto, conviértelo antes en número: `int` o `parse_int`.

## Las trampas de la escritura

### 8. Un if que da un valor necesita un else

**Esperas:** que, sin `else`, `signo` reciba «nada» cuando la condición es
falsa.

```rythme norun
x = 5
signo = if x > 0 then "positivo"
print(signo)
```

```text
error[E019]: este `if` no tiene `else`
 --> main.ry:2:9
  |
2 | signo = if x > 0 then "positivo"
  |         ^^ su valor se usa: necesita los dos casos
  |
3 | print(signo)
  | ----- se esperaba `else` aquí
  |
  = ayuda: para dar un valor, `if` necesita los dos casos:
        if edad >= 18 then "adulto" else "menor"
  = más sobre este error: `rythme explain E019`
```

**Por qué:** aquí, `if` da un valor, como un cálculo. Necesita un valor en los
dos casos.

**La corrección:** añade `else`.

```rythme
x = 5
signo = if x > 0 then "positivo" else "negativo o cero"
print(signo)
```

```sortie
positivo
```

Cuando `if` **hace** algo, sin dar un valor, el `else` no es obligatorio:

```rythme
x = 5
if x > 0 then print("x es positivo")
if x > 100 then print("x es muy grande")
```

```sortie
x es positivo
```

Otra sorpresa: la [condición](../debuter/glossaire.md#condicion) debe ser
`true` o `false`. Una lista vacía o el número 0 no significan
«falso»:

```rythme norun
cesta = []
print(if cesta then "llena" else "vacía")
```

```text
error[E005]: una condición debe ser `true` o `false`, pero esto es un valor de tipo List
 --> main.ry:2:10
  |
2 | print(if cesta then "llena" else "vacía")
  |          ^^^^^ no es un Bool
  |
  = ayuda: para comprobar si está vacío, usa `is_empty(x)` o `not is_empty(x)`
  = más sobre este error: `rythme explain E005`
```

Escribe la pregunta completa: `if is_empty(cesta) then "vacía" else "llena"`.

### 9. Es end lo que cierra un bloque, no la sangría

**Esperas (en Python):** que volver a la izquierda baste para terminar la
función.

```rythme norun
fn doble(x)
  x * 2
print(doble(4))
```

```text
error[E020]: falta `end` para cerrar este `fn`
 --> main.ry:1:1
  |
1 | fn doble(x)
  | ^^ este `fn` nunca se cierra
  |
  = ayuda: añade `end` en su propia línea, después de la línea 2
  = más sobre este error: `rythme explain E020`
```

**Por qué:** en Rythme, la [sangría](../debuter/glossaire.md#indentacion)
(los espacios al principio de las líneas) solo sirve para leer. Es la
palabra `end` la que cierra un [bloque](../debuter/glossaire.md#bloque).

**La corrección:**

```rythme
fn doble(x)
  x * 2
end

print(doble(4))
```

```sortie
8
```

```text
fn doble(x)       ◄── abre el bloque
  x * 2           ◄── el contenido (dos espacios: para tus ojos)
end               ◄── cierra el bloque
```

Lo mismo pasa con un `if`, un `for`, un `while` o un `match` escritos en
varias líneas. En una sola línea no hay `end`: `fn doble(x) = x * 2`,
`for x in [1 2] do print(x)`.

> **Consejo:** `rythme fmt main.ry` pone los espacios en su sitio por
> ti.

### 10. Los acentos y las mayúsculas cuentan

**Esperas:** que `canción` y `cancion` sean lo mismo.

```rythme norun
canción = "Hola"
print(cancion)
```

```text
error[E003]: nombre desconocido `cancion`
 --> main.ry:2:7
  |
2 | print(cancion)
  |       ^^^^^^^ no definido
  |
  = ayuda: ¿quisiste decir `canción`?
  = más sobre este error: `rythme explain E003`
```

**Por qué:** los acentos están permitidos en los nombres. Pero `ó` y `o` son
dos letras distintas, así que `canción` y `cancion` son dos nombres.

**La corrección:** elige una forma de escribir y mantenla en todas partes.
Mucha gente escribe sus nombres sin acentos, para no dudar.

Una mayúscula al principio de un nombre causa otro problema:

```rythme norun
Total = 3
```

```text
error[E003]: `Total` no puede ser el nombre de un valor: empieza por mayúscula
 --> main.ry:1:1
  |
1 | Total = 3
  | ^^^^^ una mayúscula
  |
  = ayuda: el nombre de un valor empieza por minúscula: `total = 3` (las mayúsculas son para los tipos y sus casos)
  = más sobre este error: `rythme explain E003`
```

Un nombre que empieza por mayúscula está reservado a los tipos y a sus
variantes (consulta [tus propios tipos](types.md)). Escribe `total = 3`.

### 11. Las posiciones se cuentan desde 0

**Esperas:** que el primer elemento esté en la posición 1.

```rythme
notas = [12 15 9]
print(notas[0] notas[2] notas[-1])
```

```sortie
12 9 9
```

```text
 posición:    0    1    2
 notas:     [ 12   15   9 ]
                       -1  (el último, contando desde el final)
```

Así que el último elemento de una lista de 3 está en la posición 2, no en
la 3:

```rythme norun
frutas = ["manzana" "pera" "kiwi"]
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

**La corrección:** `frutas[-1]` para el último, o `get(frutas 3)`, que da
`None` en lugar de detenerse.

### 12. El lugar del signo - cuenta

**Esperas:** que `precio -descuento` sea una resta.

```rythme
precio = 10
descuento = 3
print(precio -descuento)
```

```sortie
10 -3
```

**Por qué:** en una llamada o una lista, el espacio **separa** los valores.
Rythme lee aquí dos valores: `precio`, y luego `-descuento` («menos
descuento»). No dice nada, porque las dos formas de escribir están permitidas.

**La corrección:** pon un espacio a los **dos** lados del `-`.

```rythme
precio = 10
descuento = 3
print(precio - descuento)
print([precio - 1 precio -1])
```

```sortie
7
[9 10 -1]
```

Por la misma razón, una llamada se escribe sin espacio antes del paréntesis:
`doble(4)`, y no `doble (4)`.

Otra sorpresa: una línea que **empieza** por `-` es una nueva línea de código.
No continúa la de arriba.

```rythme norun
precio = 10
descuento = 3
total = precio
  - descuento
print(total)
```

```text
error[E024]: esta línea calcula un valor pero no hace nada con él
 --> main.ry:4:3
  |
4 |   - descuento
  |   ^^^^^^^^^^^ este valor se pierde
  |
  = ayuda: una línea que empieza por `-` es una instrucción nueva. Para continuar la línea de arriba,
      termina mejor esa línea con `-`:
        total = precio -
          descuento
  = más sobre este error: `rythme explain E024`
```

Deja el operador al final de la primera línea:

```rythme
precio = 10
descuento = 3

total = precio -
  descuento

print(total)
```

```sortie
7
```

## Errores frecuentes

Toda la página habla de errores; aquí van tres costumbres más que vienen de
otros lenguajes.

### Comillas simples alrededor de un texto

```rythme norun
nombre = 'Ada'
```

```text
error[E018]: carácter inesperado `'`
 --> main.ry:1:10
  |
1 | nombre = 'Ada'
  |          ^
  |
  = ayuda: los textos van entre comillas dobles: "hola"
  = más sobre este error: `rythme explain E018`
```

Un texto se escribe siempre entre comillas dobles rectas: `nombre = "Ada"`.

### Escribir x++

```rythme norun
contador = 0
contador++
print(contador)
```

```text
error[E018]: `++` no es un operador en Rythme
 --> main.ry:2:9
  |
2 | contador++
  |         ^^
  |
  = ayuda: para sumar uno, escribe `x += 1`;
      para juntar dos listas o dos textos, usa `+`: `[1] + [2]`
  = más sobre este error: `rythme explain E018`
```

Para sumar 1, escribe `contador += 1`. Del mismo modo, `-=`, `*=` y `/=`
restan, multiplican y dividen.

### Comparar con = en lugar de ==

```rythme norun
x = 3
print(if x = 3 then "tres" else "otro")
```

```text
error[E001]: se esperaba `then`, pero se encontró `=`
 --> main.ry:2:12
  |
2 | print(if x = 3 then "tres" else "otro")
  |            ^ se esperaba `then` aquí
  |
  = ayuda: un `if` se escribe: `if condición then valor else otro_valor`
  = ayuda: Rythme no tiene argumentos con nombre (`nombre=valor`): da los valores en orden, como `round(x 2)` (`rythme help NOMBRE` muestra el orden)
  = más sobre este error: `rythme explain E001`
```

`=` da un nombre, `==` compara: `if x == 3 then ...`.

## Ponte a prueba

**Pregunta 1:** este programa muestra `[1 2]`. ¿Por qué no está el 3, y
cómo conservarlo?

```rythme
xs = [1 2]
push(xs 3)
print(xs)
```

> **Respuesta**
>
> `push` no cambia `xs`: fabrica una lista nueva, que aquí se pierde porque
> ningún nombre la guarda. Escribe `xs = push(xs 3)`.

**Pregunta 2:** ¿cuánto valen `9 / 3` y `9 // 3`?

> **Respuesta**
>
> `3.0` y `3`. `/` siempre da un número decimal; `//` da un entero.

**Pregunta 3:** ¿qué da `"2" + 3`? ¿Y cómo obtener 5?

> **Respuesta**
>
> `"2" + 3` da el texto `23`: con un texto, `+` pega. Para obtener 5,
> convierte antes el texto en número: `int("2") + 3`.

## En resumen

- Un nombre puede cambiar (`total += 1`), pero una función no cambia un nombre
  de fuera: devuelve el valor nuevo.
- `push` y `put` no modifican nada: devuelve su resultado al nombre. `xs[0] = 9` y
  `r.campo = v` dan un valor nuevo a un solo nombre, los demás no cambian.
- Un bucle va de `do` a `end`, y `break` sale de él; en una función dada a `each`, no hay
  ningún bucle del que salir.
- Nada de `null`: `Some(x)` y `None`.
- `/` da un número decimal, `//` un entero; redondea antes de comparar
  números decimales.
- Con un texto, `+` pega: `"{x}"` para mostrar, `int` o `parse_int` antes de
  calcular.
- Un `if` que da un valor tiene un `else`, y es `end` lo que cierra un bloque.
- Un espacio separa los valores: escribe `a - b`, y `f(x)` sin espacio.
- Los nombres distinguen acentos y mayúsculas, y las posiciones empiezan
  en 0.

Siguiente: [ejercicios para empezar bien](exercices-faciles.md)
