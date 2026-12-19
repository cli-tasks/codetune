import { Dices, SlidersHorizontal } from "lucide-react";
import type { Meta, Options, Profile } from "../lib/types";
import { formatDuration, formatScale } from "../lib/utils";
import { Select } from "./ui/Select";
import { Slider } from "./ui/Slider";

interface OptionsPanelProps {
  options: Options;
  meta: Meta;
  onChange: (options: Options) => void;
}

const PROFILE_COPY: Record<Profile, { title: string; detail: string }> = {
  default: { title: "Estudio", detail: "lead · pad · pluck" },
  chiptune: { title: "Chiptune", detail: "8-bit · square" },
};

export function OptionsPanel({ options, meta, onChange }: OptionsPanelProps) {
  function update<K extends keyof Options>(key: K, value: Options[K]) {
    onChange({ ...options, [key]: value });
  }

  function rerollSeed() {
    update("seed", Math.floor(Math.random() * 1_000_000));
  }

  const keyOptions = meta.keys.map((key) => ({ value: key, label: key }));
  const scaleOptions = meta.scales.map((scale) => ({
    value: scale,
    label: formatScale(scale),
  }));
  const rateOptions = meta.sampleRates.map((rate) => ({
    value: String(rate),
    label: `${rate / 1000} kHz`,
  }));

  return (
    <section className="panel overflow-hidden" aria-labelledby="engine-heading">
      <header className="flex items-start justify-between gap-3 border-b border-line/70 px-4 py-4">
        <div>
          <p className="eyebrow">02 / motor</p>
          <h2 id="engine-heading" className="mt-1 font-display text-lg tracking-[-0.02em]">
            La partitura
          </h2>
        </div>
        <SlidersHorizontal className="mt-1 size-4 text-muted" />
      </header>

      <div className="space-y-5 p-4">
        <fieldset>
          <legend className="field-label">perfil</legend>
          <div className="mt-2 grid grid-cols-2 gap-1 rounded-xl border border-line bg-night/60 p-1">
            {meta.profiles.map((profile) => {
              const copy = PROFILE_COPY[profile];
              const selected = options.profile === profile;
              return (
                <button
                  key={profile}
                  type="button"
                  aria-pressed={selected}
                  onClick={() => update("profile", profile)}
                  className={
                    selected
                      ? "rounded-lg bg-lime px-2 py-2 text-left text-night shadow-[0_0_24px_rgba(212,255,79,0.12)]"
                      : "rounded-lg px-2 py-2 text-left text-muted transition-colors hover:bg-panel-2 hover:text-bone"
                  }
                >
                  <span className="block text-xs font-semibold">{copy.title}</span>
                  <span className="mt-0.5 block font-mono text-[9px] uppercase tracking-[0.12em] opacity-70">
                    {copy.detail}
                  </span>
                </button>
              );
            })}
          </div>
        </fieldset>

        <div className="grid grid-cols-2 gap-3">
          <label className="block">
            <span className="field-label">tonalidad</span>
            <div className="mt-2">
              <Select
                value={options.key}
                onValueChange={(value) => update("key", value)}
                options={keyOptions}
                ariaLabel="Tonalidad"
              />
            </div>
          </label>
          <label className="block">
            <span className="field-label">escala</span>
            <div className="mt-2">
              <Select
                value={options.scale}
                onValueChange={(value) => update("scale", value)}
                options={scaleOptions}
                ariaLabel="Escala musical"
              />
            </div>
          </label>
        </div>

        <div>
          <div className="flex items-baseline justify-between gap-3">
            <span className="field-label">tempo</span>
            <span className="font-mono text-xs tabular-nums text-lime">
              {options.tempo} <span className="text-muted">BPM</span>
            </span>
          </div>
          <div className="mt-3">
            <Slider
              value={options.tempo}
              onValueChange={(value) => update("tempo", value)}
              min={meta.limits.tempo[0]}
              max={meta.limits.tempo[1]}
              ariaLabel="Tempo en BPM"
            />
          </div>
        </div>

        <div>
          <div className="flex items-baseline justify-between gap-3">
            <span className="field-label">duración</span>
            <span className="font-mono text-xs tabular-nums text-lime">
              {formatDuration(options.duration)}
            </span>
          </div>
          <div className="mt-3">
            <Slider
              value={options.duration}
              onValueChange={(value) => update("duration", value)}
              min={meta.limits.minDuration}
              max={meta.limits.maxDuration}
              step={1}
              ariaLabel="Duración en segundos"
            />
          </div>
        </div>

        <div className="grid grid-cols-2 gap-3">
          <label className="block">
            <span className="field-label">semilla</span>
            <div className="mt-2 flex h-10 overflow-hidden rounded-xl border border-line bg-night/70 focus-within:border-lime/60 focus-within:ring-2 focus-within:ring-lime/20">
              <input
                type="number"
                min={0}
                step={1}
                value={options.seed}
                onChange={(event) =>
                  update("seed", Math.max(0, Math.floor(Number(event.target.value) || 0)))
                }
                aria-label="Semilla"
                className="min-w-0 flex-1 bg-transparent px-3 font-mono text-xs tabular-nums text-bone outline-none"
              />
              <button
                type="button"
                onClick={rerollSeed}
                aria-label="Generar otra semilla"
                title="Otra semilla"
                className="grid w-10 shrink-0 place-items-center border-l border-line text-muted transition-colors hover:bg-lime/10 hover:text-lime"
              >
                <Dices className="size-4" />
              </button>
            </div>
          </label>
          <label className="block">
            <span className="field-label">compases loop</span>
            <div className="mt-2">
              <Select
                value={String(options.loopBars)}
                onValueChange={(value) => update("loopBars", Number(value))}
                options={[1, 2, 4, 8, 16].map((value) => ({
                  value: String(value),
                  label: `${value} ${value === 1 ? "compás" : "compases"}`,
                }))}
                ariaLabel="Compases por loop"
              />
            </div>
          </label>
        </div>

        <label className="block">
          <span className="field-label">muestreo</span>
          <div className="mt-2">
            <Select
              value={String(options.sampleRate)}
              onValueChange={(value) => update("sampleRate", Number(value))}
              options={rateOptions}
              ariaLabel="Frecuencia de muestreo"
            />
          </div>
        </label>

        <div className="rounded-xl border border-line/70 bg-night/40 px-3 py-2.5 font-mono text-[10px] leading-relaxed text-muted">
          <span className="text-bone">{options.key}</span> {formatScale(options.scale)}
          <span className="mx-1.5 text-line">/</span>
          {options.tempo} BPM
          <span className="mx-1.5 text-line">/</span>
          {formatDuration(options.duration)} de audio
        </div>
      </div>
    </section>
  );
}
