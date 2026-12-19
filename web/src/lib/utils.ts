import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export function formatDuration(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) return "0:00";
  const total = Math.round(seconds);
  const minutes = Math.floor(total / 60);
  const rest = total % 60;
  return `${minutes}:${rest.toString().padStart(2, "0")}`;
}

export function formatScale(value: string): string {
  return value
    .split("_")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}

export function formatNumber(value: number): string {
  return new Intl.NumberFormat("es-ES", { maximumFractionDigits: 1 }).format(value);
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KiB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MiB`;
}

export function sourceName(filename: string): string {
  return filename.replace(/\.[^.]+$/, "") || "codetune";
}

export function shortHash(hash: string): string {
  return hash ? hash.slice(0, 8) : "—";
}

export function midiNoteName(midi: number): string {
  const names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
  return `${names[((midi % 12) + 12) % 12]}${Math.floor(midi / 12) - 1}`;
}

export function categoryLabel(category: string): string {
  const labels: Record<string, string> = {
    keyword: "keywords",
    identifier: "identificadores",
    operator: "operadores",
    "literal:number": "números",
    "literal:string": "strings",
    "literal:bool": "booleanos",
    "literal:null": "nulos",
    comment: "comentarios",
    delimiter: "delimitadores",
    newline: "saltos",
  };
  return labels[category] ?? category;
}

export function categoryColor(category: string): string {
  const colors: Record<string, string> = {
    keyword: "#d4ff4f",
    identifier: "#b9b6ae",
    operator: "#8fd3ff",
    "literal:number": "#ffb86b",
    "literal:string": "#66e3cf",
    "literal:bool": "#ff7a45",
    "literal:null": "#ff7a45",
    comment: "#77767e",
    delimiter: "#8f8d87",
    newline: "#3f3f46",
  };
  return colors[category] ?? "#8f8d87";
}

export function copyText(value: string): Promise<void> {
  if (navigator.clipboard?.writeText) return navigator.clipboard.writeText(value);
  return Promise.reject(new Error("Clipboard no disponible"));
}
