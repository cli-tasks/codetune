import { useEffect, useRef, useState } from "react";
import WaveSurfer from "wavesurfer.js";
import { toast } from "sonner";
import {
  AlertTriangle,
  Check,
  Copy,
  Disc3,
  Download,
  LoaderCircle,
  Music2,
  Pause,
  Play,
  Shuffle,
  Sparkles,
} from "lucide-react";
import type { Track } from "../lib/types";
import {
  copyText,
  formatBytes,
  formatDuration,
  shortHash,
  sourceName,
} from "../lib/utils";
import { Equalizer } from "./Equalizer";

const STAGES = [
  "analizando tokens",
  "construyendo bases",
  "armando secciones",
  "renderizando audio",
];

interface WaveformPlayerProps {
  track: Track | null;
  composing: boolean;
  stage: number;
  midiLoading: boolean;
  stale: boolean;
  onCompose: () => void;
  onMidi: () => void;
  onReroll: () => void;
}

export function WaveformPlayer({
  track,
  composing,
  stage,
  midiLoading,
  stale,
  onCompose,
  onMidi,
  onReroll,
}: WaveformPlayerProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const waveRef = useRef<WaveSurfer | null>(null);
  const [playing, setPlaying] = useState(false);
  const [time, setTime] = useState(0);
  const [duration, setDuration] = useState(0);
  const [loading, setLoading] = useState(false);
  const [playerError, setPlayerError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!containerRef.current || !track) return;
    setLoading(true);
    setPlayerError(null);
    setPlaying(false);
    setTime(0);
    setDuration(0);

    const wavesurfer = WaveSurfer.create({
      container: containerRef.current,
      url: track.url,
      height: 108,
      waveColor: "#34343b",
      progressColor: "#d4ff4f",
      cursorColor: "#f3f0e8",
      cursorWidth: 1,
      barWidth: 2,
      barGap: 2,
      barRadius: 2,
      normalize: true,
      dragToSeek: true,
      hideScrollbar: true,
    });
    waveRef.current = wavesurfer;

    const offReady = wavesurfer.on("ready", () => {
      setLoading(false);
      setDuration(wavesurfer.getDuration());
    });
    const offTime = wavesurfer.on("timeupdate", (current) => setTime(current));
    const offPlay = wavesurfer.on("play", () => setPlaying(true));
    const offPause = wavesurfer.on("pause", () => setPlaying(false));
    const offFinish = wavesurfer.on("finish", () => setPlaying(false));
    const offError = wavesurfer.on("error", (error) => {
      setLoading(false);
      setPlayerError(String(error));
    });

    return () => {
      offReady();
      offTime();
      offPlay();
      offPause();
      offFinish();
      offError();
      wavesurfer.destroy();
      waveRef.current = null;
    };
  }, [track]);

  function togglePlayback() {
    const wavesurfer = waveRef.current;
    if (!wavesurfer) return;
    void wavesurfer.playPause();
  }

  async function copyHash() {
    if (!track) return;
    try {
      await copyText(track.meta.hash);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1400);
    } catch {
      toast.error("No se pudo copiar el hash.");
    }
  }

  const stageLabel = STAGES[stage % STAGES.length];
  const wavName = track
    ? `codetune-${sourceName(track.meta.filename)}-${shortHash(track.meta.hash)}.wav`
    : "codetune.wav";

  return (
    <section className="panel overflow-hidden" aria-labelledby="player-heading">
      <header className="flex flex-wrap items-start justify-between gap-3 border-b border-line/70 px-4 py-4">
        <div>
          <p className="eyebrow">04 / salida</p>
          <h2 id="player-heading" className="mt-1 flex items-center gap-2 font-display text-lg tracking-[-0.02em]">
            <Music2 className="size-4 text-lime" />
            La pieza
          </h2>
        </div>
        <div className="flex items-center gap-2">
          {stale && track ? (
            <span className="rounded-full border border-coral/25 bg-coral/[0.06] px-2 py-1 font-mono text-[9px] uppercase tracking-[0.12em] text-coral">
              config distinta
            </span>
          ) : null}
          <button
            type="button"
            onClick={onCompose}
            disabled={composing}
            className="inline-flex h-9 items-center gap-2 rounded-xl border border-lime/40 bg-lime/10 px-3 text-xs font-semibold text-lime transition-colors hover:bg-lime/15 disabled:cursor-not-allowed disabled:opacity-50"
          >
            {composing ? (
              <LoaderCircle className="size-3.5 animate-spin" />
            ) : (
              <Sparkles className="size-3.5" />
            )}
            {track ? "Regenerar" : "Componer pieza"}
          </button>
        </div>
      </header>

      <div className="p-4">
        {composing ? (
          <div className="space-y-3" role="status" aria-live="polite">
            <div className="flex items-center justify-between gap-3">
              <span className="font-mono text-[10px] uppercase tracking-[0.16em] text-lime">
                {stageLabel}
              </span>
              <span className="font-mono text-[10px] text-muted">render local</span>
            </div>
            <progress className="codetune-progress" aria-label="Generando la pieza" />
            <div className="grid grid-cols-4 gap-1">
              {STAGES.map((label, index) => (
                <span
                  key={label}
                  className={
                    index <= stage % STAGES.length
                      ? "h-0.5 rounded-full bg-lime/70"
                      : "h-0.5 rounded-full bg-line"
                  }
                />
              ))}
            </div>
          </div>
        ) : null}

        {track ? (
          <div className={composing ? "mt-5 opacity-50 transition-opacity" : "transition-opacity"}>
            <div className="relative overflow-hidden rounded-xl border border-line/70 bg-night/50 p-2">
              <div
                ref={containerRef}
                className="w-full"
                role="img"
                aria-label={`Forma de onda de ${track.meta.filename}`}
              />
              {loading ? (
                <div className="absolute inset-0 grid place-items-center bg-night/60">
                  <LoaderCircle className="size-5 animate-spin text-lime" />
                </div>
              ) : null}
              {playerError ? (
                <div className="absolute inset-0 grid place-items-center bg-night/85 px-4 text-center">
                  <p className="flex items-center gap-2 text-xs text-coral">
                    <AlertTriangle className="size-4" />
                    {playerError}
                  </p>
                </div>
              ) : null}
            </div>

            <div className="mt-3 flex flex-wrap items-center gap-2">
              <button
                type="button"
                onClick={togglePlayback}
                aria-label={playing ? "Pausar" : "Reproducir"}
                className="grid size-10 place-items-center rounded-full bg-lime text-night transition-transform hover:scale-105 active:scale-95"
              >
                {playing ? <Pause className="size-4 fill-current" /> : <Play className="size-4 fill-current pl-0.5" />}
              </button>
              <span className="min-w-[4.5rem] font-mono text-[11px] tabular-nums text-muted">
                {formatDuration(time)} / {formatDuration(duration || Number(track.meta.duration))}
              </span>
              <span className="flex-1" />
              <a
                href={track.url}
                download={wavName}
                className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-line px-3 font-mono text-[10px] uppercase tracking-[0.1em] text-bone transition-colors hover:border-lime/40 hover:text-lime"
              >
                <Download className="size-3.5" />
                WAV
              </a>
              <button
                type="button"
                onClick={onMidi}
                disabled={midiLoading}
                className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-line px-3 font-mono text-[10px] uppercase tracking-[0.1em] text-bone transition-colors hover:border-mint/40 hover:text-mint disabled:opacity-50"
              >
                {midiLoading ? <LoaderCircle className="size-3.5 animate-spin" /> : <Disc3 className="size-3.5" />}
                MIDI
              </button>
              <button
                type="button"
                onClick={onReroll}
                disabled={composing}
                className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-line px-3 font-mono text-[10px] uppercase tracking-[0.1em] text-muted transition-colors hover:border-coral/40 hover:text-coral disabled:opacity-50"
              >
                <Shuffle className="size-3.5" />
                Otra semilla
              </button>
            </div>

            <div className="mt-4 grid grid-cols-2 gap-2 sm:grid-cols-3">
              <MetaChip label="hash" value={shortHash(track.meta.hash)} onClick={copyHash} copied={copied} />
              <MetaChip
                label="duración"
                value={formatDuration(Number(track.meta.duration))}
              />
              <MetaChip
                label="muestreo"
                value={`${(Number(track.meta.sampleRate) / 1000).toFixed(1)} kHz`}
              />
              <MetaChip label="secciones" value={track.meta.sections} />
              <MetaChip label="bases" value={track.meta.bases} />
              <MetaChip
                label="eventos / notas"
                value={`${track.meta.events} / ${track.meta.notes}`}
              />
            </div>
            <p className="mt-2 flex items-center justify-between gap-3 font-mono text-[9px] text-muted">
              <span>{formatBytes(Number(track.meta.size))} · PCM 16-bit</span>
              <span>mismo código + reglas + semilla → mismo audio</span>
            </p>
          </div>
        ) : composing ? null : (
          <div className="rounded-xl border border-dashed border-line/80 bg-night/30 px-4 py-8">
            <div className="mx-auto flex max-w-sm flex-col items-center text-center">
              <div className="grid size-12 place-items-center rounded-2xl border border-line bg-panel-2">
                <Equalizer bars={5} active={false} className="h-6" />
              </div>
              <p className="mt-3 text-sm font-medium text-bone">Aún no hay audio</p>
              <p className="mt-1 text-xs leading-relaxed text-muted">
                Analiza el código y compón la pieza. El WAV y el MIDI se generan en
                esta máquina.
              </p>
              <button
                type="button"
                onClick={onCompose}
                className="mt-4 inline-flex h-10 items-center gap-2 rounded-xl bg-lime px-4 text-sm font-semibold text-night transition-[transform,background-color] hover:bg-lime/90 active:scale-[0.98]"
              >
                <Sparkles className="size-4" />
                Componer pieza
              </button>
            </div>
          </div>
        )}
      </div>
    </section>
  );
}

function MetaChip({
  label,
  value,
  onClick,
  copied,
}: {
  label: string;
  value: string;
  onClick?: () => void;
  copied?: boolean;
}) {
  const content = (
    <>
      <span className="font-mono text-[8px] uppercase tracking-[0.16em] text-muted">{label}</span>
      <span className="mt-0.5 flex items-center gap-1 truncate font-mono text-[10px] text-bone">
        {value}
        {onClick ? (
          copied ? (
            <Check className="size-3 text-lime" />
          ) : (
            <Copy className="size-3 text-muted" />
          )
        ) : null}
      </span>
    </>
  );

  if (onClick) {
    return (
      <button
        type="button"
        onClick={onClick}
        title="Copiar hash"
        className="rounded-lg border border-line/60 bg-night/40 px-2.5 py-2 text-left transition-colors hover:border-lime/30"
      >
        {content}
      </button>
    );
  }

  return (
    <div className="rounded-lg border border-line/60 bg-night/40 px-2.5 py-2">
      {content}
    </div>
  );
}
