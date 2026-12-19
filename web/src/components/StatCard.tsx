import { motion } from "motion/react";
import { cn } from "../lib/utils";

type Accent = "lime" | "mint" | "coral" | "plain";

const ACCENT: Record<Accent, string> = {
  lime: "text-lime",
  mint: "text-mint",
  coral: "text-coral",
  plain: "text-bone",
};

interface StatCardProps {
  label: string;
  value: string | number;
  hint: string;
  accent?: Accent;
  delay?: number;
}

export function StatCard({
  label,
  value,
  hint,
  accent = "plain",
  delay = 0,
}: StatCardProps) {
  return (
    <motion.div
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.35, delay, ease: [0.16, 1, 0.3, 1] }}
      className="rounded-xl border border-line/70 bg-panel/60 px-3.5 py-3"
    >
      <p className="font-mono text-[9px] uppercase tracking-[0.18em] text-muted">{label}</p>
      <p className={cn("mt-1.5 font-display text-[1.65rem] leading-none tabular-nums tracking-[-0.04em]", ACCENT[accent])}>
        {value}
      </p>
      <p className="mt-1.5 text-[11px] leading-snug text-muted">{hint}</p>
    </motion.div>
  );
}
