import { cn } from "../lib/utils";

const HEIGHTS = [12, 22, 16, 30, 20, 26, 14, 24, 18, 28];

export function Equalizer({
  className,
  bars = 7,
  active = true,
}: {
  className?: string;
  bars?: number;
  active?: boolean;
}) {
  return (
    <span
      className={cn("flex items-end gap-1", className)}
      aria-hidden="true"
    >
      {HEIGHTS.slice(0, bars).map((height, index) => (
        <span
          key={index}
          className={cn(
            "eq-bar w-1 rounded-full bg-lime/80",
            !active && "opacity-30 [animation-play-state:paused]",
          )}
          style={{
            height,
            animationDelay: `${index * 0.09}s`,
            animationDuration: `${0.9 + (index % 4) * 0.16}s`,
          }}
        />
      ))}
    </span>
  );
}
