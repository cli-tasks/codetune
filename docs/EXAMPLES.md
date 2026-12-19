# Ejemplos de audio

Tres piezas reproducibles a partir de código real. Todas usan el perfil
embebido `default` (Do menor, 120 BPM, semilla 1) y el render por defecto
(sin backend de audio).

```bash
cargo build --release --locked -p codetune-cli
bash examples/generate.sh
```

El script escribe `output/examples/*.wav` y `*.mid`. Esos archivos no se
versionan: se regeneran byte a byte con el mismo comando.

| Ejemplo | Fuente | Duración pedida | Audio | Hash |
| --- | --- | ---: | ---: | --- |
| Referencia | [`examples/reference.rs`](../examples/reference.rs) | 20s | 21.0s | `787dcd7ebbec3861` |
| FizzBuzz | [`examples/fizzbuzz.py`](../examples/fizzbuzz.py) | 12s | 4.5s | `0700c60593b751e2` |
| Bubble sort | [`examples/bubble_sort.c`](../examples/bubble_sort.c) | 12s | 13.0s | `375178136dedc791` |

El hash lo imprime `compose` al terminar. Dos ejecuciones con el mismo archivo,
perfil y semilla producen el mismo hash; cambiar `--seed`, `--key` o el perfil
lo cambia. Los hashes de la tabla se midieron con el binario local (glibc); la
imagen Docker usa musl y puede producir otro hash, aunque también estable.

## 1. Referencia: quicksort en Rust

`examples/reference.rs` es el caso de `bench` y de las pruebas de regresión.
Mezcla comentarios, palabras clave, operadores, números y literales.

```bash
codetune compose examples/reference.rs --duration 20s \
  -o output/examples/reference.wav --midi output/examples/reference.mid
codetune analyze examples/reference.rs
```

Es el ejemplo con más capas: 26 secciones y 25 bases para 20 s. Para el caso
completo de rendimiento (60s pedidos, 53s de audio) consulta
[`PERFORMANCE.md`](PERFORMANCE.md).

## 2. FizzBuzz en Python

Código corto con condicionales, bucles y cadenas: genera una pieza breve con
pocas bases.

```bash
codetune compose examples/fizzbuzz.py --duration 12s \
  -o output/examples/fizzbuzz.wav --midi output/examples/fizzbuzz.mid
codetune sample examples/fizzbuzz.py -o output/examples/fizzbuzz-samples
```

La duración pedida es un objetivo: el arreglo cierra en el límite de su última
sección, por eso este ejemplo dura 4.5 s.

## 3. Bubble sort en C

Mezcla tipos, punteros, incrementos y comparaciones; útil para escuchar cómo
cambia el timbre entre categorías (`keyword`, `operator`, `literal:number`).

```bash
codetune compose examples/bubble_sort.c --duration 12s \
  -o output/examples/bubble-sort.wav --midi output/examples/bubble-sort.mid
codetune base examples/bubble_sort.c -o output/examples/bubble-sort-bases
```

## Reproducir en vivo

El render a archivo no necesita audio del sistema. Para escuchar mientras se
analiza, compila la feature `live` y usa `play`:

```bash
cargo build --release --features live -p codetune-cli
./target/release/codetune play examples/fizzbuzz.py
```
