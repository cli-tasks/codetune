import { Boxes, Braces, GitBranch, Repeat2 } from "lucide-react";
import type { NoteSummary, Structure } from "../lib/types";
import { formatNumber } from "../lib/utils";

interface StructureCardProps {
  structure: Structure;
  notes: NoteSummary;
}

export function StructureCard({ structure, notes }: StructureCardProps) {
  const metrics = [
    { label: "funciones", value: structure.functions.length, icon: Braces },
    { label: "bucles", value: structure.loops.length, icon: Repeat2 },
    { label: "condicionales", value: structure.conditionals.length, icon: GitBranch },
    { label: "bloques", value: structure.blocks.length, icon: Boxes },
  ];

  return (
    <section className="panel p-4" aria-labelledby="structure-heading">
      <div className="flex items-baseline justify-between gap-3">
        <div>
          <p className="eyebrow">estructura</p>
          <h2 id="structure-heading" className="mt-1 font-display text-lg tracking-[-0.02em]">
            Cómo se arma
          </h2>
        </div>
        <span className="font-mono text-[10px] tabular-nums text-muted">
          profundidad {structure.max_depth}
        </span>
      </div>

      <div className="mt-4 grid grid-cols-2 gap-2">
        {metrics.map(({ label, value, icon: Icon }) => (
          <div
            key={label}
            className="flex items-center gap-2 rounded-lg border border-line/60 bg-night/40 px-2.5 py-2"
          >
            <Icon className="size-3.5 shrink-0 text-lime/80" />
            <span className="min-w-0 flex-1 truncate text-[10px] text-muted">{label}</span>
            <span className="font-mono text-xs tabular-nums text-bone">{value}</span>
          </div>
        ))}
      </div>

      <div className="mt-3 flex items-center justify-between gap-3 rounded-lg border border-line/60 bg-night/40 px-2.5 py-2 text-[10px] text-muted">
        <span>notas cuantizadas</span>
        <span className="font-mono tabular-nums text-mint">{formatNumber(notes.count)}</span>
      </div>
      <div className="mt-2 flex items-center justify-between gap-3 rounded-lg border border-line/60 bg-night/40 px-2.5 py-2 text-[10px] text-muted">
        <span>duraciones</span>
        <span className="font-mono tabular-nums text-bone">
          {formatNumber(notes.beats)} beats
        </span>
      </div>

      {structure.functions.length > 0 ? (
        <div className="mt-4">
          <p className="field-label">funciones detectadas</p>
          <ul className="mt-2 space-y-1">
            {structure.functions.slice(0, 4).map((fn) => (
              <li
                key={`${fn.name}-${fn.start_line}`}
                className="flex items-center gap-2 rounded-md px-1 py-1 text-[11px] text-muted hover:bg-panel-2"
              >
                <span className="size-1 shrink-0 rounded-full bg-mint/70" />
                <span className="min-w-0 flex-1 truncate font-mono text-bone/90">{fn.name}</span>
                <span className="shrink-0 font-mono text-[9px] tabular-nums text-muted">
                  {fn.start_line}–{fn.end_line}
                </span>
                {fn.is_entry ? (
                  <span className="shrink-0 rounded bg-lime/10 px-1.5 py-0.5 font-mono text-[8px] uppercase tracking-[0.1em] text-lime">
                    entry
                  </span>
                ) : null}
              </li>
            ))}
          </ul>
        </div>
      ) : null}
    </section>
  );
}
