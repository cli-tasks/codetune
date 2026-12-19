import { motion } from "motion/react";
import { RefreshCw, ScanLine } from "lucide-react";
import type { AnalyzeResponse } from "../lib/types";
import { formatBytes, formatNumber, midiNoteName } from "../lib/utils";
import { CategoryBars } from "./CategoryBars";
import { EventTable } from "./EventTable";
import { StatCard } from "./StatCard";
import { StructureCard } from "./StructureCard";

interface AnalysisViewProps {
  analysis: AnalyzeResponse;
  stale: boolean;
  analyzing: boolean;
  onRefresh: () => void;
}

export function AnalysisView({
  analysis,
  stale,
  analyzing,
  onRefresh,
}: AnalysisViewProps) {
  const range = analysis.notes.midiRange
    ? `${midiNoteName(analysis.notes.midiRange[0])}–${midiNoteName(analysis.notes.midiRange[1])}`
    : "—";

  return (
    <motion.div
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.4, ease: [0.16, 1, 0.3, 1] }}
      className="space-y-3"
    >
      <div className="flex flex-col justify-between gap-3 sm:flex-row sm:items-end">
        <div>
          <p className="eyebrow">03 / análisis</p>
          <h2 className="mt-1 flex items-center gap-2 font-display text-xl tracking-[-0.03em]">
            <ScanLine className="size-4 text-lime" />
            Huella del código
          </h2>
          <p className="mt-1 font-mono text-[10px] text-muted">
            {analysis.filename} · {analysis.language} · {formatBytes(analysis.sourceBytes)}
          </p>
        </div>
        {stale ? (
          <button
            type="button"
            onClick={onRefresh}
            disabled={analyzing}
            className="inline-flex items-center gap-2 self-start rounded-lg border border-coral/30 bg-coral/[0.06] px-3 py-1.5 font-mono text-[10px] uppercase tracking-[0.12em] text-coral transition-colors hover:bg-coral/10 disabled:opacity-50"
          >
            <RefreshCw className="size-3" />
            configuración distinta · actualizar
          </button>
        ) : null}
      </div>

      <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
        <StatCard
          label="líneas"
          value={formatNumber(analysis.lines)}
          hint="texto leído"
          delay={0}
        />
        <StatCard
          label="tokens"
          value={formatNumber(analysis.tokens)}
          hint="unidad léxica"
          accent="mint"
          delay={0.04}
        />
        <StatCard
          label="eventos"
          value={formatNumber(analysis.eventTotal)}
          hint="decisiones sonoras"
          accent="lime"
          delay={0.08}
        />
        <StatCard
          label="notas"
          value={formatNumber(analysis.notes.count)}
          hint={`${formatNumber(analysis.notes.beats)} beats · ${range}`}
          accent="coral"
          delay={0.12}
        />
      </div>

      <div className="grid gap-3 lg:grid-cols-2">
        <CategoryBars categories={analysis.categories} total={analysis.eventTotal} />
        <StructureCard structure={analysis.structure} notes={analysis.notes} />
      </div>

      <EventTable
        events={analysis.events}
        total={analysis.eventTotal}
        truncated={analysis.eventsTruncated}
      />
    </motion.div>
  );
}
