import { motion } from "motion/react";
import { categoryColor, categoryLabel, formatNumber } from "../lib/utils";

interface CategoryBarsProps {
  categories: Record<string, number>;
  total: number;
}

export function CategoryBars({ categories, total }: CategoryBarsProps) {
  const entries = Object.entries(categories)
    .filter(([category]) => category !== "newline")
    .sort((a, b) => b[1] - a[1]);
  const max = Math.max(...entries.map(([, value]) => value), 1);

  return (
    <section className="panel p-4" aria-labelledby="categories-heading">
      <div className="flex items-baseline justify-between gap-3">
        <div>
          <p className="eyebrow">distribución</p>
          <h2 id="categories-heading" className="mt-1 font-display text-lg tracking-[-0.02em]">
            Qué suena
          </h2>
        </div>
        <span className="font-mono text-[10px] tabular-nums text-muted">
          {formatNumber(total)} eventos
        </span>
      </div>

      {entries.length === 0 ? (
        <p className="mt-6 text-sm text-muted">Aún no hay eventos.</p>
      ) : (
        <ul className="mt-4 space-y-3">
          {entries.map(([category, value], index) => {
            const percentage = total > 0 ? (value / total) * 100 : 0;
            return (
              <li key={category}>
                <div className="flex items-center justify-between gap-3 text-[11px]">
                  <span className="inline-flex min-w-0 items-center gap-2 text-muted">
                    <span
                      className="size-1.5 shrink-0 rounded-full"
                      style={{ backgroundColor: categoryColor(category) }}
                    />
                    <span className="truncate">{categoryLabel(category)}</span>
                  </span>
                  <span className="shrink-0 font-mono tabular-nums text-bone">
                    {value}
                    <span className="ml-1 text-muted">{percentage.toFixed(1)}%</span>
                  </span>
                </div>
                <div className="mt-1.5 h-1.5 overflow-hidden rounded-full bg-line/70">
                  <motion.div
                    initial={{ width: 0 }}
                    animate={{ width: `${(value / max) * 100}%` }}
                    transition={{ duration: 0.55, delay: 0.04 * index, ease: [0.16, 1, 0.3, 1] }}
                    className="h-full rounded-full"
                    style={{ backgroundColor: categoryColor(category) }}
                  />
                </div>
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}
