type Decoder<T> = (value: unknown) => T;

function invalid(): never {
  throw new Error("Unexpected Jobs API response.");
}

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function object<T>(fields: { [K in keyof T]: Decoder<T[K]> }): Decoder<T> {
  return (value) => {
    if (!record(value)) invalid();
    const result = {} as T;
    for (const key in fields) {
      result[key] = fields[key](value[key]);
    }
    return result;
  };
}

function list<T>(decode: Decoder<T>): Decoder<T[]> {
  return (value) => Array.isArray(value) ? value.map(decode) : invalid();
}

function nullable<T>(decode: Decoder<T>): Decoder<T | null> {
  return (value) => value === null ? null : decode(value);
}

function oneOf<const T extends string | number>(...choices: T[]): Decoder<T> {
  return (value) => choices.find((choice) => choice === value) ?? invalid();
}

const text = (v: unknown) => typeof v === "string" ? v : invalid();
const flag = (v: unknown) => typeof v === "boolean" ? v : invalid();
const number = (v: unknown) =>
  typeof v === "number" && Number.isFinite(v) && v >= 0 ? v : invalid();
const count = (v: unknown) => Number.isSafeInteger(v) ? number(v) : invalid();
const epoch = (v: unknown) => count(v) <= 8_640_000_000_000 ? count(v) : invalid();
const timestamp = (v: unknown) => {
  const date = text(v).replace(" UTC", "Z").replace(" ", "T");
  return Number.isFinite(Date.parse(date)) ? date : invalid();
};

const level = oneOf(1, 2, 3);
const profile = object({
  density: level,
  verbosity: level,
  capabilities: object({
    flow: flag,
    history: flag,
    failure_groups: flag,
    individual_runs: flag,
    percentiles: flag,
    classes: flag,
    diagnostics: flag,
  }),
});
const health = object({
  sampled_at: epoch,
  stale: flag,
  dropped: count,
  buffered: count,
  flush_ms: number,
  incidents: list(object({ at: epoch, message: text })),
});
const rates = {
  incoming: nullable(number),
  processed: number,
  failed: number,
  source: oneOf("estimated", "measured", "unknown"),
};
const history = object({
  step: (v: unknown) => count(v) > 0 ? count(v) : invalid(),
  points: list(object({
    ...rates,
    at: epoch,
    backlog: nullable(count),
    avg_ms: nullable(number),
    p95_ms: nullable(number),
  })),
});
const jobClass = object({ name: text, count, avg_ms: number, p95_ms: number });
const target = { connection: text, queue: text };
const job = { ...target, job_id: text, name: text };
const run = object({
  ...job,
  attempt: count,
  outcome: text,
  duration_ms: number,
  finished_at: timestamp,
});
const failure = { ...job, error: text, failed_at: timestamp };
const failedJobs = list(object(failure));
const group = object({ ...target, id: text, name: text, error: text, count });
const overview = object({
  mode: oneOf("database", "redis", "sqs", "cloud", "other"),
  implemented: flag,
  connection: text,
  totals: object({
    pending: count,
    delayed: count,
    reserved: count,
    processed: nullable(count),
    failed: nullable(count),
    avg_ms: nullable(number),
    oldest_seconds: nullable(count),
  }),
  queues: list(object({
    ...target,
    pending: nullable(count),
    delayed: nullable(count),
    reserved: nullable(count),
    paused: flag,
    oldest_seconds: nullable(count),
    rates: nullable(object(rates)),
  })),
  workers: list(object({
    id: text,
    host: text,
    pid: count,
    connection: text,
    queues: text,
    alive: flag,
    started_at: timestamp,
    last_seen_at: timestamp,
  })),
  recent: list(run),
  failed: count,
  paused: flag,
});
export const decodeSnapshot = object({
  overview,
  failed_jobs: failedJobs,
  profile,
  health,
  groups: list(group),
});
const retry = object({ requested: count, retried: count, failed: count });
export type Snapshot = ReturnType<typeof decodeSnapshot>;
export type Overview = Snapshot["overview"];
export type QueueRow = Overview["queues"][number];
export type Run = ReturnType<typeof run>;
export type FailedJob = Snapshot["failed_jobs"][number];
export type Group = ReturnType<typeof group>;
export type History = ReturnType<typeof history>;
export type Minutes = 15 | 60 | 360 | 1440 | 10080;
export type Level = 1 | 2 | 3;

function csrfHeaders(): Record<string, string> {
  const token = document.cookie
    .split("; ")
    .find((part) => part.startsWith("XSRF-TOKEN="))
    ?.slice("XSRF-TOKEN=".length);
  if (token === undefined) {
    return {};
  }
  return { "X-XSRF-TOKEN": decodeURIComponent(token) };
}

async function request<T>(path: string, decode: Decoder<T>, options: RequestInit): Promise<T> {
  const response = await fetch(`/api/jobs/${path}`, {
    cache: "no-store",
    credentials: "same-origin",
    ...options,
    headers: { accept: "application/json", ...csrfHeaders(), ...options.headers },
  });
  if (!response.ok) {
    throw new Error(`${options.method ?? "GET"} /api/jobs/${path.split("?")[0]} failed (${response.status}).`);
  }
  return decode(await response.json());
}

export const fetchSnapshot = (signal: AbortSignal) => request("snapshot", decodeSnapshot, { signal });
export const saveProfile = (verbosity: Level, density: Level) =>
  request("profile", decodeSnapshot, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ verbosity, density }),
  });
export const fetchHistory = (minutes: Minutes, signal: AbortSignal) =>
  request(`history?minutes=${minutes}`, history, { signal });
export const fetchClasses = (signal: AbortSignal) => request("classes", list(jobClass), { signal });

export function fetchRuns(page: number, id: string, slow: boolean, signal: AbortSignal) {
  const query = new URLSearchParams({ page: String(page) });
  if (id) query.set("job_id", id);
  if (slow) query.set("slow", "true");
  return request(`runs?${query}`, object({ runs: list(run), more: flag }), { signal });
}

export function fetchFailures(page: number, groupId: string | undefined, signal: AbortSignal) {
  const query = new URLSearchParams({ page: String(page) });
  if (groupId) query.set("group", groupId);
  return request(`failed?${query}`, failedJobs, { signal });
}

export const fetchFailure = (id: string, signal: AbortSignal) =>
  request(`failed/${encodeURIComponent(id)}`, object({ ...failure, payload: text }), { signal });

export type Action =
  | { kind: "pause" | "continue"; queue?: string }
  | { kind: "restart" }
  | { kind: "forget" | "retry"; job: FailedJob }
  | { kind: "group"; group: Group }
  | { kind: "retry-all"; count: number };

export async function execute(action: Action) {
  const post = { method: "POST" };
  switch (action.kind) {
    case "retry":
      return request(`failed/${encodeURIComponent(action.job.job_id)}/retry`, retry, post);
    case "group":
      return request(`groups/${encodeURIComponent(action.group.id)}/retry`, retry, post);
    case "retry-all":
      return request("failed/retry-all", retry, post);
    case "forget":
      await request(`failed/${encodeURIComponent(action.job.job_id)}/forget`, overview, post);
      break;
    case "restart":
      await request("restart", overview, post);
      break;
    case "pause":
    case "continue":
      await request(`queues/${action.kind}`, overview, {
        ...post,
        headers: { "content-type": "application/json" },
        body: JSON.stringify(action.queue === undefined ? { all: true } : { queue: action.queue }),
      });
  }
}
