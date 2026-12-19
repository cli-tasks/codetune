import type {
  AnalyzeResponse,
  ComposeBody,
  ComposeMeta,
  Example,
  Meta,
} from "./types";

export class ApiError extends Error {
  status: number;

  constructor(message: string, status: number) {
    super(message);
    this.name = "ApiError";
    this.status = status;
  }
}

async function readError(response: Response): Promise<string> {
  try {
    const payload = (await response.json()) as { error?: unknown };
    if (typeof payload.error === "string") return payload.error;
  } catch {
    // The server may return plain text for body-limit or proxy errors.
  }
  return `Error ${response.status}`;
}

async function requestJson<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(path, {
    ...init,
    headers: {
      "Content-Type": "application/json",
      ...init?.headers,
    },
  });
  if (!response.ok) throw new ApiError(await readError(response), response.status);
  return (await response.json()) as T;
}

export function getMeta(): Promise<Meta> {
  return requestJson<Meta>("/api/meta");
}

export function getExamples(): Promise<Example[]> {
  return requestJson<Example[]>("/api/examples");
}

export function analyze(body: ComposeBody): Promise<AnalyzeResponse> {
  return requestJson<AnalyzeResponse>("/api/analyze", {
    method: "POST",
    body: JSON.stringify(body),
  });
}

function header(response: Response, name: string): string {
  return response.headers.get(name) ?? "";
}

export async function compose(
  body: ComposeBody,
): Promise<{ blob: Blob; meta: ComposeMeta }> {
  const response = await fetch("/api/compose", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!response.ok) throw new ApiError(await readError(response), response.status);
  return {
    blob: await response.blob(),
    meta: {
      hash: header(response, "x-codetune-hash"),
      duration: header(response, "x-codetune-duration"),
      sampleRate: header(response, "x-codetune-sample-rate"),
      sections: header(response, "x-codetune-sections"),
      bases: header(response, "x-codetune-bases"),
      events: header(response, "x-codetune-events"),
      notes: header(response, "x-codetune-notes"),
      size: header(response, "x-codetune-size"),
      filename: body.filename,
    },
  };
}

export async function midi(body: ComposeBody): Promise<Blob> {
  const response = await fetch("/api/midi", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!response.ok) throw new ApiError(await readError(response), response.status);
  return response.blob();
}

export function download(blob: Blob, filename: string) {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  anchor.rel = "noopener";
  document.body.append(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}
