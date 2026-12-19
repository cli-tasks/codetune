import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { Toaster, toast } from "sonner";
import {
  AlertTriangle,
  Command,
  LoaderCircle,
  RefreshCw,
  Sparkles,
  X,
} from "lucide-react";
import {
  analyze,
  compose,
  download,
  getExamples,
  getMeta,
  midi,
} from "./lib/api";
import type {
  AnalyzeResponse,
  ComposeBody,
  Example,
  Language,
  Meta,
  Options,
  Track,
} from "./lib/types";
import { DEFAULT_OPTIONS } from "./lib/types";
import {
  formatDuration,
  shortHash,
  sourceName,
} from "./lib/utils";
import { AnalysisView } from "./components/AnalysisView";
import { ExampleChips } from "./components/ExampleChips";
import { Header } from "./components/Header";
import { Hero } from "./components/Hero";
import { OptionsPanel } from "./components/OptionsPanel";
import { SourcePanel } from "./components/SourcePanel";
import { WaveformPlayer } from "./components/WaveformPlayer";

export default function App() {
  const [meta, setMeta] = useState<Meta | null>(null);
  const [examples, setExamples] = useState<Example[]>([]);
  const [source, setSource] = useState("");
  const [filename, setFilename] = useState("input.txt");
  const [language, setLanguage] = useState<Language>("auto");
  const [options, setOptions] = useState<Options>(DEFAULT_OPTIONS);
  const [analysis, setAnalysis] = useState<AnalyzeResponse | null>(null);
  const [analyzedOptions, setAnalyzedOptions] = useState<Options>(DEFAULT_OPTIONS);
  const [analyzedFilename, setAnalyzedFilename] = useState("");
  const [analyzedLanguage, setAnalyzedLanguage] = useState<Language>("auto");
  const [track, setTrack] = useState<Track | null>(null);
  const [trackOptions, setTrackOptions] = useState<Options | null>(null);
  const [trackSource, setTrackSource] = useState<string | null>(null);
  const [trackFilename, setTrackFilename] = useState<string | null>(null);
  const [trackLanguage, setTrackLanguage] = useState<Language | null>(null);
  const [activeExampleId, setActiveExampleId] = useState<string | null>(null);
  const [analyzing, setAnalyzing] = useState(false);
  const [composing, setComposing] = useState(false);
  const [stage, setStage] = useState(0);
  const [midiLoading, setMidiLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [bootError, setBootError] = useState<string | null>(null);
  const [bootKey, setBootKey] = useState(0);
  const trackRef = useRef<Track | null>(null);

  const byteLength = useMemo(() => new TextEncoder().encode(source).byteLength, [source]);
  const overLimit = byteLength > (meta?.limits.maxSourceBytes ?? Number.POSITIVE_INFINITY);

  useEffect(() => {
    trackRef.current = track;
  }, [track]);

  useEffect(
    () => () => {
      if (trackRef.current) URL.revokeObjectURL(trackRef.current.url);
    },
    [],
  );

  const reportError = useCallback((err: unknown) => {
    const message = err instanceof Error ? err.message : "No se pudo completar la operación.";
    setError(message);
    toast.error(message);
  }, []);

  const clearTrack = useCallback(() => {
    if (trackRef.current) URL.revokeObjectURL(trackRef.current.url);
    trackRef.current = null;
    setTrack(null);
    setTrackOptions(null);
    setTrackSource(null);
    setTrackFilename(null);
    setTrackLanguage(null);
  }, []);

  const runAnalyze = useCallback(
    async (overrides?: {
      source?: string;
      filename?: string;
      language?: Language;
      options?: Options;
    }) => {
      const body: ComposeBody = {
        source: overrides?.source ?? source,
        filename: (overrides?.filename ?? filename).trim() || "input.txt",
        language: overrides?.language ?? language,
        options: overrides?.options ?? options,
      };
      if (!body.source.trim()) {
        toast.error("Pega código o sube un archivo primero.");
        return;
      }
      if (
        meta &&
        new TextEncoder().encode(body.source).byteLength > meta.limits.maxSourceBytes
      ) {
        toast.error(`El código supera el límite de ${(meta.limits.maxSourceBytes / 1024).toFixed(0)} KiB.`);
        return;
      }
      setAnalyzing(true);
      setError(null);
      try {
        const result = await analyze(body);
        setAnalysis(result);
        setAnalyzedOptions(body.options);
        setAnalyzedFilename(body.filename);
        setAnalyzedLanguage(body.language);
      } catch (err) {
        reportError(err);
      } finally {
        setAnalyzing(false);
      }
    },
    [filename, language, meta, options, reportError, source],
  );

  useEffect(() => {
    let cancelled = false;
    async function boot() {
      try {
        const [nextMeta, nextExamples] = await Promise.all([getMeta(), getExamples()]);
        if (cancelled) return;
        setMeta(nextMeta);
        setExamples(nextExamples);
        const nextOptions = { ...DEFAULT_OPTIONS, ...nextMeta.defaults };
        setOptions(nextOptions);
        const first =
          nextExamples.find((example) => example.name === "reference.rs") ??
          nextExamples[0];
        if (first) {
          setSource(first.source);
          setFilename(first.name);
          setLanguage("auto");
          setActiveExampleId(first.id);
          await runAnalyze({
            source: first.source,
            filename: first.name,
            language: "auto",
            options: nextOptions,
          });
        }
      } catch (err) {
        if (cancelled) return;
        setBootError(err instanceof Error ? err.message : "No se pudo conectar con el motor local.");
      }
    }
    void boot();
    return () => {
      cancelled = true;
    };
  }, [bootKey]);

  useEffect(() => {
    if (!composing) {
      setStage(0);
      return;
    }
    const id = window.setInterval(() => setStage((value) => value + 1), 420);
    return () => window.clearInterval(id);
  }, [composing]);

  const composeWith = useCallback(
    async (nextOptions: Options) => {
      const body: ComposeBody = {
        source,
        filename: filename.trim() || "input.txt",
        language,
        options: nextOptions,
      };
      if (!body.source.trim()) {
        toast.error("Pega código o sube un archivo primero.");
        return;
      }
      if (
        meta &&
        new TextEncoder().encode(body.source).byteLength > meta.limits.maxSourceBytes
      ) {
        toast.error(`El código supera el límite de ${(meta.limits.maxSourceBytes / 1024).toFixed(0)} KiB.`);
        return;
      }
      setComposing(true);
      setError(null);
      try {
        const result = await compose(body);
        if (trackRef.current) URL.revokeObjectURL(trackRef.current.url);
        const nextTrack = { ...result, url: URL.createObjectURL(result.blob) };
        trackRef.current = nextTrack;
        setTrack(nextTrack);
        setTrackOptions(nextOptions);
        setTrackSource(body.source);
        setTrackFilename(body.filename);
        setTrackLanguage(body.language);
        toast.success("Pieza lista", {
          description: `${formatDuration(Number(result.meta.duration))} · ${shortHash(result.meta.hash)}`,
        });
      } catch (err) {
        reportError(err);
      } finally {
        setComposing(false);
      }
    },
    [filename, language, meta, reportError, source],
  );

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      if (!(event.metaKey || event.ctrlKey) || event.key !== "Enter") return;
      event.preventDefault();
      if (event.shiftKey) {
        void composeWith(options);
      } else {
        void runAnalyze();
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [composeWith, options, runAnalyze]);

  async function handleFile(file: File) {
    if (!meta) return;
    if (file.size > meta.limits.maxSourceBytes) {
      toast.error(`El archivo supera el límite de ${(meta.limits.maxSourceBytes / 1024).toFixed(0)} KiB.`);
      return;
    }
    try {
      const text = await file.text();
      setSource(text);
      setFilename(file.name);
      setLanguage("auto");
      setActiveExampleId(null);
      setAnalysis(null);
      clearTrack();
      await runAnalyze({
        source: text,
        filename: file.name,
        language: "auto",
        options,
      });
    } catch (err) {
      reportError(err);
    }
  }

  function handleExample(example: Example) {
    setSource(example.source);
    setFilename(example.name);
    setLanguage("auto");
    setActiveExampleId(example.id);
    setAnalysis(null);
    clearTrack();
    void runAnalyze({
      source: example.source,
      filename: example.name,
      language: "auto",
      options,
    });
  }

  function handleSourceChange(next: string) {
    setSource(next);
    setActiveExampleId(null);
    setError(null);
  }

  function handleFilenameChange(next: string) {
    setFilename(next);
    setActiveExampleId(null);
  }

  function handleLanguageChange(next: Language) {
    setLanguage(next);
    setActiveExampleId(null);
  }

  function handleReroll() {
    const nextOptions = { ...options, seed: Math.floor(Math.random() * 1_000_000) };
    setOptions(nextOptions);
    void composeWith(nextOptions);
  }

  async function handleMidi() {
    if (!track) return;
    setMidiLoading(true);
    try {
      const body: ComposeBody = {
        source: trackSource ?? source,
        filename: trackFilename ?? filename,
        language: trackLanguage ?? language,
        options: trackOptions ?? options,
      };
      const blob = await midi(body);
      download(
        blob,
        `codetune-${sourceName(body.filename)}-${shortHash(track.meta.hash)}.mid`,
      );
      toast.success("MIDI descargado");
    } catch (err) {
      reportError(err);
    } finally {
      setMidiLoading(false);
    }
  }

  const analysisStale = Boolean(
    analysis &&
      (analyzedFilename !== (filename.trim() || "input.txt") ||
        analyzedLanguage !== language ||
        JSON.stringify(analyzedOptions) !== JSON.stringify(options)),
  );
  const trackStale = Boolean(
    track &&
      (trackSource !== source ||
        trackFilename !== (filename.trim() || "input.txt") ||
        trackLanguage !== language ||
        JSON.stringify(trackOptions) !== JSON.stringify(options)),
  );

  const statusLabel = composing
    ? "renderizando"
    : analyzing
      ? "analizando"
      : analysis
        ? "motor listo"
        : "esperando código";

  if (!meta) {
    return (
      <div className="app-shell min-h-dvh bg-night text-bone">
        <Header busy={false} statusLabel={bootError ? "sin conexión" : "conectando"} />
        <main className="grid min-h-[70dvh] place-items-center px-4">
          <div className="panel w-full max-w-md p-6 text-center">
            {bootError ? (
              <>
                <AlertTriangle className="mx-auto size-7 text-coral" />
                <h1 className="mt-3 font-display text-xl tracking-[-0.03em]">
                  No se pudo conectar con el motor local
                </h1>
                <p className="mt-2 text-sm leading-relaxed text-muted">{bootError}</p>
                <p className="mt-4 rounded-lg border border-line/60 bg-night/50 px-3 py-2 font-mono text-[10px] text-muted">
                  cargo run -p codetune-server
                </p>
                <button
                  type="button"
                  onClick={() => {
                    setBootError(null);
                    setBootKey((value) => value + 1);
                  }}
                  className="mt-4 inline-flex h-10 items-center gap-2 rounded-xl bg-lime px-4 text-sm font-semibold text-night"
                >
                  <RefreshCw className="size-4" />
                  Reintentar
                </button>
              </>
            ) : (
              <>
                <LoaderCircle className="mx-auto size-6 animate-spin text-lime" />
                <p className="mt-3 font-mono text-[10px] uppercase tracking-[0.2em] text-muted">
                  conectando con el motor local
                </p>
              </>
            )}
          </div>
        </main>
      </div>
    );
  }

  return (
    <div className="app-shell min-h-dvh bg-night text-bone">
      <Header busy={analyzing || composing} statusLabel={statusLabel} />

      <main className="mx-auto grid max-w-[1600px] gap-3 px-4 pb-14 pt-4 lg:grid-cols-[minmax(340px,380px)_minmax(0,1fr)] lg:gap-5 lg:px-6 lg:pt-5">
        <aside className="min-w-0 lg:sticky lg:top-[5.25rem] lg:max-h-[calc(100dvh-6.5rem)] lg:overflow-y-auto lg:pr-1">
          <div className="space-y-3">
            <SourcePanel
              source={source}
              filename={filename}
              language={language}
              byteLength={byteLength}
              byteLimit={meta.limits.maxSourceBytes}
              overLimit={overLimit}
              analyzing={analyzing}
              onSourceChange={handleSourceChange}
              onFilenameChange={handleFilenameChange}
              onLanguageChange={handleLanguageChange}
              onFile={handleFile}
              onAnalyze={() => void runAnalyze()}
            />
            <OptionsPanel options={options} meta={meta} onChange={setOptions} />
          </div>
        </aside>

        <section className="min-w-0 space-y-3">
          <Hero
            hasAnalysis={Boolean(analysis)}
            filename={analysis?.filename ?? filename}
            language={analysis?.language ?? language}
          />

          <ExampleChips
            examples={examples}
            activeId={activeExampleId}
            onSelect={handleExample}
          />

          {error ? (
            <div
              role="alert"
              className="flex items-start gap-3 rounded-xl border border-coral/30 bg-coral/[0.06] px-4 py-3"
            >
              <AlertTriangle className="mt-0.5 size-4 shrink-0 text-coral" />
              <p className="min-w-0 flex-1 text-xs leading-relaxed text-coral">{error}</p>
              <button
                type="button"
                onClick={() => setError(null)}
                aria-label="Cerrar aviso"
                className="shrink-0 rounded p-1 text-coral/70 hover:bg-coral/10 hover:text-coral"
              >
                <X className="size-3.5" />
              </button>
            </div>
          ) : null}

          <AnimatePresence mode="wait">
            {analysis ? (
              <AnalysisView
                key={`${analysis.filename}-${analysis.tokens}-${analysis.config.seed}-${analysis.config.tempo}`}
                analysis={analysis}
                stale={analysisStale}
                analyzing={analyzing}
                onRefresh={() => void runAnalyze()}
              />
            ) : (
              <EmptyAnalysis key="empty" analyzing={analyzing} />
            )}
          </AnimatePresence>

          <WaveformPlayer
            track={track}
            composing={composing}
            stage={stage}
            midiLoading={midiLoading}
            stale={trackStale}
            onCompose={() => void composeWith(options)}
            onMidi={() => void handleMidi()}
            onReroll={handleReroll}
          />

          <footer className="flex flex-col justify-between gap-1 px-1 py-3 font-mono text-[9px] uppercase tracking-[0.13em] text-muted sm:flex-row">
            <span className="inline-flex items-center gap-1.5">
              <Command className="size-3" />
              codetune 0.1 · análisis léxico
            </span>
            <span>sin red · sin ejecución · determinista por target</span>
          </footer>
        </section>
      </main>

      <Toaster
        position="bottom-right"
        theme="dark"
        toastOptions={{
          style: {
            background: "#111113",
            border: "1px solid #2a2a2f",
            color: "#f3f0e8",
          },
        }}
      />
    </div>
  );
}

function EmptyAnalysis({ analyzing }: { analyzing: boolean }) {
  return (
    <motion.section
      key="empty"
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, y: -6 }}
      transition={{ duration: 0.3 }}
      className="panel px-4 py-6"
      aria-live="polite"
    >
      <div className="flex flex-col justify-between gap-5 sm:flex-row sm:items-center">
        <div>
          <p className="eyebrow">03 / análisis</p>
          <h2 className="mt-1 flex items-center gap-2 font-display text-xl tracking-[-0.03em]">
            <Sparkles className="size-4 text-lime" />
            {analyzing ? "Leyendo el código…" : "Primero, la huella"}
          </h2>
          <p className="mt-1 max-w-md text-sm leading-relaxed text-muted">
            {analyzing
              ? "Tokenizando y resolviendo reglas. En cuanto termine verás la distribución y los primeros eventos."
              : "Analiza el archivo para convertir tokens en eventos, notas y estructura. Después podrás componer la pieza completa."}
          </p>
        </div>
        <div className="flex items-center gap-1.5">
          {[0, 1, 2, 3].map((index) => (
            <span
              key={index}
              className="h-8 w-1.5 animate-pulse rounded-full bg-line"
              style={{ animationDelay: `${index * 0.12}s` }}
            />
          ))}
        </div>
      </div>
      {analyzing ? (
        <progress className="codetune-progress mt-5" aria-label="Analizando el código" />
      ) : (
        <div className="mt-5 grid grid-cols-2 gap-2 sm:grid-cols-4">
          {["líneas", "tokens", "eventos", "notas"].map((label) => (
            <div key={label} className="rounded-xl border border-line/60 bg-panel/50 px-3 py-3">
              <p className="font-mono text-[9px] uppercase tracking-[0.18em] text-muted">{label}</p>
              <div className="mt-2 h-6 w-14 rounded bg-line/70" />
            </div>
          ))}
        </div>
      )}
      <p className="mt-4 font-mono text-[10px] tabular-nums text-muted">
        {analyzing ? "procesando en local" : "los conteos aparecerán aquí"}
      </p>
    </motion.section>
  );
}
