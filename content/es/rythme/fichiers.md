# Leer y escribir: teclado y archivos

Esta página muestra cómo un programa Rythme recibe información (el teclado, la línea de comandos) y cómo guarda sus resultados en archivos: texto, líneas, CSV y JSON.

> **Objetivos:**
>
> - sabrás leer una línea escrita con el teclado, y convertirla en número;
> - sabrás leer las palabras dadas en la línea de comandos;
> - sabrás escribir, completar y leer un archivo de texto, tratando los fallos;
> - sabrás copiar, mover y encontrar archivos;
> - sabrás procesar un archivo línea por línea, y leer un pequeño archivo CSV;
> - sabrás guardar datos en JSON.

## Leer del teclado con input

`input(pregunta)` muestra la pregunta, espera a que el usuario escriba una
línea y pulse Intro, y luego da lo que ha escrito, en forma de texto:

```rythme norun
nombre = input("¿Cómo te llamas? ")
print("¡Hola, {nombre}!")
```

En la terminal, esto da:

```text
¿Cómo te llamas? Ada
¡Hola, Ada!
```

Lo que da `input` es siempre un **texto**. Para un número, léelo
con `parse_int`, que da un `Result` (ver
[trabajar con texto](texte.md)):

```rythme norun
entrada = input("¿Tu edad? ")

match parse_int(entrada)
  Ok(edad) -> print("Dentro de diez años, tendrás {edad + 10} años.")
  Err(_) -> print("Eso no es un número.")
end
```

```text
¿Tu edad? 30
Dentro de diez años, tendrás 40 años.
```

> **Nota:** los ejemplos con `input` no se ejecutan en este sitio: esperan
> a alguien frente al teclado. Pruébalos en tu ordenador con `rythme run`.

## Las palabras de la línea de comandos con args

Las palabras escritas después del nombre del archivo, en la terminal, llegan a la
lista `args()`:

```sh
rythme run saludar.ry Ada Alan
```

Aquí está `saludar.ry`. También prevé el caso en que no se da ninguna palabra:

```rythme
fn saludar([]) = print("Da al menos un nombre después del nombre del archivo.")
fn saludar(nombres) = for nombre in nombres do
  print("¡Hola, {nombre}!")
end

saludar(args())
```

Ejecutado sin ninguna palabra, muestra:

```sortie
Da al menos un nombre después del nombre del archivo.
```

Y con `Ada Alan`:

```text
¡Hola, Ada!
¡Hola, Alan!
```

## Escribir un archivo con write_file

Un **archivo** es un texto guardado en el disco del ordenador: sigue
ahí cuando el programa termina. El programa lo encuentra por su
**ruta**: su nombre y, si hace falta, las carpetas donde está
(`notas.txt`, `datos/notas.txt`).

`write_file(ruta contenido)` crea el archivo, o reemplaza todo su contenido.
Escribir puede fallar (una carpeta que no existe, sin permiso para escribir...),
así que la respuesta es un `Result`: `Ok(())` si todo va bien.

```rythme
resultado = write_file("compras.txt" "pan\nleche\nhuevos")
print(resultado)
```

```sortie
Ok(())
```

El archivo `compras.txt` se crea en la carpeta donde ejecutas el
programa. `\n` pasa a la línea siguiente: el archivo tiene tres líneas.

> **Atención:** `write_file` reemplaza **todo** el contenido, sin preguntar.
> Es como pasar una página a limpio: la versión antigua se pierde.

Si nadie mira la respuesta y la escritura falla, el programa sigue sin decir nada: Rythme
puede entonces avisarte (W008). Lo más sencillo es escribir
`unwrap(write_file("compras.txt" "pan"))`: si falla, el programa se detiene y dice por
qué.

## Leer un archivo con read_file

`read_file(ruta)` da todo el contenido del archivo, dentro de un `Result`:
`Ok(contenido)`, o `Err(mensaje)` si el archivo no existe.

```rythme
write_file("compras.txt" "pan\nleche\nhuevos")

print(read_file("compras.txt"))
print(read_file("olvido.txt"))
```

```sortie
Ok("pan\nleche\nhuevos")
Err("archivo no encontrado: olvido.txt")
```

Tratamos los dos casos con `match`:

```rythme
write_file("compras.txt" "pan\nleche\nhuevos")

match read_file("compras.txt")
  Ok(contenido) -> print(contenido)
  Err(e) -> print("Problema: {e}")
end
```

