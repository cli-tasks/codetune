import { CircleDot, Cpu, Terminal } from "lucide-react";
import { BrandMark } from "./BrandMark";
import { Equalizer } from "./Equalizer";

interface HeaderProps {
  busy: boolean;
  statusLabel: string;
}

export function Header({ busy, statusLabel }: HeaderProps) {
  return (
    <header className="sticky top-0 z-40 border-b border-line/60 bg-night/75 backdrop-blur-xl">
      <div className="mx-auto flex h-16 max-w-[1600px] items-center justify-between gap-4 px-4 lg:px-6">
        <BrandMark />
        <div className="flex items-center gap-2 sm:gap-3">
          <div className="hidden items-center gap-2 rounded-full border border-line/80 bg-panel/60 px-3 py-1.5 md:flex">
            <Equalizer bars={4} active={busy} className="h-3.5" />
            <span className="font-mono text-[10px] uppercase tracking-[0.16em] text-muted">
              {statusLabel}
            </span>
          </div>
          <div className="flex items-center gap-1.5 rounded-full border border-line/80 bg-panel/60 px-2.5 py-1.5 text-[10px] text-muted">
            <Cpu className="size-3 text-lime/80" />
            <span className="font-mono uppercase tracking-[0.14em]">local</span>
            <span className="flex items-center gap-1 border-l border-line pl-2">
              <CircleDot className="size-2.5 text-mint" />
              <span className="font-mono">0.1</span>
            </span>
          </div>
          <div
            className="hidden items-center gap-1.5 rounded-full border border-line/80 bg-panel/60 px-2.5 py-1.5 font-mono text-[10px] uppercase tracking-[0.14em] text-muted lg:flex"
            title="La misma lógica está disponible como CLI"
          >
            <Terminal className="size-3" />
            CLI
          </div>
        </div>
      </div>
    </header>
  );
}
