export type Mode = "database" | "redis" | "sqs" | "cloud" | "other";

export type Totals = {
  pending: number;
  delayed: number;
  reserved: number;
  processed: number;
  failed: number;
  avg_ms: number | null;
  oldest_seconds: number | null;
};

export type QueueRow = {
  connection: string;
  queue: string;
  pending: number | null;
  delayed: number | null;
  reserved: number | null;
  paused: boolean;
  oldest_seconds: number | null;
};

export type Worker = {
  id: string;
  host: string;
  pid: number;
  connection: string;
  queues: string;
  alive: boolean;
  started_at: string;
  last_seen_at: string;
};

export type Overview = {
  mode: Mode;
  implemented: boolean;
  connection: string;
  totals: Totals;
  queues: QueueRow[];
  workers: Worker[];
  recent: unknown[];
  failed: number;
  paused: boolean;
};

export type FailedJob = {
  job_id: string;
  name: string;
  connection: string;
  queue: string;
  payload: string;
  error: string;
  failed_at: string;
};

export type Snapshot = {
  overview: Overview;
  failed_jobs: FailedJob[];
};

async function readJson<T>(path: string): Promise<T> {
  const response = await fetch(path, { headers: { accept: "application/json" } });
  if (!response.ok) {
    throw new Error(`GET ${path} failed with ${response.status}`);
  }
  return (await response.json()) as T;
}

export async function fetchSnapshot(): Promise<Snapshot> {
  return readJson<Snapshot>("/api/jobs/snapshot");
}

async function post(path: string, body?: unknown): Promise<void> {
  const response = await fetch(path, {
    method: "POST",
    headers: {
      accept: "application/json",
      ...(body === undefined ? {} : { "content-type": "application/json" }),
    },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (!response.ok) {
    throw new Error(`POST ${path} failed with ${response.status}`);
  }
}

export function pauseAll(): Promise<void> {
  return post("/api/jobs/queues/pause", { all: true });
}

export function continueAll(): Promise<void> {
  return post("/api/jobs/queues/continue", { all: true });
}

export function pauseQueue(queue: string): Promise<void> {
  return post("/api/jobs/queues/pause", { queue });
}

export function continueQueue(queue: string): Promise<void> {
  return post("/api/jobs/queues/continue", { queue });
}

export function retryFailed(id: string): Promise<void> {
  return post(`/api/jobs/failed/${id}/retry`);
}

export function forgetFailed(id: string): Promise<void> {
  return post(`/api/jobs/failed/${id}/forget`);
}

export function retryAllFailed(): Promise<void> {
  return post("/api/jobs/failed/retry-all");
}
