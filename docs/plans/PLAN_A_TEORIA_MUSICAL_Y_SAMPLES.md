# 🧭 Plan maestro A — Teoría musical y síntesis de samples

Convierte los eventos abstractos del plan 00 en **notas reales dentro de una escala/acorde** y en **audio renderizado** (samples individuales), usando síntesis por software ligera. Depende del plan 00.

## Prompt

Actúa como ingeniero de software senior especializado en Rust, DSP y teoría musical computacional. Construye las crates `codetune-theory` y `codetune-synth`: la primera traduce eventos abstractos a notas musicalmente coherentes; la segunda las sintetiza en audio real, sin samples grabados por defecto.

### Objetivo de esta entrega

Dado `Vec<SoundEvent>` (del plan 00) y una configuración musical (tonalidad, escala, tempo, compás), producir `Vec<NoteEvent>` cuantizados a una escala y después renderizarlos como **samples individuales** (un archivo o buffer corto por evento o por grupo de eventos) en WAV, con instrumentos sintetizados simples.

### Capa de teoría musical (`codetune-theory`)

- Usa `tunes` como motor principal (escalas, acordes, progresiones, DSL de composición) o, si se prefiere una dependencia más pequeña, `rust-music-theory`/`harmonia` solo para primitivas (nota, escala, acorde, intervalo) construyendo la cuantización a mano; documenta la elección y el porqué.
- Cuantización: cada `SoundEvent.pitch_hint` (un valor relativo, no una nota) se mapea al grado más cercano de la **escala activa** (configurable: mayor, menor natural, modos, pentatónica, blues, etc.) en la **tonalidad activa**; `duration_hint` se cuantiza a subdivisiones del compás (negra, corchea, tresillo) según el tempo configurado.
- Progresión armónica: por defecto, una progresión diatónica simple derivada de la tonalidad (por ejemplo I–V–vi–IV) que se recorre a medida que avanzan los eventos; cada nota cuantizada respeta el acorde vigente en ese punto (tonos del acorde en tiempos fuertes, tonos de paso permitidos en tiempos débiles).
- Ritmo: el `duration_hint` y la densidad de tokens de una línea influyen en la subdivisión rítmica (líneas con muchos tokens cortos → notas más rápidas), con un límite configurable para evitar saturación.
- Todo parametrizable desde `codetune.toml` (`key`, `scale`, `tempo`, `time_signature`, `progression`) con valores por defecto sensatos y validados.

### Capa de síntesis (`codetune-synth`)

- Motor de síntesis en Rust puro, sin samples de audio por defecto: osciladores básicos (seno, cuadrada, diente de sierra, triángulo) combinables en síntesis **FM simple** y **aditiva**, con envolvente ADSR y, opcionalmente, un modelo Karplus-Strong para timbres tipo cuerda pulsada — usa `fundsp` para construir el grafo de procesamiento si encaja bien, o impleméntalo a mano si se prefiere evitar la dependencia; documenta la elección.
- Cada `timbre_hint` simbólico del plan 00 se mapea a un **preset de instrumento** (nombre, forma de onda u operador FM, envolvente, filtro); varios presets incluidos por defecto (al menos: "lead" tipo onda cuadrada 8-bit, "pad" FM suave, "pluck" Karplus-Strong, "bass" onda de sierra filtrada), igual de intercambiables que los presets de SONIFYSYS.
- Render de cada `NoteEvent` a un buffer de audio en memoria (`f32`, frecuencia de muestreo configurable, por defecto 44 100 Hz), con mezcla simple si hay solapamiento, limitador suave para evitar *clipping*, y exportación opcional a WAV (`hound`) por evento (`samples/<n>.wav`) y como un solo archivo concatenado.
- Todo el proceso es **offline y sin dependencia de hardware de audio**: no requiere `cpal` en esta entrega (eso es del plan C, para el modo en vivo).
- Rendimiento: preasignar buffers, evitar asignaciones en el bucle de síntesis, medir con `criterion` el tiempo de renderizar N eventos y publicar el resultado.

### API objetivo

```rust
pub fn quantize(events: &[SoundEvent], cfg: &MusicConfig) -> Vec<NoteEvent>;
pub fn render_sample(note: &NoteEvent, instrument: &Instrument, sr: u32) -> Vec<f32>;
pub fn render_all(notes: &[NoteEvent], cfg: &MusicConfig) -> AudioBuffer;
```

### CLI de esta entrega

- `codetune sample <archivo> --key C --scale major --tempo 120 -o output/samples/` genera un WAV por evento (o agrupado, con `--group-by line|function`).
- Barra de progreso (`indicatif`) durante el render; mensajes a `stderr` ante error; no sobrescribe sin `--force`.

### Validación y entrega

- Pruebas unitarias: cuantización a una escala conocida da las notas esperadas, respeto del acorde vigente, instrumentos producen el buffer de longitud esperada, determinismo (mismo evento + mismo instrumento → mismo buffer, comparado por hash).
- Benchmark de referencia con `criterion` (por ejemplo, 1000 eventos) y publicación de tiempo y pico de RAM.
- `cargo test --locked`, `cargo fmt --check`, `cargo clippy --locked -- -D warnings`.
- Resume archivos, comprobaciones, rendimiento medido y limitaciones (por ejemplo, qué modos/escalas están implementados aún).

