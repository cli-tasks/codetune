# 🧭 Plan maestro C — CLI interactiva, modo en vivo, rendimiento y publicación

Cierra el proyecto: experiencia de usuario, modo de reproducción en tiempo real opcional, verificación formal de que la app es ligera, y el empaquetado con `start.sh`/`clean.sh` autónomos. Depende de los planes 00, A y B.

## Prompt

Actúa como ingeniero de software senior especializado en Rust, ergonomía de CLI y rendimiento. Construye la crate `codetune-cli` que une todo lo anterior en una experiencia interactiva, añade un modo de reproducción en vivo opcional con `cpal`, verifica el presupuesto de rendimiento y deja el proyecto listo para instalarse y publicarse de forma autónoma.

### Objetivo de esta entrega

Una CLI con menú interactivo y subcomandos equivalentes que recorra las cuatro capas (sonidos puntuales, samples, bases, música completa), permita elegir perfil de reglas, tonalidad/escala/tempo e instrumentos, reproduzca en vivo si se pide, y se instale con `start.sh` y se limpie con `clean.sh`, igual de autónomos que en los demás proyectos de este estilo.

### Experiencia de uso

- Banner y menú interactivo (`dialoguer`) navegable con `↑`/`↓`, `Enter`, `Esc`: elegir archivo de `input/`, elegir capa de salida (sonido/sample/base/música), elegir o editar perfil de reglas, configurar tonalidad/escala/tempo/duración, elegir instrumentos por `timbre_hint`, renderizar a `output/` o reproducir en vivo.
- Subcomandos equivalentes para uso no interactivo: `analyze`, `sample`, `base`, `compose`, `play` (en vivo), `rules`, todos con `--help`, `--json` donde aplique, `--seed` para reproducibilidad explícita.
- Barra de progreso o spinner reales durante el render (no estimados): basados en el número de eventos procesados, con ETA.
- Mensajes de éxito con la ruta del archivo creado, duración y tamaño; errores siempre por `stderr` con código de salida ≠ 0.
- Cancelación limpia con `Ctrl+C` (`ctrlc`): detiene el render o la reproducción en vivo, borra archivos parciales (`.part`) y restaura la terminal.

### Modo en vivo (opcional, aparte del render por defecto)

- `codetune play <archivo> [...]` reproduce con `cpal` en tiempo real, generando el audio según se analiza el archivo (streaming de buffers, sin acumular todo en memoria).
- Declarar explícitamente en la documentación que este modo **sí** depende de un backend de audio del sistema, a diferencia del render a archivo; `preflight.sh` solo exige ese backend cuando se usa este modo.
- Control básico durante la reproducción: pausar/reanudar, detener, bajar/subir volumen maestro.

### Verificación de ligereza (requisito explícito del proyecto)

- `codetune bench` ejecuta el caso de referencia de `examples/` y reporta: tiempo total, tiempo de CPU, pico de RSS, y los compara contra un umbral configurable en `docs/PERFORMANCE.md`; falla con código ≠ 0 si se excede, para usarlo en CI como guardia de regresión de rendimiento.
- Documentar en el mismo archivo el tamaño del binario compilado (`release`, con y sin símbolos) y el conjunto de dependencias final con su peso aproximado.

### `start.sh` y `clean.sh` (igual exigencia que en los demás proyectos CLI de este estilo)

- `start.sh --mode docker|local|auto`: en Docker, construye una imagen mínima con el binario estático (sin FFmpeg ni nada pesado: aquí lo único "pesado" es la propia toolchain de Rust al compilar, no una dependencia externa binaria); en local, un `preflight.sh` que comprueba Rust, el target y, solo si se usará `play`, el backend de audio del sistema.
- Indicador de una sola línea por fase, sin tocar nada fuera del proyecto, sin `sudo`.
- `clean.sh --outputs --build --cache --docker --all`, con confirmación para lo destructivo y `--dry-run`, preservando siempre `input/` y los archivos de reglas del usuario.

### Documentación y publicación

- `README.md`/`README.es.md`: qué hace la app, ejemplo de 1 minuto, cómo editar un perfil de reglas, diferencia entre las cuatro capas, tabla de instrumentos/presets disponibles, modo en vivo vs render, límites conocidos (lenguajes soportados, polifonía máxima).
- Publicación en crates.io con `cargo publish --dry-run` verificado, versión de la especificación de reglas documentada, `CHANGELOG.md` con SemVer.
- Un pequeño sitio o sección con 2-3 ejemplos de audio generados a partir de archivos de código reales conocidos (por ejemplo, un algoritmo clásico), con el código fuente usado junto a cada ejemplo para que sea reproducible.

### Validación y entrega

- Pruebas de integración de extremo a extremo con `assert_cmd` para `analyze`, `sample`, `base`, `compose` sobre el archivo de `examples/`, comparando hashes de salida para verificar determinismo.
- `codetune bench` ejecutado en CI con el umbral de rendimiento como *gate*.
- `cargo test --locked`, `cargo fmt --check`, `cargo clippy --locked -- -D warnings`, `cargo publish --dry-run`, `bash -n start.sh clean.sh` y `shellcheck` si está disponible.
- Resume archivos, comprobaciones, cifras de rendimiento medidas y limitaciones pendientes; no declares "ligero y veloz" sin los números que lo respalden.

### Fuentes

- `cpal` (audio en vivo multiplataforma): https://docs.rs/cpal
- `clap`, `dialoguer`, `indicatif`, `console`, `ctrlc`: ver tabla de librerías común a estos planes
- `assert_cmd`: https://docs.rs/assert_cmd
- Publicar en crates.io: https://doc.rust-lang.org/cargo/reference/publishing.html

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
