import type { SoundEvent } from "../lib/types";
import { categoryColor, categoryLabel } from "../lib/utils";

interface EventTableProps {
  events: SoundEvent[];
  total: number;
  truncated: boolean;
}

export function EventTable({ events, total, truncated }: EventTableProps) {
  return (
    <section className="panel overflow-hidden" aria-labelledby="events-heading">
      <div className="flex items-baseline justify-between gap-3 border-b border-line/70 px-4 py-4">
        <div>
          <p className="eyebrow">léxico</p>
          <h2 id="events-heading" className="mt-1 font-display text-lg tracking-[-0.02em]">
            Primeros eventos
          </h2>
        </div>
        <span className="font-mono text-[10px] tabular-nums text-muted">
          {events.length} / {total}
        </span>
      </div>

      {events.length === 0 ? (
        <p className="px-4 py-8 text-sm text-muted">No se detectaron eventos en este archivo.</p>
      ) : (
        <>
          <div className="overflow-x-auto">
            <table className="w-full min-w-[700px] border-collapse text-left">
              <thead>
                <tr className="border-b border-line/60 font-mono text-[9px] uppercase tracking-[0.16em] text-muted">
                  <th scope="col" className="px-4 py-2.5 font-normal">línea</th>
                  <th scope="col" className="px-3 py-2.5 font-normal">texto</th>
                  <th scope="col" className="px-3 py-2.5 font-normal">categoría</th>
                  <th scope="col" className="px-3 py-2.5 font-normal">timbre</th>
                  <th scope="col" className="px-3 py-2.5 text-right font-normal">pitch</th>
                  <th scope="col" className="px-4 py-2.5 text-right font-normal">dur</th>
                </tr>
              </thead>
              <tbody>
                {events.slice(0, 18).map((event) => (
                  <tr
                    key={`${event.index}-${event.line}-${event.column}`}
                    className="border-b border-line/30 last:border-0 hover:bg-panel-2/70"
                  >
                    <td className="whitespace-nowrap px-4 py-2 font-mono text-[10px] tabular-nums text-muted">
                      {event.line}:{event.column}
                    </td>
                    <td className="max-w-[17rem] px-3 py-2">
                      <code className="block truncate rounded bg-night/60 px-1.5 py-0.5 font-mono text-[11px] text-bone/90">
                        {event.text.replace(/\n/g, "\\n")}
                      </code>
                    </td>
                    <td className="whitespace-nowrap px-3 py-2">
                      <span className="inline-flex items-center gap-1.5 text-[10px] text-muted">
                        <span
                          className="size-1.5 rounded-full"
                          style={{ backgroundColor: categoryColor(event.category) }}
                        />
                        {categoryLabel(event.category)}
                      </span>
                    </td>
                    <td className="whitespace-nowrap px-3 py-2 font-mono text-[10px] text-mint/90">
                      {event.timbre_hint}
                    </td>
                    <td className="whitespace-nowrap px-3 py-2 text-right font-mono text-[10px] tabular-nums text-bone/80">
                      {event.pitch_hint.toFixed(2)}
                    </td>
                    <td className="whitespace-nowrap px-4 py-2 text-right font-mono text-[10px] tabular-nums text-muted">
                      {event.duration_hint.toFixed(2)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          {truncated ? (
            <p className="border-t border-line/60 px-4 py-2.5 text-[10px] text-muted">
              Mostrando una muestra de los primeros eventos. La pieza completa usa todos los tokens.
            </p>
          ) : null}
        </>
      )}
    </section>
  );
}