### Fuentes

- `tunes`: https://docs.rs/tunes · `rust-music-theory`: https://docs.rs/rust-music-theory · `harmonia`: https://docs.rs/harmonia
- `fundsp`: https://docs.rs/fundsp · `hound`: https://docs.rs/hound · `criterion`: https://docs.rs/criterion
- Síntesis Karplus-Strong: https://ccrma.stanford.edu/~jos/pasp/Karplus_Strong_Algorithm.html
- Escalas y modos: https://en.wikipedia.org/wiki/Mode_(music)

### Modos de trabajo: Docker o local (igual contrato que en los demás planes de este estilo)

`start.sh --mode docker|local|auto`. **Docker:** imagen multi-etapa (builder musl + runtime mínima), sin red en ejecución, `--read-only`, `--cap-drop=ALL`, montajes de solo lectura para el código a sonificar y de escritura para `output/`; necesita pasar el dispositivo de audio (`--device /dev/snd` en Linux) solo si se pide reproducción en vivo, nunca para renderizar a archivo. **Local:** `preflight.sh` comprueba Rust, el target elegido, un backend de audio del sistema (ALSA/PulseAudio/PipeWire en Linux, CoreAudio en macOS, WASAPI en Windows) solo si se usa reproducción en vivo, y espacio en disco; todo instalable sin `sudo` y dentro del proyecto (`.local/`). `--offline` con `cargo vendor` para compilar sin red una vez descargadas las dependencias.

### Aislamiento, ligereza y rendimiento (requisito central de esta app)

- Objetivo explícito: **CPU y RAM mínimas, cero GPU, arranque instantáneo**. Presupuesto medido y publicado: pico de RSS y uso de CPU durante un render de referencia (por ejemplo 60 s de audio a 44.1 kHz estéreo), documentado en `docs/PERFORMANCE.md` con el método para reproducirlo.
- Todo determinista por defecto: misma entrada (código + semilla) produce exactamente el mismo audio byte a byte, para que se pueda probar con pruebas de regresión binarias (snapshot de WAV o de su hash).
- Render **fuera de tiempo real** (más rápido que tiempo real, sin backend de audio) como modo por defecto; reproducción en vivo (tiempo real con `cpal`) es un modo aparte y opcional.
- Sin `unsafe` salvo que una dependencia de audio lo exija de forma documentada y aislada en un módulo; sin asignar memoria en el bucle de síntesis caliente (preasigna buffers); perfila con un caso de referencia antes de optimizar (ver tu propio pack `performance-optimization` si ya existe en el proyecto).
- Compilación aislada, estática donde el target lo permita, con LTO y `codegen-units = 1` en `release`; nada se escribe fuera del proyecto.

### Seguridad y restricciones

- La app **lee** código fuente como texto, nunca lo ejecuta, importa ni evalúa: el análisis léxico/estructural es el único tratamiento permitido sobre el archivo de entrada.
- Rutas tratadas como no confiables, sin seguir symlinks fuera de `input/`/`output/`, sin sobrescribir salidas existentes sin confirmación o `--force`.
- Sin telemetría ni red en tiempo de ejecución (salvo instalación de dependencias en `start.sh`).
- Códigos de salida estándar: `0` éxito, `1` error de operación, `2` uso incorrecto, `3` herramientas faltantes, `130` cancelación.

### Librerías recomendadas (confirmadas por búsqueda; revisa versión y licencia antes de fijar)

| Crate | Para qué | Fuente |
| --- | --- | --- |
| `cpal` | Salida de audio multiplataforma (modo en vivo) | https://docs.rs/cpal |
| `hound` | Leer/escribir WAV sin dependencias pesadas | https://docs.rs/hound |
| `fundsp` | DSP funcional: osciladores, filtros, envolventes, efectos, compilado a un grafo eficiente | https://docs.rs/fundsp |
| `tunes` | Teoría musical + síntesis (FM, granular, Karplus-Strong, wavetable) + DSL de composición en Rust puro | https://docs.rs/tunes |
| `rust-music-theory` o `harmonia` | Primitivas de teoría musical (notas, escalas, acordes, progresiones) si no se usa `tunes` completo | https://docs.rs/rust-music-theory · https://docs.rs/harmonia |
| `midly` | Exportar MIDI opcional | https://docs.rs/midly |
| `tree-sitter` (opcional, por lenguaje) | Análisis estructural real del código en vez de solo léxico | https://docs.rs/tree-sitter |
| `clap`, `dialoguer`, `indicatif`, `console`, `ctrlc`, `anyhow`/`thiserror`, `tempfile` | Igual que en los demás planes CLI de este estilo | ver planes anteriores |
| `criterion` (dev) | Benchmarks del motor de síntesis | https://docs.rs/criterion |

### Validación y entrega (aplica a todas las partes)

- `cargo test --locked`, `cargo fmt --check`, `cargo clippy --locked -- -D warnings`, `cargo bench` para el caso de referencia, `bash -n start.sh clean.sh`.
- Pruebas de regresión por hash de audio (mismo código + semilla → mismo hash) y de que un cambio deliberado de mapeo cambia el hash.
- No debilitar pruebas para ocultar fallos. Resumir archivos cambiados, comprobaciones ejecutadas, consumo medido de CPU/RAM y limitaciones pendientes.
