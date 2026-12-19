import { useMemo, useRef, useState } from "react";
import type { DragEvent } from "react";
import CodeMirror from "@uiw/react-codemirror";
import { EditorView } from "@codemirror/view";
import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import { tags } from "@lezer/highlight";
import { javascript } from "@codemirror/lang-javascript";
import { python } from "@codemirror/lang-python";
import { rust } from "@codemirror/lang-rust";
import {
  FileCode2,
  LoaderCircle,
  ScanSearch,
  Upload,
  Waypoints,
} from "lucide-react";
import type { Language } from "../lib/types";
import { cn } from "../lib/utils";
import { Select } from "./ui/Select";

const LANGUAGE_OPTIONS = [
  { value: "auto", label: "Auto" },
  { value: "generic", label: "Genérico" },
  { value: "clike", label: "C-like" },
  { value: "python", label: "Python" },
  { value: "rust", label: "Rust" },
];

const highlight = HighlightStyle.define([
  { tag: tags.keyword, color: "#ff9a6b" },
  { tag: [tags.string, tags.special(tags.string)], color: "#d4ff4f" },
  { tag: [tags.comment, tags.lineComment, tags.blockComment], color: "#6f6e77", fontStyle: "italic" },
  { tag: [tags.function(tags.variableName), tags.definition(tags.variableName)], color: "#66e3cf" },
  { tag: [tags.number, tags.bool, tags.null], color: "#ffb86b" },
  { tag: tags.operator, color: "#b9b6ae" },
  { tag: [tags.typeName, tags.className, tags.namespace], color: "#8fd3ff" },
  { tag: [tags.propertyName, tags.attributeName], color: "#d9c9ff" },
  { tag: tags.punctuation, color: "#85838a" },
]);

const editorTheme = EditorView.theme(
  {
    "&": {
      backgroundColor: "transparent",
      color: "#f3f0e8",
      fontSize: "12.5px",
    },
    ".cm-scroller": {
      fontFamily: "var(--font-mono)",
      lineHeight: "1.7",
      overflow: "auto",
    },
    ".cm-content": {
      padding: "14px 0 20px",
      caretColor: "#d4ff4f",
    },
    ".cm-gutters": {
      backgroundColor: "transparent",
      color: "#52525b",
      border: "none",
      paddingLeft: "6px",
    },
    ".cm-lineNumbers .cm-gutterElement": {
      padding: "0 10px 0 6px",
    },
    ".cm-activeLine": {
      backgroundColor: "rgba(212,255,79,0.035)",
    },
    ".cm-activeLineGutter": {
      backgroundColor: "transparent",
      color: "#d4ff4f",
    },
    ".cm-selectionBackground, &.cm-focused .cm-selectionBackground, ::selection": {
      backgroundColor: "rgba(212,255,79,0.17) !important",
    },
    ".cm-cursor": {
      borderLeftColor: "#d4ff4f",
    },
    ".cm-focused": {
      outline: "none",
    },
    ".cm-panels": {
      backgroundColor: "#111113",
      color: "#f3f0e8",
    },
    ".cm-tooltip": {
      backgroundColor: "#18181b",
      border: "1px solid #2a2a2f",
    },
  },
  { dark: true },
);

function languageExtension(language: Language, filename: string) {
  const extension = filename.split(".").pop()?.toLowerCase() ?? "";
  const effective =
    language === "auto"
      ? extension === "rs"
        ? "rust"
        : extension === "py"
          ? "python"
          : ["c", "h", "cc", "cpp", "hpp", "js", "jsx", "ts", "tsx", "java", "go"].includes(extension)
            ? "clike"
            : "generic"
      : language;

  if (effective === "rust") return rust();
  if (effective === "python") return python();
  if (effective === "clike") return javascript();
  return [];
}

interface SourcePanelProps {
  source: string;
  filename: string;
  language: Language;
  byteLength: number;
  byteLimit: number;
  overLimit: boolean;
  analyzing: boolean;
  onSourceChange: (source: string) => void;
  onFilenameChange: (filename: string) => void;
  onLanguageChange: (language: Language) => void;
  onFile: (file: File) => void;
  onAnalyze: () => void;
}

