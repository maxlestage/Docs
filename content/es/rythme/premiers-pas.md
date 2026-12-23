# Primeros pasos

Esta página presenta las bases de Rythme: dar un nombre a un valor, cambiar el valor de un nombre, los tipos de valores, los cálculos, los textos, cómo mostrar resultados y los comentarios.

> **Objetivos:**
>
> - sabrás dar un nombre a un valor y luego dar a ese nombre un valor nuevo;
> - sabrás reconocer los tipos de valores simples: `Int`, `Float`, `Text`, `Bool`;
> - sabrás calcular con `+`, `-`, `*`, `/`, `//`, `%` y `**`;
> - sabrás insertar un valor en un texto y mostrarlo;
> - sabrás escribir un comentario.

## Dar un nombre a un valor

Un [valor](../debuter/glossaire.md#valor) es un dato: un número, un
texto... Para encontrarlo más tarde, le damos un **nombre**. Se escribe el
nombre, `=` y luego el valor:

```rythme
nombre = "Ada"
nacimiento = 1815
print(nombre nacimiento)
```

```sortie
Ada 1815
```

Línea por línea:

- `nombre = "Ada"` guarda el texto `"Ada"` bajo el nombre `nombre`;
- `nacimiento = 1815` hace lo mismo con el número 1815;
- `print(nombre nacimiento)` encuentra los dos valores gracias a sus
  nombres y luego los muestra.

Imagina una etiqueta pegada en una caja: `nombre` es la etiqueta, `"Ada"` es
lo que hay dentro de la caja. En otros lenguajes, a esto se le llama
[variable](../debuter/glossaire.md#variable).

`print` muestra sus valores separados por un espacio y luego pasa a la línea
siguiente.

## Dar un valor nuevo a un nombre

Una puntuación sube, un total crece, una cuenta atrás baja: un programa
necesita a menudo cambiar el valor de un nombre. Escribe otra vez el nombre,
`=` y luego el valor nuevo:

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

Línea por línea:

- `total = 10`: el nombre `total` designa 10, y `print` lo muestra;
- `total = total + 5`: Rythme calcula primero lo que hay a la derecha del `=`,
  con el valor antiguo: 10 + 5. Luego da el resultado, 15, al nombre `total`;
- el último `print` muestra el valor nuevo, 15.

La etiqueta `total` se ha despegado de la primera caja y se ha pegado en otra.
Por eso el signo `=` no quiere decir «es igual a», como en matemáticas: quiere
decir «recibe el valor».

Cambiar así un nombre es tan habitual que existe una forma corta:

```rythme
puntos = 10
puntos += 5
puntos -= 3
puntos *= 2
print(puntos)
```

```sortie
24
```

Línea por línea:

- `puntos += 5` es la forma corta de `puntos = puntos + 5`: `puntos` vale 15;
- `puntos -= 3` quita 3: `puntos` vale 12;
- `puntos *= 2` multiplica por 2: `puntos` vale 24. También existe `/=`, que
  divide.

**Te toca:** da el nombre `manzanas` al valor 4, suma 3 a `manzanas` y luego
muestra `manzanas`.

> **Solución**
>
> ```rythme
> manzanas = 4
> manzanas += 3
> print(manzanas)
> ```
>
> ```sortie
> 7
> ```

### Cambia el nombre, no el valor

La etiqueta puede pasar a otra caja, pero lo que hay **dentro** de una caja no
cambia nunca. Se dice que un valor es
[inmutable](../debuter/glossaire.md#inmutable). Por ejemplo, la función
`upper` pasa un texto a mayúsculas. No toca el texto de partida: da uno nuevo.

```rythme
nombre = "ada"
print(upper(nombre))
print(nombre)
nombre = upper(nombre)
print(nombre)
```

```sortie
ADA
ada
ADA
```

Línea por línea:

- `print(upper(nombre))` muestra el texto nuevo, `ADA`;
- `print(nombre)` sigue mostrando `ada`: el nombre `nombre` no ha cambiado;
- `nombre = upper(nombre)` da el texto nuevo al nombre `nombre`: esta vez sí ha
  cambiado, y `print` muestra `ADA`.

> **Recuerda:** para guardar un resultado, dale un nombre, con `=`. Puede ser
> un nombre nuevo o un nombre que ya existe.

## Los tipos de valores

No se hace lo mismo con todos los valores: sumas dos números, pasas un texto
a mayúsculas, pero un número en mayúsculas no tiene sentido. Conocer el tipo
de un valor es saber qué puedes hacer con él.

Cada valor pertenece a una clase: su [tipo](../debuter/glossaire.md#tipo). Estos son
los cuatro más simples:

| Tipo | Ejemplos | Para qué |
|------|----------|----------|
| `Int` | `42`, `-7`, `1_000_000` | los números [enteros](../debuter/glossaire.md#entero) |
| `Float` | `3.14`, `2.0` | los números con decimales, o [de coma flotante](../debuter/glossaire.md#flotante) |
| `Text` | `"hola"` | los textos, o [cadenas de caracteres](../debuter/glossaire.md#cadena-de-caracteres) |
| `Bool` | `true`, `false` | verdadero o falso, los [booleanos](../debuter/glossaire.md#booleano) |

El `_` en `1_000_000` solo sirve para leer más fácilmente. Un número con
decimales se escribe con un **punto**: `3.14`, no `3,14`.

`type_of` da el tipo de un valor:

```rythme
print(type_of(42) type_of(3.14) type_of("hola") type_of(true))
```

```sortie
Int Float Text Bool
```

Un `Float` siempre se muestra con un punto, incluso cuando es redondo:
`2.0`. Así nunca se confunde con el `Int` `2`.

## Calcular

Un programa sirve muy a menudo para calcular: el total de la compra, una
media, un reparto. Como en una calculadora, escribes el cálculo y Rythme da
el resultado.

Estos son los **operadores** de cálculo:

| Operador | Significa | Ejemplo | Resultado |
|----------|-----------|---------|-----------|
| `+` | más | `7 + 2` | `9` |
| `-` | menos | `7 - 2` | `5` |
| `*` | por | `7 * 2` | `14` |
| `/` | dividido entre | `7 / 2` | `3.5` |
| `//` | división entera | `7 // 2` | `3` |
| `%` | resto de la división | `7 % 2` | `1` |
| `**` | potencia | `7 ** 2` | `49` |

```rythme
print(2 + 3 * 4 (2 + 3) * 4)
print(7 / 2 6 / 3 7 // 2 7 % 3 2 ** 10)
```

```sortie
14 20
3.5 2.0 3 1 1024
```

Algunas reglas que conviene conocer:

- `*`, `/`, `//` y `%` van antes que `+` y `-`, como en la escuela. Los
  paréntesis cambian el orden.
- `/` da **siempre** un `Float`, incluso cuando la división es exacta:
  `6 / 3` vale `2.0`.
- `//` da la **división entera**: ¿cuántas veces cabe 2 en 7? 3 veces. `%`
  da lo que sobra: 7 = 3 × 2 + **1**.
- `%` sirve a menudo para saber si un número es par: `n % 2 == 0`.

Piensa en caramelos: 7 caramelos para 2 niños, cada uno recibe `7 // 2`,
o sea 3, y sobra `7 % 2`, o sea 1.

Los números enteros no tienen límite de tamaño:

```rythme
print(2 ** 100)
```

```sortie
1267650600228229401496703205376
```

Para redondear o convertir un número:

```rythme
print(round(3.7) round(3.14159 2) int(3.9) float(2))
```

```sortie
4 3.14 3 2.0
```

`round(x)` redondea al entero más cercano, `round(x 2)` conserva dos
decimales, `int` corta los decimales, `float` da un número con decimales.

**Te toca:** se reparten 17 caramelos entre 5 amigos. Escribe un programa
que muestre cuántos recibe cada uno y luego cuántos sobran.

> **Solución**
>
> ```rythme
> caramelos = 17
> amigos = 5
> print(caramelos // amigos caramelos % amigos)
> ```
>
> ```sortie
> 3 2
> ```

## Los textos y la inserción

Un programa suele hablar con la persona que lo usa: «Hola, Ada», «Total: 15
euros». Por eso tiene que fabricar frases que contienen valores, un poco como
un formulario con huecos que se rellenan.

Un texto se escribe entre comillas rectas `"`. Para poner un valor dentro de
un texto, escríbelo entre llaves `{...}`: es la **inserción**.

```rythme
nombre = "Ada"
edad = 36
print("{nombre} tiene {edad} años.")
print("Dentro de diez años: {edad + 10} años.")
```

```sortie
Ada tiene 36 años.
Dentro de diez años: 46 años.
```

Línea por línea:

- `nombre` designa `"Ada"` y `edad` designa 36;
- en `"{nombre} tiene {edad} años."`, Rythme sustituye `{nombre}` por Ada y
  `{edad}` por 36, y luego muestra la frase;
- en la última línea, primero calcula `edad + 10`, o sea 46, y luego lo
  inserta en el texto.

Así que entre las llaves se puede escribir un cálculo, no solo un nombre.

`+` une dos textos uno detrás de otro. También pega un número a un texto:

```rythme
edad = 36
print("Ho" + "la")
print("edad: " + edad)
```

```sortie
Hola
edad: 36
```

Para una frase entera, las llaves se leen mejor:
`"{nombre} tiene {edad} años."`.

> **Atención:** solo `+` acepta un texto y un número. `"3" * 2` es un error,
> porque `"3"`, con sus comillas, es un texto (ver
> [los errores frecuentes](#errores-frecuentes)).

Algunas funciones útiles para los textos (la página
[trabajar con texto](texte.md) muestra muchas más):

```rythme
print(upper("hola") len("café") trim("  ok  ") split("a,b,c" ","))
```

```sortie
HOLA 4 ok ["a" "b" "c"]
```

`upper` pasa a mayúsculas, `len` cuenta los caracteres, `trim` quita los
espacios de alrededor, `split` corta en trozos.

**Te toca:** da el nombre `cruasanes` a 3 y el nombre `precio_unidad` a 2.
Con la inserción, muestra la frase `3 cruasanes cuestan 6 euros.`

> **Solución**
>
> ```rythme
> cruasanes = 3
> precio_unidad = 2
> print("{cruasanes} cruasanes cuestan {cruasanes * precio_unidad} euros.")
> ```
>
> ```sortie
> 3 cruasanes cuestan 6 euros.
> ```

## Mostrar con print

Mostrar es tu única forma de ver lo que hace un programa: sin `print`,
calcula en silencio y no ves nada.

Los paréntesis son obligatorios: `print(...)`. Entre ellos puedes dar uno o
varios valores:

```rythme
print("un solo valor")
print("dos valores:" 1 + 1)
print("tres valores:" 10 20)
```

```sortie
un solo valor
dos valores: 2
tres valores: 10 20
```

Línea por línea:

- la primera línea da un valor a `print`: un texto;
- la segunda le da dos: un texto y el cálculo `1 + 1`. Rythme calcula 2 y
  luego muestra los dos;
- la última le da tres: un texto y dos números.

Basta un espacio para separar los valores, y también se muestran separados por
un espacio. (Puedes escribir una coma entre ellos, pero no sirve para nada.)

> **Atención:** pon un espacio **a cada lado** del signo menos.
> `print(10 - 4)` muestra `6`. Pero `print(10 -4)` muestra `10 -4`: Rythme ve
> ahí dos valores, 10 y -4.

## Los comentarios

`#` empieza un **comentario**, hasta el final de la línea. Rythme lo
ignora: es una nota para las personas, incluido tú dentro de tres meses.

```rythme
# Un comentario normal.
precio = 12  # un comentario después del código
print(precio * 2)
```

```sortie
24
```

Línea por línea:

- la primera línea es solo un comentario: Rythme se la salta;
- `precio = 12` se ejecuta, y el comentario que lo sigue se ignora;
- `print(precio * 2)` calcula 12 × 2 y muestra 24.

También verás `##`, dos almohadillas: es un comentario que describe la
función escrita justo debajo (ver
[documentar con rythme doc](projet.md)).

## Acentos en los nombres

> **Nota:** esta parte puede esperar. Léela cuando las bases estén firmes.

Un nombre bien elegido hace que un programa sea fácil de releer. Aun así,
debe seguir algunas reglas.

Un nombre empieza por una letra o `_`, y luego contiene letras, cifras y
`_`. Los acentos están permitidos:

```rythme
canción = "Bésame mucho"
año = 1940
print("{canción} es de {año}.")
```

```sortie
Bésame mucho es de 1940.
```

Las mayúsculas y las minúsculas cuentan: `edad` y `Edad` son dos nombres
distintos. Un nombre que empieza por mayúscula está reservado a los tipos y
a sus variantes (ver [tus propios tipos](types.md)).

## Errores frecuentes

### Sumar a un nombre que todavía no tiene valor

```rythme norun
puntos += 10
print(puntos)
```

```text
error[E003]: `puntos` todavía no tiene valor
 --> main.ry:1:1
  |
1 | puntos += 10
  | ^^^^^^ usado aquí
  |
  = ayuda: dale un primer valor antes de esta línea, por ejemplo:
        puntos = 0
  = más sobre este error: `rythme explain E003`
```

`puntos += 10` quiere decir `puntos = puntos + 10`: hace falta, pues, un valor
de partida. Escribe antes `puntos = 0`. El error se encuentra incluso antes de
ejecutar el programa.

### Confundir mayúsculas y minúsculas

```rythme norun
nombre = "Ada"
print(Nombre)
```

```text
error[E003]: nombre desconocido `Nombre`
 --> main.ry:2:7
  |
2 | print(Nombre)
  |       ^^^^^^ no definido
  |
  = ayuda: ¿quisiste decir `nombre`? (las mayúsculas y las minúsculas son distintas)
  = más sobre este error: `rythme explain E003`
```

Para Rythme, `nombre` y `Nombre` son dos nombres distintos. Escribe un nombre
siempre de la misma manera: `print(nombre)`.

### Calcular con un número entre comillas

```rythme norun
precio = "12"
print(precio * 2)
```

```text
error[E005]: no se puede usar `*` con Text y Int
 --> main.ry:2:14
  |
2 | print(precio * 2)
  |              ^ Text * Int 2
  |
  = ayuda: convierte antes el texto en número, con `int(t)` o `float(t)`
  = ayuda: para repetir un texto o una lista, usa `repeat(x n)`
  = más sobre este error: `rythme explain E005`
```

Con comillas, `"12"` es un texto, no un número. Quítalas: `precio = 12`.

### Escribir let o var delante de un nombre

```rythme norun
let edad = 36
print(edad)
```

```text
error[E001]: `let` no se usa en Rythme
 --> main.ry:1:1
  |
1 | let edad = 36
  | ^^^ viene de otro lenguaje
  |
  = ayuda: escribe simplemente `nombre = valor`: no hace falta ninguna palabra clave, y `nombre = otro` lo cambia más tarde
  = más sobre este error: `rythme explain E001`
```

No hace falta ninguna palabra: `edad = 36`.

## Ponte a prueba

**Pregunta 1:** ¿cuánto valen `9 / 2`, `9 // 2` y `9 % 2`?

> **Respuesta**
>
> `4.5`, `4` y `1`. `/` da siempre un número con decimales, `//` la
> división entera, `%` el resto.

**Pregunta 2:** ¿qué muestra este programa?

```rythme
precio = 5
cantidad = 3
print("Total: {precio * cantidad} euros")
```

> **Respuesta**
>
> `Total: 15 euros`. Se hace el cálculo entre llaves y luego se inserta en
> el texto.

**Pregunta 3:** tienes `puntos = 10` y quieres 5 puntos más. ¿Qué hay que
escribir?

> **Respuesta**
>
> `puntos = puntos + 5`, o su forma corta `puntos += 5`. El nombre `puntos`
> designa entonces 15. Escribir solo `puntos + 5` es un error (E024): la
> línea calcula 15 pero no hace nada con él, y Rythme no ejecuta el programa.

## En resumen

- `nombre = valor` da un nombre a un valor. Más tarde, `nombre = otro_valor` le
  da uno nuevo; `nombre += 1` es la forma corta de `nombre = nombre + 1`.
- Un valor, en cambio, no cambia nunca: una función como `upper` da uno nuevo.
- Los tipos de valores simples son `Int`, `Float`, `Text` y `Bool`;
  `type_of` da el tipo de un valor.
- `/` da siempre un número con decimales, `//` la división entera, `%` el
  resto, `**` la potencia.
- `"Hola {nombre}"` inserta un valor en un texto; `+` une dos textos, o un
  texto y un número.
- `print(a b)` muestra valores, y `#` empieza un comentario.

Siguiente: [Números y cálculos](nombres.md)
