# 🧭 Plan maestro B — Bases (loops) derivadas de la estructura del código y arreglo final

Sube del "sample individual" a la "base" (patrón en loop) y de ahí a la "música completa" con secciones, usando la **estructura** del código (bloques, bucles, funciones), no solo su secuencia de tokens. Depende de los planes 00 y A.

## Prompt

Actúa como ingeniero de software senior especializado en Rust, composición algorítmica y estructuras de secuenciación. Construye la crate `codetune-arrange`, que agrupa los `NoteEvent` del plan A en **patrones repetibles (bases)** y los organiza en un **arreglo completo** con secciones, siguiendo la estructura del código fuente.

### Objetivo de esta entrega

Dado el análisis estructural del código (del tokenizador simple o, si está disponible, de `tree-sitter`) y los `NoteEvent` ya cuantizados, producir: (a) un conjunto de **bases** (patrones cortos en loop: rítmica, bajo, acorde) derivadas de construcciones repetidas del código, y (b) un **arreglo** final (secuencia de secciones: intro, verso-equivalente, puente, final) derivado de la estructura de alto nivel (funciones, módulos, bloques `main`), siempre instrumental.

### De la estructura del código a las bases

- **Bucles → patrones rítmicos en loop:** un `for`/`while`/`loop` detectado se convierte en una base de batería o percusión sintetizada (no se necesitan samples de batería grabados: usar ruido filtrado y clics cortos sintetizados para "kick/snare/hihat") cuya duración de loop corresponde al cuerpo del bucle; anidamiento de bucles añade capas (poliritmia simple, con límite configurable).
- **Condicionales → variación:** un `if`/`else` detectado introduce una variación de la base (fill, cambio de un parámetro del filtro o de la nota de bajo) en el punto correspondiente, para que la música "respire" con la lógica del código sin perder el pulso.
- **Funciones/bloques → acordes sostenidos o bajo:** la firma y el cuerpo de una función generan una base armónica (acorde sostenido o línea de bajo) que dura mientras "ocurre" esa función en el recorrido del archivo.
- **Anidamiento/indentación → densidad:** mayor profundidad de anidamiento incrementa la densidad rítmica o el número de voces simultáneas, con un techo configurable para no saturar ni disparar el uso de CPU.
- Sin análisis estructural disponible (solo tokenizador simple), aplica una heurística de respaldo basada en bloques delimitados por llaves/indentación y documenta la diferencia de calidad frente al modo con `tree-sitter`.

### De las bases al arreglo final

- Cada **módulo o archivo** se convierte en una **sección** (intro, cuerpo, final) según su posición y tamaño; la función `main`/punto de entrada, si existe, se destaca como clímax o cierre.
- Transiciones entre secciones: cambios de acorde o de base preparados con un compás de transición (por ejemplo, silencio parcial o redoble sintetizado), nunca cortes abruptos.
- Mezcla final: niveles relativos por capa (ritmo, bajo, armonía, melodía) configurables, con un limitador maestro para evitar *clipping*; exportación a un único WAV y, opcionalmente, a `midly` (MIDI) para quien quiera abrirlo en un DAW.
- Duración total objetivo configurable (p. ej. "comprime a 90 segundos" o "una pasada completa sin límite"), con un algoritmo de muestreo de eventos que preserva la estructura cuando hay que recortar.

### API objetivo

```rust
pub fn build_bases(structure: &CodeStructure, notes: &[NoteEvent], cfg: &ArrangeConfig) -> Vec<Base>;
pub fn build_arrangement(bases: &[Base], structure: &CodeStructure, cfg: &ArrangeConfig) -> Arrangement;
pub fn render_arrangement(arr: &Arrangement, cfg: &MusicConfig) -> AudioBuffer;
```

### CLI de esta entrega

- `codetune base <archivo> --loop-bars 4 -o output/bases/` genera las bases por separado (para revisarlas sueltas).
- `codetune compose <archivo> --duration 90s -o output/music.wav [--midi output/music.mid]` genera la pieza completa.
- Progreso por etapas (`analizando estructura` → `generando bases` → `armando arreglo` → `renderizando`), con `indicatif`.

### Validación y entrega

- Pruebas unitarias: un bucle simple produce una base en loop con la duración esperada; anidamiento de dos niveles añade exactamente una capa adicional (no una explosión combinatoria); una función vacía no rompe el arreglo; el recorte a una duración objetivo conserva al menos una sección de cada tipo cuando es posible.
- Prueba de regresión: el mismo archivo de ejemplo con la misma configuración produce el mismo hash de audio en ejecuciones repetidas.
- Caso de ejemplo end-to-end: un archivo de código de referencia (~100-300 líneas) incluido en `examples/`, documentado con el resultado esperado (duración, número de secciones) para usarlo como humo en CI.
- `cargo test --locked`, `cargo fmt --check`, `cargo clippy --locked -- -D warnings`, benchmark de referencia con `criterion` para el caso de ejemplo (tiempo y pico de RAM).
- Resume archivos, comprobaciones, rendimiento medido y limitaciones (por ejemplo, lenguajes sin soporte de `tree-sitter` en esta entrega, o límites de polifonía).

### Fuentes

- `tree-sitter` (análisis estructural por lenguaje): https://tree-sitter.github.io/tree-sitter/
- `midly` (exportación MIDI): https://docs.rs/midly
- Síntesis de percusión por ruido filtrado (referencia conceptual): https://www.soundonsound.com/techniques/synthesizing-drums
- Formas musicales y estructura de secciones (referencia conceptual, no copiar texto): https://en.wikipedia.org/wiki/Musical_form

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
