import { FileCode2 } from "lucide-react";
import type { Example } from "../lib/types";
import { cn } from "../lib/utils";

interface ExampleChipsProps {
  examples: Example[];
  activeId: string | null;
  onSelect: (example: Example) => void;
}

export function ExampleChips({ examples, activeId, onSelect }: ExampleChipsProps) {
  if (examples.length === 0) return null;
  return (
    <div className="flex flex-wrap items-center gap-2">
      <span className="mr-1 font-mono text-[10px] uppercase tracking-[0.18em] text-muted">
        ejemplos
      </span>
      {examples.map((example) => {
        const active = example.id === activeId;
        return (
          <button
            key={example.id}
            type="button"
            aria-pressed={active}
            onClick={() => onSelect(example)}
            className={cn(
              "inline-flex items-center gap-2 rounded-full border px-3 py-1.5 font-mono text-[11px] transition-colors",
              active
                ? "border-lime/50 bg-lime/10 text-lime"
                : "border-line/80 bg-panel/50 text-muted hover:border-line hover:bg-panel-2 hover:text-bone",
            )}
          >
            <FileCode2 className="size-3" />
            {example.name}
            <span className="text-[9px] uppercase tracking-[0.12em] opacity-60">
              {example.lines} ln
            </span>
          </button>
        );
      })}
    </div>
  );
}
