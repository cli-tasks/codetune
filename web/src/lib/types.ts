export type Language = "auto" | "generic" | "clike" | "python" | "rust";
export type Profile = "default" | "chiptune";

export interface Options {
  key: string;
  scale: string;
  tempo: number;
  sampleRate: number;
  duration: number;
  seed: number;
  profile: Profile;
  loopBars: number;
}

export interface Span {
  kind: "block" | "loop" | "conditional" | "function";
  start_line: number;
  end_line: number;
  depth: number;
  label: string;
}

export interface FunctionInfo {
  name: string;
  start_line: number;
  end_line: number;
  depth: number;
  is_entry: boolean;
}

export interface Structure {
  total_lines: number;
  max_depth: number;
  blocks: Span[];
  loops: Span[];
  conditionals: Span[];
  functions: FunctionInfo[];
}

export interface SoundEvent {
  index: number;
  text: string;
  category: string;
  line: number;
  column: number;
  pitch_hint: number;
  duration_hint: number;
  velocity_hint: number;
  timbre_hint: string;
  tags: string[];
  source: "value" | "term" | "default" | "builtin";
}

export interface NoteSummary {
  count: number;
  beats: number;
  midiRange: [number, number] | null;
}

export interface ConfigSummary {
  key: string;
  scale: string;
  tempo: number;
  sampleRate: number;
  seed: number;
  duration: number;
  profile: string;
  loopBars: number;
}

export interface AnalyzeResponse {
  filename: string;
  language: string;
  sourceBytes: number;
  lines: number;
  tokens: number;
  eventTotal: number;
  eventsTruncated: boolean;
  events: SoundEvent[];
  categories: Record<string, number>;
  structure: Structure;
  notes: NoteSummary;
  config: ConfigSummary;
}

export interface Example {
  id: string;
  name: string;
  language: string;
  lines: number;
  source: string;
}

export interface Meta {
  keys: string[];
  scales: string[];
  profiles: Profile[];
  languages: Language[];
  sampleRates: number[];
  limits: {
    minDuration: number;
    maxDuration: number;
    maxSourceBytes: number;
    tempo: [number, number];
  };
  defaults: Options;
}

export interface ComposeMeta {
  hash: string;
  duration: string;
  sampleRate: string;
  sections: string;
  bases: string;
  events: string;
  notes: string;
  size: string;
  filename: string;
}

export interface ComposeBody {
  filename: string;
  source: string;
  language: Language;
  options: Options;
}

export interface Track {
  url: string;
  blob: Blob;
  meta: ComposeMeta;
}

export const DEFAULT_OPTIONS: Options = {
  key: "C",
  scale: "minor",
  tempo: 120,
  sampleRate: 44100,
  duration: 60,
  seed: 1,
  profile: "default",
  loopBars: 4,
};
