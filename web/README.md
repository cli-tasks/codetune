# codetune web

Interfaz local en React sobre el motor Rust de `codetune`. El navegador envía el
código como texto a un servidor Axum local; el análisis, el render WAV y el MIDI
ocurren en la misma máquina.

## Stack

- React 19 + TypeScript + Vite 8.
- Tailwind CSS v4 con tokens propios en `src/index.css`.
- Radix UI (select/slider), CodeMirror (editor), wavesurfer.js (forma de onda),
  Motion (transiciones) y Sonner (avisos).
- Space Grotesk + JetBrains Mono desde Fontsource.

## Scripts

```bash
npm ci
npm run dev        # Vite en 5173; /api se proxya a 127.0.0.1:8787
npm run typecheck  # tsc --noEmit
npm run build      # typecheck + build de producción en dist/
npm run preview
```

Para desarrollo hacen falta dos procesos:

```bash
cargo run -p codetune-server
cd web && npm run dev
```

Para servir el build desde el propio servidor:

```bash
./start.sh --web
# http://127.0.0.1:8787
```

`./web.sh` sigue disponible como wrapper de `./start.sh --web`.

## Estructura

- `src/App.tsx`: estado, llamadas a la API, atajos y orquestación.
- `src/components/`: editor, controles, análisis, reproductor y UI base.
- `src/lib/api.ts`: cliente de `/api` y descargas.
- `src/lib/types.ts`: contratos compartidos con el servidor.
- `src/lib/utils.ts`: formato, colores y helpers.
- `src/index.css`: design system, fuentes, progress, scrollbars y motion.

Los endpoints y límites están documentados en el README principal. El servidor
sirve `web/dist` como SPA y expone la API en `/api/*`.