export function SourcePanel({
  source,
  filename,
  language,
  byteLength,
  byteLimit,
  overLimit,
  analyzing,
  onSourceChange,
  onFilenameChange,
  onLanguageChange,
  onFile,
  onAnalyze,
}: SourcePanelProps) {
  const inputRef = useRef<HTMLInputElement>(null);
  const [dragging, setDragging] = useState(false);

  const extensions = useMemo(
    () => [
      EditorView.lineWrapping,
      syntaxHighlighting(highlight),
      EditorView.contentAttributes.of({ "aria-label": "Código fuente" }),
      languageExtension(language, filename),
    ],
    [language, filename],
  );

  function handleDrop(event: DragEvent<HTMLDivElement>) {
    event.preventDefault();
    setDragging(false);
    const file = event.dataTransfer.files.item(0);
    if (file) onFile(file);
  }

  return (
    <section className="panel overflow-hidden" aria-labelledby="source-heading">
      <header className="flex items-start justify-between gap-4 border-b border-line/70 px-4 py-4">
        <div>
          <p className="eyebrow">01 / fuente</p>
          <h2 id="source-heading" className="mt-1 font-display text-lg tracking-[-0.02em]">
            El código
          </h2>
        </div>
        <div className="w-[7.25rem]">
          <Select
            value={language}
            onValueChange={(value) => onLanguageChange(value as Language)}
            options={LANGUAGE_OPTIONS}
            ariaLabel="Lenguaje del código"
            className="h-9 text-xs"
          />
        </div>
      </header>

      <div className="space-y-3 p-4">
        <div
          className={cn(
            "relative overflow-hidden rounded-xl border bg-night/60 transition-colors",
            dragging ? "border-lime/70 bg-lime/[0.03]" : "border-line/80",
          )}
          onDragEnter={(event) => {
            event.preventDefault();
            setDragging(true);
          }}
          onDragOver={(event) => {
            event.preventDefault();
            setDragging(true);
          }}
          onDragLeave={(event) => {
            if (!event.currentTarget.contains(event.relatedTarget as Node | null)) {
              setDragging(false);
            }
          }}
          onDrop={handleDrop}
        >
          <div className="flex items-center gap-2 border-b border-line/60 px-3 py-2.5">
            <FileCode2 className="size-3.5 shrink-0 text-lime/80" />
            <input
              value={filename}
              onChange={(event) => onFilenameChange(event.target.value)}
              aria-label="Nombre del archivo"
              maxLength={120}
              spellCheck={false}
              className="min-w-0 flex-1 bg-transparent font-mono text-[11px] text-bone outline-none placeholder:text-muted"
              placeholder="input.txt"
            />
            <span
              className={cn(
                "shrink-0 font-mono text-[10px] tabular-nums",
                overLimit ? "text-coral" : "text-muted",
              )}
            >
              {(byteLength / 1024).toFixed(1)} KiB
            </span>
            <button
              type="button"
              onClick={() => inputRef.current?.click()}
              className="inline-flex shrink-0 items-center gap-1 rounded-md border border-line px-2 py-1 font-mono text-[10px] uppercase tracking-[0.12em] text-muted transition-colors hover:border-lime/40 hover:text-lime"
            >
              <Upload className="size-3" />
              Subir
            </button>
            <input
              ref={inputRef}
              type="file"
              className="sr-only"
              accept=".rs,.py,.c,.h,.cc,.cpp,.hpp,.js,.jsx,.ts,.tsx,.java,.go,.txt,text/plain"
              onChange={(event) => {
                const file = event.target.files?.item(0);
                if (file) onFile(file);
                event.target.value = "";
              }}
              aria-label="Subir archivo de código"
            />
          </div>

          <div className="max-h-[21rem] min-h-[15rem] overflow-auto">
            <CodeMirror
              value={source}
              height="21rem"
              theme={editorTheme}
              extensions={extensions}
              basicSetup={{
                lineNumbers: true,
                foldGutter: false,
                highlightActiveLine: true,
                autocompletion: false,
                searchKeymap: false,
              }}
              onChange={onSourceChange}
              placeholder="Pega código, arrastra un archivo o elige un ejemplo…"
            />
          </div>

          {dragging ? (
            <div className="pointer-events-none absolute inset-0 grid place-items-center bg-night/80 backdrop-blur-[2px]">
              <div className="flex flex-col items-center gap-3 rounded-2xl border border-dashed border-lime/60 bg-lime/[0.06] px-8 py-7 text-center">
                <Upload className="size-6 text-lime" />
                <p className="text-sm font-medium text-bone">Suelta el archivo aquí</p>
                <p className="font-mono text-[10px] uppercase tracking-[0.16em] text-muted">
                  .rs · .py · .c · .js · .ts
                </p>
              </div>
            </div>
          ) : null}
        </div>

        <div className="flex items-center justify-between gap-3 font-mono text-[10px] text-muted">
          <span className="inline-flex items-center gap-1.5">
            <Waypoints className="size-3 text-lime/70" />
            nunca se ejecuta
          </span>
          <span className={cn("tabular-nums", overLimit && "text-coral")}>
            {overLimit
              ? `excede el límite de ${(byteLimit / 1024).toFixed(0)} KiB`
              : `límite ${(byteLimit / 1024).toFixed(0)} KiB`}
          </span>
        </div>
      </div>

      <footer className="flex items-center justify-between gap-3 border-t border-line/70 bg-night/30 px-4 py-3">
        <button
          type="button"
          onClick={onAnalyze}
          disabled={analyzing || overLimit || !source.trim()}
          title={overLimit ? "El código supera el límite de tamaño" : undefined}
          className="group inline-flex h-10 items-center gap-2 rounded-xl bg-lime px-4 text-sm font-semibold text-night transition-[transform,background-color] hover:bg-lime/90 active:scale-[0.98] disabled:cursor-not-allowed disabled:opacity-40"
        >
          {analyzing ? (
            <LoaderCircle className="size-4 animate-spin" />
          ) : (
            <ScanSearch className="size-4" />
          )}
          {analyzing ? "Analizando…" : "Analizar"}
        </button>
        <span className="hidden items-center gap-1 font-mono text-[10px] text-muted sm:flex">
          <kbd>⌘</kbd>
          <span>+</span>
          <kbd>↵</kbd>
        </span>
      </footer>
    </section>
  );
}
