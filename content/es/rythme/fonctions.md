# Las funciones

Una función guarda un cálculo con un nombre, para repetirlo cuando quieras: esta página muestra cómo escribir funciones en una línea o en bloque, por casos, con guardas, sin nombre, cómo llamarlas y cómo salir de ellas antes del final.

> **Objetivos:**
>
> - sabrás escribir una función en una línea o en bloque, y llamarla;
> - sabrás distinguir entre parámetro y argumento;
> - sabrás dar un valor por defecto a un parámetro;
> - sabrás salir antes de una función con `return`;
> - sabrás por qué una función no cambia los nombres de fuera;
> - sabrás definir una función por casos, con patrones y guardas;
> - sabrás escribir una función anónima y dársela a otra función.

## Una función en una línea

Una [función](../debuter/glossaire.md#funcion) es una pequeña máquina: le
das valores y te da un resultado. Como una tostadora: entra pan y sale pan
tostado.

Se escribe con la palabra clave `fn`, el nombre, los parámetros entre
paréntesis, `=` y luego el resultado:

```rythme
fn doble(x) = x * 2
fn area(ancho alto) = ancho * alto

print(doble(21) area(3 4))
```

```sortie
42 12
```

Línea por línea:

- `fn doble(x) = x * 2` crea una función llamada `doble`. Todavía no se muestra nada:
  solo has escrito la receta;
- `fn area(ancho alto) = …` crea una segunda función, con dos parámetros;
- `print(doble(21) area(3 4))` llama a las dos funciones: `x` recibe 21, así que
  `doble(21)` vale 42; `ancho` recibe 3 y `alto` recibe 4, así que `area(3 4)`
  vale 12;
- `print` muestra los dos resultados, separados por un espacio.

No hace falta ninguna palabra especial para dar el resultado: lo que sigue a `=` **es** el resultado.

**Te toca:** escribe un programa que defina una función `perimetro`, que reciba el
ancho y el alto de un rectángulo y dé su perímetro (dos veces la suma de los dos), y
luego muestre `perimetro(3 4)`.

> **Solución**
>
> ```rythme
> fn perimetro(ancho alto) = 2 * (ancho + alto)
>
> print(perimetro(3 4))
> ```
>
> ```sortie
> 14
> ```

## Parámetros y argumentos

Una función sirve para repetir el mismo cálculo con valores distintos. Piensa en un
formulario: las casillas son siempre las mismas, pero cada uno escribe sus respuestas.

Hay dos palabras que aparecen todo el tiempo:

- un [parámetro](../debuter/glossaire.md#parametro) es el nombre escrito en
  la definición: `ancho` y `alto` en `fn area(ancho alto)`;
- un [argumento](../debuter/glossaire.md#argumento) es el valor que se da en
  la llamada: `3` y `4` en `area(3 4)`.

En la llamada, `ancho` recibe 3 y `alto` recibe 4, en orden. Un espacio los
separa. Hay que dar un argumento por parámetro, salvo si el parámetro tiene un valor por
defecto (mira la sección siguiente).

**Llamar** a una función es escribir su nombre seguido de los argumentos
entre paréntesis: `doble(21)`. En esta forma, los paréntesis son obligatorios. El
resultado se puede usar en cualquier sitio donde se permita un valor:
`doble(doble(5))` vale 20.

## Un valor por defecto

En un bar, el café llega sin azúcar, salvo si pides otra cosa. Un parámetro también puede
tener su valor habitual: escribe `=` y ese valor después de su nombre.

```rythme
fn saludar(nombre formula = "Hola") = "{formula} {nombre}"

print(saludar("Ada"))
print(saludar("Ada" "Buenos días"))
```

```sortie
Hola Ada
Buenos días Ada
```

Línea por línea:

- `formula = "Hola"` da a `formula` su **valor por defecto**;
- `saludar("Ada")` no da ninguna fórmula: `formula` vale `"Hola"`;
- `saludar("Ada" "Buenos días")` da una: `formula` vale `"Buenos días"`.

Los parámetros que tienen un valor por defecto van siempre al final.

**Te toca:** escribe una función `precio_total(precio cantidad)` que multiplica los dos, con
una cantidad de 1 por defecto. Muestra `precio_total(5)` y `precio_total(5 3)`.

> **Solución**
>
> ```rythme
> fn precio_total(precio cantidad = 1) = precio * cantidad
>
> print(precio_total(5) precio_total(5 3))
> ```
>
> ```sortie
> 5 15
> ```

## Una función en bloque

Algunos cálculos se hacen en varios pasos, como una receta: primero preparas, luego
juntas. Una función en bloque te deja escribir esos pasos uno debajo de otro.

Cuando hacen falta varias líneas, se quita el `=` y se cierra con `end`.
**La última línea da el resultado**:

```rythme
fn presentar(nombre edad)
  anio = 2024 - edad
  "{nombre} nació hacia {anio}."
end

print(presentar("Ada" 36))
```

```sortie
Ada nació hacia 1988.
```

Línea por línea:

- `fn presentar(nombre edad)` abre el bloque, y `end` lo cierra: todo lo que hay entre
  los dos forma parte de la función;
- `print(presentar("Ada" 36))` llama a la función: `nombre` recibe `"Ada"` y `edad`
  recibe 36;
- dentro de la función, `anio = 2024 - edad` calcula 1988 y lo guarda en `anio`;
- la línea de texto es la última del bloque: es el resultado, y `print` la muestra.

Los nombres definidos dentro de una función, como `anio`, solo existen
dentro de la función: es su [ámbito](../debuter/glossaire.md#ambito). Fuera,
`anio` es desconocido.

Una función sin parámetros conserva sus paréntesis, tanto en la definición
como en la llamada:

```rythme
fn hola() = "¡hola!"
print(hola())
```

```sortie
¡hola!
```

**Te toca:** escribe un programa que defina una función en bloque
`precio_con_iva(neto)`: calcula un impuesto del 20 % (`neto * 20 // 100`), lo suma al
precio y da un texto como «50 € sin IVA son 60 € con IVA.». Muestra
`precio_con_iva(50)`.

> **Solución**
>
> ```rythme
> fn precio_con_iva(neto)
>   impuesto = neto * 20 // 100
>   total = neto + impuesto
>   "{neto} € sin IVA son {total} € con IVA."
> end
>
> print(precio_con_iva(50))
> ```
>
> ```sortie
> 50 € sin IVA son 60 € con IVA.
> ```

## Salir antes con return

En una función en bloque, a veces sabes la respuesta antes del final. Si un pedido llega
a 50 €, el envío es gratis: no hace falta calcular los gastos. `return` da el resultado y
**sale de la función enseguida**:

```rythme
fn envio(total)
  if total >= 50 then return "gratis"
  gastos = if total >= 20 then 3 else 5
  "{gastos} €"
end

print(envio(80))
print(envio(10))
```

```sortie
gratis
5 €
```

Línea por línea:

- `envio(80)`: `80 >= 50` es verdadero, así que `return "gratis"` sale de la función; las
  dos líneas siguientes no se ejecutan;
- `envio(10)`: `10 >= 50` es falso, así que ese `if` no hace nada; la función sigue, guarda
  5 en `gastos`, y su última línea da `"5 €"`.

`return` también sirve para salir de un bucle en cuanto encuentras lo que buscas: sale del
bucle **y** de la función. (Para salir solo del bucle, está
[`break`](boucles.md#parar-antes-break-y-continue).)

```rythme
fn primera_helada(temperaturas)
  for t in temperaturas do
    if t < 0 then return "hiela: {t} grados"
  end
  "sin heladas"
end

print(primera_helada([4 1 -2 -5]))
print(primera_helada([4 1 3]))
```

```sortie
hiela: -2 grados
sin heladas
```

> **Recuerda:** en la última línea, `return` no hace falta: la última línea ya da el
> resultado. Guarda `return` para salir antes.

**Te toca:** escribe una función `repartir(caramelos ninos)`. Si no hay ningún niño, da
enseguida «nadie a quien servir». Si no, da un texto como «4 caramelos cada uno» (la
división entera se escribe `//`). Muestra `repartir(12 3)` y `repartir(12 0)`.

> **Solución**
>
> ```rythme
> fn repartir(caramelos ninos)
>   if ninos == 0 then return "nadie a quien servir"
>   "{caramelos // ninos} caramelos cada uno"
> end
>
> print(repartir(12 3))
> print(repartir(12 0))
> ```
>
> ```sortie
> 4 caramelos cada uno
> nadie a quien servir
> ```

## Una función no cambia los nombres de fuera

Una función puede **leer** un nombre definido fuera de ella, pero no puede darle un valor
nuevo. Da el valor nuevo como resultado, y eres tú, donde la llamas, quien lo guarda en el
nombre:

```rythme
fn ganar(puntuacion puntos) = puntuacion + puntos

puntuacion = 0
puntuacion = ganar(puntuacion 10)
puntuacion = ganar(puntuacion 5)
print(puntuacion)
```

```sortie
15
```

Línea por línea:

- `ganar` recibe la puntuación actual y los puntos, y da la nueva puntuación; no modifica
  nada;
- `puntuacion = ganar(puntuacion 10)` llama a la función con 0 y 10, y luego guarda el
  resultado, 10, en `puntuacion`;
- la línea siguiente parte de 10, suma 5, y `puntuacion` vale 15.

Es como pedirle una suma a un amigo: te dice el nuevo total, y eres tú quien lo apunta en
tu cuaderno. La ventaja: para saber dónde cambia `puntuacion`, basta con buscar las líneas
`puntuacion = …`. Ninguna función la cambia a escondidas.

Dentro de una función, claro que puedes cambiar los nombres que son suyos, como un `total`
que acabas de crear.

## Definir por casos

A menudo, la respuesta depende de lo que recibe la función: una lista vacía no se
describe como una llena. En lugar de una sola definición llena de preguntas, escribes
una definición por caso, como las filas de una tabla de precios.

Una función puede tener varias definiciones, escritas una debajo de otra.
Rythme las prueba **en orden** y elige la primera que encaja:

```rythme
fn fib(0) = 0
fn fib(1) = 1
fn fib(n) = fib(n - 1) + fib(n - 2)

print(fib(10))
```

```sortie
55
```

Aquí, `fib(0)` usa la primera definición, `fib(1)` la segunda, y todos los
demás números la tercera. Es como una fila de ventanillas: vas a la primera
que acepta tu petición.

La tercera definición llama a la propia `fib`, con números más pequeños: es la
[recursión](recursion.md), que tiene su propia página. Aquí, fíjate solo en cómo se
elige entre los tres casos.

Los parámetros son **patrones**, como en `match`. Por ejemplo, se puede
reconocer una lista vacía, o una lista de un solo elemento:

```rythme
fn describir([]) = "una lista vacía"
fn describir([x]) = "un solo elemento: {x}"
fn describir(lista) = "{len(lista)} elementos"

print(describir([]) "/" describir([7]) "/" describir([1 2 3]))
```

```sortie
una lista vacía / un solo elemento: 7 / 3 elementos
```

## Las guardas

Un patrón reconoce una forma (0, una lista vacía…), pero no una comparación como
«menos de 13 años». Para elegir según una comparación, como un precio que depende de
la edad, se usa una guarda.

Una **guarda** añade una condición a una definición: `if` después de los
parámetros, antes del `=`. La definición solo se elige si la condición es
verdadera.

```rythme
fn categoria(edad) if edad < 13 = "niño"
fn categoria(edad) if edad < 18 = "adolescente"
fn categoria(_) = "adulto"

print(categoria(8) categoria(15) categoria(40))
```

```sortie
niño adolescente adulto
```

Línea por línea:

- `categoria(8)`: Rythme prueba el primer caso; `8 < 13` es verdadero, así que da
  `"niño"`;
- `categoria(15)`: `15 < 13` es falso, Rythme pasa al segundo caso; `15 < 18` es
  verdadero, así que da `"adolescente"`;
- `categoria(40)`: las dos guardas son falsas; el último caso lo acepta todo, así que
  da `"adulto"`;
- `print` muestra los tres resultados en una línea.

`_` significa «cualquier valor, no lo uso». Pon siempre el caso más general
al final: si no, lo atraparía todo.

**Te toca:** escribe un programa que defina una función `tiempo`, con guardas: da
«frío» por debajo de 10 grados, «templado» por debajo de 25, y «calor» si no. Muestra
`tiempo(5)`, `tiempo(18)` y `tiempo(30)`.

> **Solución**
>
> ```rythme
> fn tiempo(grados) if grados < 10 = "frío"
> fn tiempo(grados) if grados < 25 = "templado"
> fn tiempo(_) = "calor"
>
> print(tiempo(5) tiempo(18) tiempo(30))
> ```
>
> ```sortie
> frío templado calor
> ```

## La llamada en estilo método

Esta escritura se lee de izquierda a derecha, en el orden en que piensas: tomas un
valor y luego le aplicas una función.

`valor.f(args)` es otra forma de escribir `f(valor args)`: el valor delante
del punto se convierte en el primer argumento. Sin más argumentos, los
paréntesis son opcionales después del punto:

```rythme
print("hola".upper() [3 1 2].sort 10.max(20))
```

```sortie
HOLA [1 2 3] 20
```

También funciona con tus funciones:

```rythme
fn doble(x) = x * 2
print(21.doble)
```

```sortie
42
```

## Los nombres que terminan en ?

> **Nota:** esta parte puede esperar. Léela cuando las bases estén firmes.

El nombre de una función que responde sí o no puede terminar en `?`, como una pregunta:

```rythme
fn adulta?(persona) = persona.edad >= 18

ada = {nombre: "Ada" edad: 36}
print(adulta?(ada) ada.adulta? is_even(4))
```

```sortie
true true true
```

`{nombre: "Ada" edad: 36}` es un registro, y `persona.edad` lee su campo
`edad` (ver [las colecciones](collections.md)).

## Las funciones anónimas

A veces, una función solo sirve una vez, en un solo lugar. Buscarle un nombre sería
como ponerle una etiqueta a un pósit que vas a tirar enseguida.

Una función sin nombre se escribe `fn(parámetros) = resultado`. Es un valor
como cualquier otro: se puede guardar en un nombre o dar a otra función.

```rythme
triple = fn(x) = x * 3
print(triple(5))
print([1 2 3] |> map(fn(x) = x + 10))
```

```sortie
15
[11 12 13]
```

Línea por línea:

- `triple = fn(x) = x * 3` guarda una función sin nombre en `triple`; todavía no se
  calcula nada;
- `triple(5)` la llama como a una función normal: `x` recibe 5, el resultado es 15;
- `[1 2 3] |> map(fn(x) = x + 10)` da la lista a `map`, con una función escrita ahí
  mismo; `map` la llama con 1, luego 2, luego 3, y pone 11, 12 y 13 en una lista
  nueva.

`map` aplica la función a cada elemento de la lista. A menudo se escribe una
función anónima cuando solo sirve una vez, en ese lugar.

**Te toca:** escribe un programa que sume 5 a cada precio de la lista `[10 20 30]`,
con `map` y una función anónima, y luego muestre la lista nueva.

> **Solución**
>
> ```rythme
> print([10 20 30] |> map(fn(precio) = precio + 5))
> ```
>
> ```sortie
> [15 25 35]
> ```

## Una función que recuerda: la closure

A veces, una función necesita un valor que no es uno de sus parámetros: un factor, un
descuento. La closure le permite llevarse ese valor consigo.

Una función anónima puede usar los nombres escritos antes que ella:

```rythme
factor = 3
print([1 2 3] |> map(fn(x) = x * factor))
```

```sortie
[3 6 9]
```

Una función puede incluso fabricar otra función. Esta se lleva consigo el
valor que recibió, como una mochila:

```rythme
fn sumador(n) = fn(x) = x + n

mas10 = sumador(10)
mas1 = sumador(1)
print(mas10(5) mas1(5))
```

```sortie
15 6
```

Una función así, que se lleva valores del lugar donde fue escrita, se llama
[closure](../debuter/glossaire.md#closure) (en español, un «cierre» o
«clausura»). Aquí, `mas10` se ha llevado 10 y `mas1` se ha llevado 1:
cada una conserva su valor.

> **Nota:** un nombre definido en el nivel superior del archivo, como `factor`, no se
> lleva consigo: se lee en el momento de la llamada. Si más abajo escribes
> `factor = 10`, las llamadas siguientes usan 10.

## Las funciones son valores

Esto permite escribir una función que sabe hacer «algo» sin saber qué de antemano:
tú le das la acción que debe hacer, como quien le da una receta a un cocinero.

Una función con nombre también se puede dar a otra función, por su nombre,
**sin paréntesis**:

```rythme
fn cuadrado(x) = x * x
fn aplicar_dos_veces(f x) = f(f(x))

print(aplicar_dos_veces(cuadrado 3) map([1 2 3] cuadrado))
```

```sortie
81 [1 4 9]
```

Línea por línea:

- `cuadrado` da el cuadrado de un número;
- `aplicar_dos_veces(f x)` recibe una función `f` y la llama dos veces: `f(f(x))`;
- `aplicar_dos_veces(cuadrado 3)`: `cuadrado(3)` vale 9, luego `cuadrado(9)` vale 81;
- `map([1 2 3] cuadrado)` aplica `cuadrado` a cada elemento: `[1 4 9]`.

`cuadrado` es la función misma; `cuadrado(3)` es su resultado, 9.

## Errores frecuentes

### Cambiar un nombre de fuera

```rythme norun
puntuacion = 0

fn ganar(puntos)
  puntuacion += puntos
end

ganar(10)
print(puntuacion)
```

```text
error[E011]: `puntuacion` está definido fuera de esta función, que no puede cambiarlo
 --> main.ry:4:3
  |
4 |   puntuacion += puntos
  |   ^^^^^^^^^^ cambiado aquí
  |
1 | puntuacion = 0
  | ---------- definida aquí
  |
  = ayuda: una función no puede cambiar el `puntuacion` de fuera: haz que el valor nuevo sea la última línea de `ganar`, y guárdalo donde la llamas:
        puntuacion = ganar(...)
  = más sobre este error: `rythme explain E011`
```

Una función no puede cambiar `puntuacion`, que está definida fuera de ella. Dale la
puntuación como argumento, `fn ganar(puntuacion puntos) = puntuacion + puntos`, y luego
guarda el resultado: `puntuacion = ganar(puntuacion 10)`.

### Olvidar un argumento

```rythme norun
fn area(ancho alto) = ancho * alto
print(area(3))
```

```text
error[E004]: `area` espera 2 argumentos, pero recibió 1
 --> main.ry:2:7
  |
2 | print(area(3))
  |       ^^^^^^^ 1 argumento(s) aquí
  |
1 | fn area(ancho alto) = ancho * alto
  |    ---- definida aquí
  |
  = ayuda: uso: `area(ancho alto)`
  = más sobre este error: `rythme explain E004`
```

`alto` no tiene [valor por defecto](#un-valor-por-defecto): da los dos argumentos,
`area(3 4)`.

### Olvidar los paréntesis de una función sin parámetros

```rythme norun
fn hola = "hola"
print(hola())
```

```text
error[E001]: se esperaba `(` y los parámetros, pero se encontró `=`
 --> main.ry:1:9
  |
1 | fn hola = "hola"
  |         ^ se esperaba `(` y los parámetros aquí
  |
  = ayuda: incluso sin parámetros, escribe los paréntesis: `fn saludar() = print("hola")`
  = más sobre este error: `rythme explain E001`
```

Escribe `fn hola() = "hola"`.

### Olvidar el end de un bloque

```rythme norun
fn presentar(nombre)
  "Hola, {nombre}"

print(presentar("Ada"))
```

```text
error[E020]: falta `end` para cerrar este `fn`
 --> main.ry:1:1
  |
1 | fn presentar(nombre)
  | ^^ este `fn` nunca se cierra
  |
  = ayuda: añade `end` en su propia línea, después de la línea 2
  = más sobre este error: `rythme explain E020`
```

Una función sin `=` es un bloque: ciérrala con `end`, debajo de su última
línea.

## Ponte a prueba

**Pregunta 1:** en `fn precio(cantidad unitario) = cantidad * unitario` y
la llamada `precio(3 2)`, ¿cuáles son los parámetros y cuáles los
argumentos?

> **Respuesta**
>
> Los parámetros son `cantidad` y `unitario`; los argumentos son `3` y `2`.
> El resultado es 6.

**Pregunta 2:** ¿qué muestra este programa?

```rythme
fn signo(n) if n < 0 = "negativo"
fn signo(0) = "cero"
fn signo(_) = "positivo"
print(signo(0) signo(-2) signo(5))
```

> **Respuesta**
>
> `cero negativo positivo`. Las definiciones se prueban en orden: `0` no es
> negativo, así que usa la segunda.

**Pregunta 3:** ¿cuánto vale `sumador(3)(4)`, con
`fn sumador(n) = fn(x) = x + n`?

> **Respuesta**
>
> `7`. `sumador(3)` da una función que suma 3; se llama enseguida con 4.

## En resumen

- `fn nombre(x) = ...` escribe una función en una línea; `fn nombre(x) ... end`
  en bloque, donde la última línea es el resultado.
- Una llamada `f(args)` lleva sus paréntesis, con un argumento por cada parámetro;
  `valor.f(args)` es otra forma de escribir `f(valor args)`.
- `fn f(x n = 2)` da un valor por defecto al último parámetro: `f(5)` y `f(5 3)` funcionan
  los dos.
- `return valor` sale antes de la función, desde un `if` o un bucle.
- Una función no cambia un nombre de fuera: da el valor nuevo, y tú lo guardas
  (`puntuacion = ganar(puntuacion 10)`).
- Varias definiciones por casos se prueban en orden; una guarda `if` añade
  una condición.
- `fn(x) = ...` es una función sin nombre, que se puede dar a `map`;
  creada dentro de otra función, se lleva los valores de esta (una closure).

Siguiente: [trabajar con texto](texte.md). Compara con las funciones de
[Ruby](../ruby/fonctions.md) y de [Rust](../rust/fonctions.md).
