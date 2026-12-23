export type QueueStatus = {
  waiting: number;
  running: number;
  failed: number;
  avg_ms: number | null;
};

export type Completeness = {
  name: string;
  count: number;
  total: number;
  percent: number;
};

export type Fact = {
  name: string;
  value: string;
  stale: boolean;
};

export type Problem = {
  source: string;
  message: string;
  since: string | null;
};

export type SourceStatus = {
  key: string;
  name: string;
  host: string;
  mode: string;
  phase: string | null;
  progress: number;
  eta_seconds: number | null;
  errors: number;
  enabled: boolean;
  completeness: Completeness[];
  freshness: Fact[];
  problems: Problem[];
};

export type Dashboard = {
  updated_at: string;
  queues: QueueStatus;
  sources: SourceStatus[];
  problems: Problem[];
};

async function readJson<T>(path: string): Promise<T> {
  const response = await fetch(path);
  if (!response.ok) {
    throw new Error(`GET ${path} failed with ${response.status}`);
  }
  return (await response.json()) as T;
}

export function fetchDashboard(): Promise<Dashboard> {
  return readJson<Dashboard>("/api/sources");
}

export function fetchSource(key: string): Promise<SourceStatus> {
  return readJson<SourceStatus>(`/api/sources/${key}`);
}

export function fetchQueues(): Promise<QueueStatus> {
  return readJson<QueueStatus>("/api/queues");
}