```sortie
pan
leche
huevos
```

## Pasar el error con ?

En una función, `?` evita un `match` en cada paso: si la lectura
falla, la función se detiene y devuelve el error (ver
[gestionar los errores](erreurs.md#el-operador-para-pasar-el-error)).

```rythme
fn numero_de_lineas(ruta)
  contenido = read_file(ruta)?
  Ok(len(lines(contenido)))
end

write_file("compras.txt" "pan\nleche\nhuevos")
print(numero_de_lineas("compras.txt"))
print(numero_de_lineas("olvido.txt"))
```

```sortie
Ok(3)
Err("archivo no encontrado: olvido.txt")
```

> **Atención:** `?` solo funciona dentro de una función. En el nivel principal del
> programa, usa `match` o `unwrap_or`.

## Añadir al final con append_file

`write_file` reemplaza todo el contenido. `append_file` añade al final, y crea
el archivo si todavía no existe. Es práctico para un diario:

```rythme
append_file("diario.txt" "lunes: 5 km\n")
append_file("diario.txt" "martes: descanso\n")
append_file("diario.txt" "miércoles: 8 km\n")

print(read_file("diario.txt") |> unwrap_or(""))
```

```sortie
lunes: 5 km
martes: descanso
miércoles: 8 km
```

No olvides el `\n` al final de cada línea añadida.

## Saber si un archivo existe

`file_exists(ruta)` responde simplemente `true` o `false`:

```rythme
write_file("notas.txt" "17")

print(file_exists("notas.txt") file_exists("ausente.txt"))
mensaje = if file_exists("ajustes.txt") then "ajustes encontrados" else "ajustes por defecto"
print(mensaje)
```

```sortie
true false
ajustes por defecto
```

## Copiar, mover y encontrar archivos

Ordenar una carpeta a mano lleva mucho tiempo. Un programa puede hacerlo: `create_folder`
crea una carpeta, `copy_file` copia un archivo, `move_file` lo mueve o le cambia el nombre,
y `find_files` da la lista de los archivos cuyo nombre tiene cierta forma:

```rythme
unwrap(write_file("notas.txt" "17"))
unwrap(create_folder("copias"))
unwrap(copy_file("notas.txt" "copias/notas.txt"))
unwrap(move_file("notas.txt" "lunes.txt"))

print(file_exists("notas.txt"))
print(find_files("." "*.txt"))
```

```sortie
false
Ok(["copias/notas.txt" "lunes.txt"])
```

Línea por línea:

- `copy_file("notas.txt" "copias/notas.txt")` copia el archivo en la carpeta `copias`, que
  tiene que existir;
- `move_file` da otro nombre al archivo original: por eso `notas.txt` ya no existe;
- `find_files("." "*.txt")` busca en la carpeta del programa (`"."`) y en todas sus
  subcarpetas. `*` reemplaza cualquier grupo de caracteres.

Cada una da un `Result`, como `write_file`. `copy_file` y `move_file` también funcionan
con una carpeta entera.

> **Nota:** para un archivo que no es un texto, como una imagen, `read_bytes` y
> `write_bytes` leen y escriben una lista de números de 0 a 255. `temp_folder()` crea una
> carpeta para archivos temporales.

## Procesar un archivo línea por línea

A menudo, se lee el archivo, se corta en líneas con `lines`, y luego se
recorre la lista con un bucle `for`:

```rythme
write_file("compras.txt" "pan\nleche\nhuevos")

contenido = read_file("compras.txt") |> unwrap_or("")

for [i articulo] in enumerate(lines(contenido)) do
  print("{i + 1}. {articulo}")
end
```

```sortie
1. pan
2. leche
3. huevos
```

`enumerate` da cada elemento con su posición, empezando por 0: `[i articulo]`
da un nombre a los dos. Sin número, basta con `for articulo in lines(contenido) do`.
Y para calcular una lista nueva, usa `map` o `filter`.

## Un pequeño archivo CSV

Un archivo **CSV** es una tabla escrita como texto: una línea por fila, y
comas entre las columnas. Se lee con `lines`, y luego `split(linea ",")`
para cada línea:

```rythme
write_file("notas.csv" "Ada,17\nAlan,12\nGrace,19")

fn leer_alumno(linea)
  [nombre nota] = split(linea ",")
  {nombre: nombre nota: parse_int(nota) |> unwrap_or(0)}
end

alumnos = read_file("notas.csv")
  |> unwrap_or("")
  |> lines
  |> map(leer_alumno)

for a in alumnos do
  print("{a.nombre}: {a.nota}")
end

print("Media:" sum(alumnos fn(a) = a.nota) / len(alumnos))
```

```sortie
Ada: 17
Alan: 12
Grace: 19
Media: 16.0
```

`[nombre nota] = split(...)` da un nombre a cada uno de los dos trozos (ver
[descomponer un valor](collections.md#descomponer-un-valor)).

> **Consejo:** para un archivo CSV de verdad, con comillas y títulos de columnas,
> `csv_records(texto)` hace todo este trabajo: da un `Result` con un registro por
> línea.

## El formato JSON

**JSON** es un formato de texto muy extendido para guardar datos.
`to_json` convierte un valor en texto JSON, y `parse_json` vuelve a leer ese
texto. Los registros se convierten en objetos JSON, y al revés.

```rythme
ada = {nombre: "Ada" notas: [17 19]}
print(to_json(ada))
```

```sortie
{"nombre": "Ada", "notas": [17, 19]}
```

Para conservar datos de una vez para otra, se escribe el JSON en un
archivo, y luego se vuelve a leer. `parse_json` da un `Result`, porque el texto puede
no ser JSON correcto:

```rythme
fn guardar(ruta valor) = write_file(ruta to_json(valor))

fn cargar(ruta)
  contenido = read_file(ruta)?
  parse_json(contenido)
end

unwrap(guardar("ada.json" {nombre: "Ada" notas: [17 19]}))

match cargar("ada.json")
  Ok(alumno) -> print("{alumno.nombre} tiene {len(alumno.notas)} notas.")
  Err(e) -> print("Problema: {e}")
end

print(parse_json("no es json") |> is_err)
```

```sortie
Ada tiene 2 notas.
true
```

`guardar` da el `Result` de `write_file`. `unwrap` lo abre: si la escritura ha fallado, el
programa se detiene en lugar de leer un archivo antiguo.

> **Consejo:** `to_json(valor 2)` escribe un elemento por línea, con una sangría de
> 2 espacios: el archivo es más fácil de leer para una persona.

## Hacer varias cosas a la vez

Una página web, un archivo grande, otro programa: a menudo se espera. Una
función `async fn` da enseguida una **tarea**, que trabaja aparte. `await`
espera su resultado, y `await_all` los de toda una lista:

```rythme
async fn cocina(plato segundos)
  sleep(segundos)
  "{plato}: listo"
end

platos = await_all([cocina("sopa" 0.2) cocina("tarta" 0.1)])
print(platos)
```

```sortie
["sopa: listo" "tarta: listo"]
```

Las dos esperas se hacen juntas: 0,2 segundos en total, no 0,3.

¿Y si tarda demasiado? `await_for` pone un **límite de tiempo**: `Ok(resultado)`,
o `Err(mensaje)`, y la tarea se detiene. `await_first` toma la **primera**
respuesta y detiene las demás. `cancel(tarea)` detiene una tarea.

```rythme
async fn cocina(plato segundos)
  sleep(segundos)
  plato
end

match await_for(cocina("asado" 5) 0.1)
  Ok(plato) -> print("Aquí está: {plato}")
  Err(_) -> print("Demasiado largo, da igual")
end
print(await_first([cocina("pizza" 3) cocina("ensalada" 0.1)]))
```

```sortie
Demasiado largo, da igual
ensalada
```

Una tarea también puede dar valores **uno por uno**, mientras trabaja, por un
**canal**. `channel()` lo crea, `send` pone un valor en él, `for ... in` los
toma uno tras otro, y `close` dice que se acabó:

```rythme
async fn cocina(salida)
  for plato in ["sopa" "tarta" "café"] do
    sleep(0.05)
    send(salida plato)
  end
  close(salida)
end

platos = channel()
cocina(platos)
for plato in platos do print("A la mesa: {plato}")
```

```sortie
A la mesa: sopa
A la mesa: tarta
A la mesa: café
```

> **Atención:** sin `close`, el bucle esperaría siempre la continuación. Rythme
> se da cuenta cuando ninguna tarea puede enviar más: se detiene y lo dice.

## Errores frecuentes

### Calcular con lo que escribe el usuario

```rythme norun
edad = input("¿Tu edad? ")
print("Dentro de diez años: {edad + 10}")
```

```text
¿Tu edad? 30
Dentro de diez años: 3010
```

Ningún mensaje, ¡pero un resultado falso! `input` siempre da un **texto**, aunque
escribas `30`. Entre un texto y un número, `+` no calcula: los pega.

Con otro cálculo, como `*`, Rythme se niega, incluso antes de hacer la pregunta:

```rythme norun
edad = input("¿Tu edad? ")
print("El doble: {edad * 2}")
```

```text
error[E005]: no se puede usar `*` con Text y Int
 --> main.ry:2:24
  |
2 | print("El doble: {edad * 2}")
  |                        ^ Text * Int 2
  |
  = ayuda: convierte antes el texto en número, con `int(t)` o `float(t)`
  = ayuda: para repetir un texto o una lista, usa `repeat(x n)`
  = más sobre este error: `rythme explain E005`
```

En los dos casos, lee primero el número con `parse_int`, como en
[leer del teclado](#leer-del-teclado-con-input).

### Olvidar que read_file da un Result

```rythme norun
write_file("compras.txt" "pan\nleche")
contenido = read_file("compras.txt")
print(lines(contenido))
```

```text
error[E005]: `lines` espera un texto como argumento 1, pero recibió un valor de tipo Result
 --> main.ry:3:13
  |
3 | print(lines(contenido))
  |             ^^^^^^^^^ tipo de valor incorrecto
  |
  = ayuda: un Result es `Ok(valor)` o `Err(motivo)`: `unwrap_or(contenido "")` toma el valor, o `""` si algo falló (`match` trata los dos casos)
  = ayuda: uso: `lines(text)`
  = más sobre este error: `rythme explain E005`
```

`contenido` es `Ok("pan\nleche")`, no el texto en sí: la lectura podría
haber fallado. Abre el `Result` con `match`, `unwrap_or("")`, o `?` dentro de
una función.

### Equivocarse de separador

```rythme norun
linea = "Ada;17"
[nombre nota] = split(linea ",")
print(nombre nota)
```

```text
error[E006]: el valor List ["Ada;17"] no encaja con este patrón
 --> main.ry:2:1
  |
2 | [nombre nota] = split(linea ",")
  | ^^^^^^^^^^^^^
  |
  = ayuda: usa `match` para tratar las distintas formas posibles de un valor
  = más sobre este error: `rythme explain E006`
```

La línea está separada por `;`, no por `,`: `split` da un solo
trozo, y `[nombre nota]` espera dos. Mira tu archivo y
escribe `split(linea ";")`.

## Ponte a prueba

**Pregunta 1:** ¿cuál es la diferencia entre `write_file` y
`append_file`?

> **Respuesta**
>
> `write_file` reemplaza todo el contenido del archivo; `append_file` añade
> al final, sin borrar lo que ya hay.

**Pregunta 2:** ¿qué da `read_file("ausente.txt")` si el archivo no
existe?

> **Respuesta**
>
> `Err("archivo no encontrado: ausente.txt")`. El programa no se detiene:
> te toca a ti tratar este caso.

**Pregunta 3:** el programa `notas.ry` se ejecuta con
`rythme run notas.ry mates 2024`. ¿Cuánto vale `args()`?

> **Respuesta**
>
> `["mates" "2024"]`: una lista de textos, sin el nombre del archivo.

## En resumen

- `input("pregunta ")` lee una línea del teclado, siempre en forma de
  texto; `args()` da las palabras de la línea de comandos.
- `write_file` reemplaza el contenido de un archivo, `append_file` añade al
  final, `file_exists` dice si existe.
- `copy_file`, `move_file` y `find_files` copian, mueven y encuentran archivos.
- `read_file` da un `Result`: `Ok(contenido)` o `Err(mensaje)`. Dentro de una
  función, `?` pasa el error.
- Para procesar un archivo, se corta con `lines`, y luego `split` para las
  columnas de un CSV.
- `to_json` y `parse_json` escriben y vuelven a leer datos en JSON.
- `async fn` lanza una tarea aparte; `await_all`, `await_for` y `await_first`
  esperan sus resultados. Un canal (`channel`, `send`,
  `close`) da sus valores uno por uno.

Siguiente: [datos JSON](formats.md)
