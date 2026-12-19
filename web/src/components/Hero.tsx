import { motion } from "motion/react";
import { AudioLines, Sparkles } from "lucide-react";
import { Equalizer } from "./Equalizer";

interface HeroProps {
  hasAnalysis: boolean;
  filename: string;
  language: string;
}

export function Hero({ hasAnalysis, filename, language }: HeroProps) {
  return (
    <motion.section
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.45, ease: [0.16, 1, 0.3, 1] }}
      className="relative overflow-hidden rounded-2xl border border-line/70 bg-panel/70 px-5 py-5 sm:px-6"
    >
      <div
        className="pointer-events-none absolute -right-24 -top-24 size-64 rounded-full bg-lime/[0.06] blur-3xl"
        aria-hidden="true"
      />
      <div className="relative flex flex-col justify-between gap-5 sm:flex-row sm:items-end">
        <div className="max-w-xl">
          <div className="inline-flex items-center gap-2 rounded-full border border-lime/20 bg-lime/[0.06] px-2.5 py-1 font-mono text-[10px] uppercase tracking-[0.18em] text-lime">
            <Sparkles className="size-3" />
            código dentro · música fuera
          </div>
          <h1 className="mt-3 text-balance font-display text-[clamp(1.7rem,3vw,2.6rem)] font-medium leading-[1.02] tracking-[-0.045em] text-bone">
            Tu código ya tiene una banda sonora.
          </h1>
          <p className="mt-2 max-w-lg text-pretty text-sm leading-relaxed text-muted">
            Tokens, estructura y decisiones se convierten en ritmo, armonía y melodía.
            Todo se renderiza en local, sin ejecutar una sola línea.
          </p>
        </div>
        <div className="flex shrink-0 items-center gap-3 rounded-xl border border-line/70 bg-night/50 px-3 py-2.5">
          <AudioLines className="size-4 text-lime/80" />
          <div className="min-w-0">
            <p className="truncate font-mono text-[10px] uppercase tracking-[0.14em] text-muted">
              {hasAnalysis ? "huella actual" : "esperando código"}
            </p>
            <p className="mt-0.5 truncate font-mono text-[11px] text-bone">
              {hasAnalysis ? filename : "pega o sube un archivo"}
              {hasAnalysis ? <span className="text-muted"> · {language}</span> : null}
            </p>
          </div>
          <Equalizer bars={6} active={hasAnalysis} className="ml-2 h-8" />
        </div>
      </div>
    </motion.section>
  );
}
