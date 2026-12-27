# Los bucles

Esta página muestra cómo repetir una acción con `for` y `while`, llevar un total y calcular una lista nueva con `map`.

> **Objetivos:**
>
> - sabrás repetir una acción para cada elemento de una lista con `for`, y numerar los elementos;
> - sabrás llevar un total durante un bucle con `total += x`;
> - sabrás repetir «mientras» una condición sea verdadera con `while`;
> - sabrás salir de un bucle con `break`, y pasar a la vuelta siguiente con `continue`;
> - sabrás calcular una lista nueva con `map`, y elegir entre estas herramientas.

Este capítulo sigue a [las condiciones](conditions-boucles.md): ya sabes elegir con `if` y `match`, y ahora vas a aprender a repetir una acción.

## Repetir con for

Imagina que te piden mostrar cada producto de una lista de la compra. Escribir un
`print` por producto sería largo y pesado. Un **bucle** `for` hace ese trabajo por ti:

```rythme
for producto in ["pan" "leche" "arroz"] do
  print("Para comprar: {producto}")
end

print("¡Listo!")
```

```sortie
Para comprar: pan
Para comprar: leche
Para comprar: arroz
¡Listo!
```

Línea por línea:

- `for producto in [...] do` se lee «para cada producto de la lista, haz esto»;
- en la primera vuelta, `producto` vale `"pan"`; en la segunda, `"leche"`; en la
  tercera, `"arroz"`;
- la línea con sangría es el **cuerpo** del bucle: se ejecuta en cada vuelta;
- `end` cierra el bucle. `print("¡Listo!")` está después: se ejecuta una sola vez.

Tú eliges el nombre que sigue a `for`. Usa una palabra que diga qué es un elemento:
`producto`, `nota`, `nombre`...

Cuando el cuerpo es una sola instrucción, escríbela en la misma línea, después de `do`.
Entonces no hay `end`:

```rythme
for nombre in ["Ada" "Alan"] do print("¡Hola, {nombre}!")
```

```sortie
¡Hola, Ada!
¡Hola, Alan!
```

**Te toca:** escribe un programa que muestre «Me gusta …» para cada fruta de la lista
`["la manzana" "la pera" "el kiwi"]`.

> **Solución**
>
> ```rythme
> for fruta in ["la manzana" "la pera" "el kiwi"] do
>   print("Me gusta {fruta}")
> end
> ```
>
> ```sortie
> Me gusta la manzana
> Me gusta la pera
> Me gusta el kiwi
> ```

## Numerar con enumerate

A veces quieres numerar lo que recorres, como los pasos de una receta o una lista de
la compra numerada.

`enumerate` da cada elemento con su posición, empezando por 0. El bucle recibe entonces
dos nombres, entre corchetes: la posición y luego el elemento.

```rythme
for [i producto] in enumerate(["pan" "leche" "huevos"]) do
  print("{i + 1}. {producto}")
end
```

```sortie
1. pan
2. leche
3. huevos
```

Línea por línea:

- en la primera vuelta, `i` vale 0 y `producto` vale `"pan"`; en la segunda, 1 y
  `"leche"`; en la tercera, 2 y `"huevos"`;
- `print` muestra `i + 1` para que la lista empiece en 1, como se cuenta normalmente.

## Contar con un intervalo

Para repetir un número conocido de veces, recorre un **intervalo**. `1..3` es la lista
de los números del 1 al 3, con los dos extremos incluidos: `[1 2 3]`.

```rythme
for i in 1..3 do
  print("Vuelta número {i}")
end
```

```sortie
Vuelta número 1
Vuelta número 2
Vuelta número 3
```

**Te toca:** muestra la tabla del 5, de `5 x 1 = 5` a `5 x 4 = 20`.

> **Solución**
>
> ```rythme
> for n in 1..4 do
>   print("5 x {n} = {5 * n}")
> end
> ```
>
> ```sortie
> 5 x 1 = 5
> 5 x 2 = 10
> 5 x 3 = 15
> 5 x 4 = 20
> ```

### De 2 en 2, o hacia atrás

