# 🧭 Plan maestro 00 — Base del proyecto, analizador léxico y motor de reglas de sonorización

Primer plan: crea el esqueleto, el analizador de código y el motor que decide **qué sonido corresponde a cada token**, con las tres prioridades (valor exacto, término/categoría, por defecto). Sin esto, nada de lo demás tiene sentido.

## Prompt

Actúa como ingeniero de software senior especializado en Rust, procesamiento de lenguajes y sistemas de reglas configurables. Desarrolla y mantén `codetune`, una aplicación CLI en Rust que lee código fuente como texto y lo convierte, en etapas, en música instrumental. Esta primera entrega construye el esqueleto del proyecto y el **motor de sonorización de tokens**.

### Objetivo de esta entrega

Dado un archivo de código en cualquier lenguaje, producir una secuencia ordenada de **eventos sonoros abstractos** (sin audio todavía): para cada token, un evento con `{ pitch_hint, duration_hint, velocity_hint, timbre_hint, tags }`, resuelto por un motor de reglas con tres niveles de prioridad.

### Análisis del código fuente (nunca se ejecuta)

- Tokenización léxica propia y ligera por familias de lenguaje (C-like, Python-like, Rust, genérico) que identifica: palabras clave, identificadores, operadores, literales (número, cadena, booleano, nulo), comentarios, delimitadores (`{ } ( ) [ ]`), y estructura básica (indentación o llaves, saltos de línea).
- Si está disponible, modo opcional con `tree-sitter` para un análisis sintáctico real por lenguaje (detecta funciones, bucles, condicionales, clases) usado en los planes A y B; el modo léxico simple siempre funciona como respaldo sin esa dependencia.
- Nunca interpreta, importa ni evalúa el archivo; solo lo lee como texto con un límite de tamaño configurable (aviso si se supera).

### Motor de reglas de sonorización

1. **Regla por valor exacto:** coincide con el texto literal de un token (`"TODO"`, `"42"`, `"fn"` como identificador específico, etc.). Máxima prioridad.
2. **Regla por término/categoría:** coincide con la categoría léxica o palabras clave de un lenguaje (`keyword:if`, `operator:+`, `literal:number`, `literal:string`, `comment`, `identifier`). Prioridad media.
3. **Regla por defecto:** una por cada categoría léxica, siempre presente, nunca puede faltar (el motor valida al cargar que exista un valor por defecto para toda categoría conocida).
4. Resolución determinista: para cada token se evalúan en ese orden; la primera regla que coincide gana; si ninguna regla de usuario coincide, se usa el valor por defecto incorporado.

### Formato de configuración de reglas

- Archivo `codetune.toml` (o `.json`) en la raíz del proyecto del usuario, con tres secciones `[by_value]`, `[by_term]`, `[defaults]`, cada entrada mapeando a un `SoundSpec` abstracto (no todavía a un sintetizador concreto): altura relativa o nota, duración relativa, intensidad, un "timbre" simbólico (nombre libre que las capas siguientes interpretan) y etiquetas libres.
- Validación de esquema con mensajes claros (`E_RULE_SCHEMA`, `E_DUPLICATE_RULE`, `E_UNKNOWN_CATEGORY`), y un modo `codetune rules check` que valida sin generar nada.
- Perfiles incluidos por defecto (al menos 2) que el usuario puede usar tal cual o copiar y editar (`codetune rules scaffold`).

### API del núcleo (`codetune-core`, sin dependencias de audio)

```rust
pub fn tokenize(source: &str, lang: Lang) -> Vec<Token>;
pub fn load_rules(path: &Path) -> Result<RuleSet, RuleError>;
pub fn resolve(tokens: &[Token], rules: &RuleSet) -> Vec<SoundEvent>; // determinista
```

Todo puro y testeable sin tocar disco salvo en `load_rules`.

### CLI mínima de esta entrega

- `codetune analyze <archivo> [--lang auto|...] [--rules codetune.toml] --json` imprime los eventos resueltos en JSON, para depuración y para las siguientes entregas.
- `codetune rules check` / `codetune rules scaffold`.
- Subcomandos con `clap`, errores por `stderr`, códigos de salida estándar.

### Estructura de repositorio

```
codetune/
├── crates/
│   ├── core/        # tokenizer, motor de reglas (esta entrega)
│   ├── theory/       # plan A
│   ├── synth/         # plan A
│   ├── arrange/       # plan B
│   └── cli/           # plan C
├── rules/              # perfiles de reglas por defecto
├── examples/
├── start.sh  clean.sh
└── ...
```

### Validación y entrega

- Pruebas unitarias: tokenización de 3 familias de lenguaje con casos de borde (comentarios anidados, cadenas con escapes, números con guion bajo), resolución de prioridad (valor gana a término, término gana a defecto), detección de reglas duplicadas o de categoría desconocida, determinismo (misma entrada dos veces → mismo JSON).
- `cargo test --locked`, `cargo fmt --check`, `cargo clippy --locked -- -D warnings`.
- Resume archivos creados, comprobaciones ejecutadas y limitaciones (por ejemplo, qué lenguajes cubre el tokenizador simple).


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
