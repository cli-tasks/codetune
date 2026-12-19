import { cn } from "../lib/utils";

export function BrandMark({ className }: { className?: string }) {
  return (
    <span className={cn("inline-flex items-center gap-3", className)}>
      <span className="relative grid size-9 place-items-center rounded-xl border border-lime/30 bg-lime/10 text-lime">
        <svg
          viewBox="0 0 24 24"
          role="img"
          aria-label="codetune"
          className="size-5"
          fill="none"
        >
          <path
            d="M4 14V10M8 17V7M12 20V4M16 16V8M20 13V11"
            stroke="currentColor"
            strokeWidth="2.25"
            strokeLinecap="round"
          />
        </svg>
        <span className="absolute -right-0.5 -top-0.5 size-1.5 rounded-full bg-coral shadow-[0_0_10px_rgba(255,122,69,0.9)]" />
      </span>
      <span className="flex flex-col leading-none">
        <span className="font-display text-[1.05rem] font-medium tracking-[-0.03em] text-bone">
          codetune
        </span>
        <span className="mt-1 font-mono text-[9px] uppercase tracking-[0.26em] text-muted">
          code → sound
        </span>
      </span>
    </span>
  );
}