Un intervalo cuenta de 1 en 1, subiendo. `step_by(lista n)` se queda con un elemento de
cada `n`, y `reverse(lista)` da la vuelta a la lista:

```rythme
print(step_by(0..10 2))
print(reverse(1..5))
for n in reverse(1..3) do print(n)
print("¡Despegue!")
```

```sortie
[0 2 4 6 8 10]
[5 4 3 2 1]
3
2
1
¡Despegue!
```

> **Atención:** `5..1` es una lista vacía: el bucle no daría ninguna vuelta, y Rythme te
> avisa. Para contar hacia atrás, escribe `reverse(1..5)`.

## Llevar un total

En la caja, el total empieza en 0, y cada producto se suma a él. Un bucle hace lo mismo:
das un primer valor a un nombre **antes** del bucle, y luego le sumas algo en cada
vuelta.

```rythme
precios = [4 10 6]
total = 0

for p in precios do
  total += p
end

print("Total: {total} euros")
```

```sortie
Total: 20 euros
```

Línea por línea:

- `total = 0`: antes del primer producto, no hay nada que pagar;
- `total += p` es la forma corta de `total = total + p` (ver
  [dar un valor nuevo a un nombre](premiers-pas.md#dar-un-valor-nuevo-a-un-nombre));
- `total` vale 4 después de la primera vuelta, 14 después de la segunda y 20 después de
  la tercera;
- `print` está después del bucle: muestra el total una sola vez.

Con un `if` dentro del bucle, también puedes contar solo algunos elementos:

```rythme
notas = [12 8 15 9]
aprobados = 0

for nota in notas do
  if nota >= 10 then aprobados += 1
end

print("{aprobados} notas de 10 o más")
```

```sortie
2 notas de 10 o más
```

> **Consejo:** para una simple suma, Rythme tiene una función ya hecha: `sum(precios)` da
> directamente 20.

> **Consejo:** `rythme steps archivo.ry` muestra un bucle vuelta a vuelta, con el nuevo
> valor de cada nombre (ver [seguir un programa paso a paso](pas-a-pas.md)).

**Te toca:** con un bucle, calcula la suma de los números del 1 al 10.

> **Solución**
>
> ```rythme
> total = 0
> for n in 1..10 do total += n
> print(total)
> ```
>
> ```sortie
> 55
> ```

## Repetir mientras: while

`for` va bien cuando sabes lo que recorres. A veces no sabes de antemano cuántas vueltas
harán falta: remueves la salsa **mientras** no está lista.

`while condición do ... end` repite su cuerpo mientras la condición es verdadera. Un vídeo
lo ve una persona, y el número de visitas se duplica cada día. ¿En cuántos días superará
las 1000 visitas?

```rythme
visitas = 1
dias = 0

while visitas < 1000 do
  visitas *= 2
  dias += 1
end

print("{dias} días: {visitas} visitas")
```

```sortie
10 días: 1024 visitas
```

Línea por línea:

- antes del bucle, `visitas` vale 1 y `dias` vale 0;
- `while visitas < 1000 do` hace la pregunta antes de cada vuelta. Si la respuesta es
  `true`, se ejecuta el cuerpo y luego se vuelve a hacer la pregunta;
- `visitas *= 2` duplica las visitas, y `dias += 1` cuenta un día más;
- cuando `visitas` vale 1024, la condición es falsa: el bucle se detiene, y el programa
  continúa después de `end`.

> **Atención:** algo en el cuerpo tiene que cambiar lo que lee la condición. Si no, sigue
> siendo siempre verdadera y el bucle no se detiene nunca. Para detener un programa así,
> pulsa Ctrl+C en la terminal.

**Te toca:** tienes 20 euros y ahorras 15 euros cada semana. Muestra el número de semanas
que hacen falta para tener al menos 100 euros.

> **Solución**
>
> ```rythme
> euros = 20
> semanas = 0
>
> while euros < 100 do
>   euros += 15
>   semanas += 1
> end
>
> print(semanas)
> ```
>
> ```sortie
> 6
> ```

## Parar antes: break y continue

Buscas tus llaves: miras en un bolsillo, luego en otro, y paras en cuanto las tienes.
`break` hace lo mismo: sale del bucle **enseguida**.

```rythme
for bolsillo in ["vacío" "llaves" "monedas"] do
  print("En este bolsillo: {bolsillo}")
  if bolsillo == "llaves" then break
end

print("¡Listo!")
```

```sortie
En este bolsillo: vacío
En este bolsillo: llaves
¡Listo!
```

Línea por línea:

- en la primera vuelta, la condición es falsa: el bucle continúa;
- en la segunda, `bolsillo` vale `"llaves"`: `break` sale del bucle;
- nadie mira en el tercer bolsillo, y el programa continúa después de `end`.

`continue` no sale del bucle: se salta el resto de la vuelta y pasa a la **vuelta
siguiente**. Aquí, deja de lado las notas imposibles:

```rythme
for nota in [12 -1 15] do
  if nota < 0 then continue
  print("Nota: {nota}")
end
```

```sortie
Nota: 12
Nota: 15
```

Con `break`, un bucle puede empezar por `while true do`: la condición siempre es
verdadera, y es `break` quien lo detiene, en medio de una vuelta.

> **Nota:** `break` y `continue` actúan sobre el bucle más cercano que los rodea. Para salir
> de dos bucles a la vez, ponlos en una función y usa
> [`return`](fonctions.md#salir-antes-con-return).

**Te toca:** muestra el primer número cuyo cuadrado (`n * n`) es mayor que 200, y luego
detén el bucle.

> **Solución**
>
> ```rythme
> for n in 1..100 do
>   if n * n > 200 then
>     print(n)
>     break
>   end
> end
> ```
>
> ```sortie
> 15
> ```

## Transformar cada elemento con map

A veces quieres cambiar toda una lista de golpe: duplicar cada precio, elevar cada
número al cuadrado. Es como una máquina en la que cada objeto entra por un lado y
sale transformado por el otro.

`map(lista función)` fabrica una lista **nueva**, con el resultado de la función para
cada elemento:

```rythme
numeros = [1 2 3 4 5]
cuadrados = map(numeros fn(x) = x * x)
print(cuadrados)
print(numeros)
```

```sortie
[1 4 9 16 25]
[1 2 3 4 5]
```

Línea por línea:

- `fn(x) = x * x` es una pequeña función sin nombre: recibe `x` y da `x * x` (ver
  [las funciones](fonctions.md#las-funciones-anonimas));
- `map` la llama con 1, luego con 2, luego con 3... y guarda los resultados en una lista
  nueva, que recibe el nombre `cuadrados`;
- `numeros` sigue igual.

También se escribe `numeros |> map(fn(x) = x * x)`: `|>` da lo que está a su izquierda a la
función que sigue. `filter` funciona de la misma manera, pero se queda solo con algunos
elementos: `filter(numeros is_even)` da `[2 4]`.

**Te toca:** a partir de la lista de precios `[5 12 20]`, calcula con `map` la lista de los
precios duplicados y luego muéstrala.

> **Solución**
>
> ```rythme
> precios = [5 12 20]
> dobles = map(precios fn(p) = p * 2)
> print(dobles)
> ```
>
> ```sortie
> [10 24 40]
> ```

## Qué herramienta elegir

Pregúntate primero: ¿quiero **hacer** algo (mostrar), o **calcular** un valor (una lista,
un total)?

| Quieres | Escribe |
|---------|---------|
| hacer algo con cada elemento | `for x in lista do ... end` |
| tener también la posición | `for [i x] in enumerate(lista) do ... end` |
| repetir 10 veces | `for i in 1..10 do ... end` |
| repetir sin saber cuántas veces | `while condición do ... end` |
| parar en cuanto lo encuentras | `if condición then break` en el bucle |
| dejar de lado un elemento | `if condición then continue` en el bucle |
| calcular una lista nueva | `map(lista función)` |
| quedarte con algunos elementos | `filter(lista función)` |
| sumar una lista | `sum(lista)` |

> **Nota:** una función también puede repetir llamándose a sí misma. Es otra herramienta,
> útil para ciertos problemas: tiene su propia página, [la recursión](recursion.md).

## Errores frecuentes

### Olvidar do

```rythme norun
numeros = [1 2 3]
for n in numeros
  print(n)
end
```

```text
error[E001]: se esperaba `do`, pero se encontró el final de la línea
 --> main.ry:2:17
  |
2 | for n in numeros
  |                 ^ se esperaba `do` aquí
  |
  = ayuda: un bucle `for` se escribe:
        for x in lista do
          print(x)
        end
  = más sobre este error: `rythme explain E001`
```

`do` separa la lista del cuerpo del bucle: `for n in numeros do`. Con `while` es igual:
`while n < 10 do`.

### Olvidar el primer valor del total

```rythme norun
for precio in [4 10 6] do
  total += precio
end
print(total)
```

```text
error[E003]: `total` todavía no tiene valor
 --> main.ry:2:3
  |
2 |   total += precio
  |   ^^^^^ usado aquí
  |
  = ayuda: dale un primer valor antes de esta línea, por ejemplo:
        total = 0
  = más sobre este error: `rythme explain E003`
```

En la primera vuelta, `total` no tiene ningún valor al que sumar 4. Escribe `total = 0`
**antes** del bucle. Dentro del bucle sería otro error: `total` volvería a empezar en 0 en
cada vuelta.

### Un bucle while que no se detiene nunca

```rythme norun
n = 3
while n > 0 do
  print(n)
end
```

No hay mensaje de error: el programa muestra `3` sin fin, porque `n` es siempre el mismo.
Detenlo con Ctrl+C y luego añade `n -= 1` después del `print`.

### Esperar una lista de un bucle for

```rythme norun
cuadrados = for x in 1..3 do x * x
print(cuadrados)
```

```text
error[E024]: esta línea calcula un valor pero no hace nada con él
 --> main.ry:1:30
  |
1 | cuadrados = for x in 1..3 do x * x
  |                              ^^^^^ este valor se pierde
  |
  = ayuda: un `for` no da una lista; `map` da la lista de los resultados:
        cuadrados = map(1..3 fn(x) = x * x)
  = más sobre este error: `rythme explain E024`
```

`for` hace algo en cada vuelta, pero no fabrica ninguna lista: el resultado de `x * x` se
pierde. Para calcular una lista nueva, usa `map`:
`cuadrados = map(1..3 fn(x) = x * x)`.

## Ponte a prueba

**Pregunta 1:** ¿cómo mostrar los números pares del 2 al 10, uno por línea?

> **Respuesta**
>
> Por ejemplo `for n in step_by(2..10 2) do print(n)`, o
> `for n in filter(1..10 is_even) do print(n)`.

**Pregunta 2:** ¿qué da `map(["a" "b"] fn(x) = x + "!")`, y en qué se diferencia de un
bucle `for`?

> **Respuesta**
>
> Una lista nueva, `["a!" "b!"]`. Un bucle `for` no da ninguna lista: sirve para **hacer**
> algo (mostrar), `map` sirve para **calcular**.

**Pregunta 3:** ¿qué muestra este programa?

```rythme
n = 10

while n > 0 do
  n -= 3
end

print(n)
```

> **Respuesta**
>
> `-2`. `n` vale 10, luego 7, 4, 1 y -2. En ese momento, `n > 0` es falsa: el bucle se
> detiene, y `print` muestra el último valor.

## En resumen

- `for x in lista do ... end` repite una acción para cada elemento; en una sola línea, no
  hay `end`.
- `for [i x] in enumerate(lista) do` da también la posición, empezando por 0.
- `1..10` es la lista de los números del 1 al 10; `step_by` cuenta a saltos, `reverse`
  cuenta hacia atrás.
- Para un total: `total = 0` antes del bucle, `total += x` dentro.
- `while condición do ... end` repite mientras la condición es verdadera; el cuerpo debe
  acabar haciéndola falsa.
- `break` sale del bucle enseguida; `continue` pasa a la vuelta siguiente.
- Para calcular una lista nueva, `map` es más corto que un bucle.

Siguiente: [las funciones](fonctions.md).
