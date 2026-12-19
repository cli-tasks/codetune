import * as SliderPrimitive from "@radix-ui/react-slider";

interface SliderProps {
  value: number;
  onValueChange: (value: number) => void;
  min: number;
  max: number;
  step?: number;
  ariaLabel: string;
}

export function Slider({
  value,
  onValueChange,
  min,
  max,
  step = 1,
  ariaLabel,
}: SliderProps) {
  return (
    <SliderPrimitive.Root
      value={[value]}
      onValueChange={([next]) => onValueChange(next)}
      min={min}
      max={max}
      step={step}
      aria-label={ariaLabel}
      className="relative flex h-5 w-full touch-none select-none items-center"
    >
      <SliderPrimitive.Track className="relative h-1 w-full grow overflow-hidden rounded-full bg-line">
        <SliderPrimitive.Range className="absolute h-full rounded-full bg-lime" />
      </SliderPrimitive.Track>
      <SliderPrimitive.Thumb className="block size-4 rounded-full border-2 border-night bg-lime shadow-[0_0_0_4px_rgba(212,255,79,0.12)] outline-none transition-shadow hover:shadow-[0_0_0_6px_rgba(212,255,79,0.16)] focus-visible:ring-2 focus-visible:ring-lime/50" />
    </SliderPrimitive.Root>
  );
}
