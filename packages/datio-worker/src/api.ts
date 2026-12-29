export type QueueStatus = {
  waiting: number;
  running: number;
  failed: number;
  avg_ms: number | null;
};

export type Completeness = {
  name: string;
  count: number | null;
  total: number | null;
  percent: number | null;
  eta_seconds: number | null;
};

export type Fact = {
  name: string;
  value: string;
  stale: boolean;
};

export type Statistic = {
  key: string;
  label: string;
  value: number | null;
  unit: string;
  estimated: boolean;
  observed_at: string;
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
  progress: number | null;
  eta_seconds: number | null;
  errors: number;
  enabled: boolean;
  completeness: Completeness[];
  freshness: Fact[];
  statistics: Statistic[];
  problems: Problem[];
};

type Snapshot = {
  source: { key: string; name: string; homepage_url: string | null };
  status: {
    platform_id: string;
    mode: string;
    phase: string | null;
    health: string;
    enabled: boolean;
    collected_at: string | null;
    last_success_at: string | null;
    error_message: string | null;
    last_error_at: string | null;
    collection_error_message: string | null;
    collection_error_at: string | null;
    statistics_error_message: string | null;
    statistics_error_at: string | null;
  } | null;
  stale: boolean;
  metrics: {
    key: string;
    value: number | null;
    accuracy: string;
    unit: string;
  }[];
  progress: {
    key: string;
    mode: string;
    state: string;
    completed_units: number | null;
    total_units: number | null;
    percent: number | null;
    eta_seconds: number | null;
  }[];
  statistics: {
    key: string;
    label: string;
    value: number | null;
    unit: string;
    accuracy: string;
    observed_at: string;
  }[];
};

function label(key: string): string {
  return key.replaceAll("_", " ");
}

function present(row: Snapshot): SourceStatus {
  const status = row.status;
  const current = row.progress.find((progress) => progress.mode === status?.mode);
  const problems: Problem[] = [];
  if (status?.error_message) {
    problems.push({ source: row.source.key, message: status.error_message, since: status.last_error_at });
  }
  if (status?.collection_error_message) {
    problems.push({ source: row.source.key, message: status.collection_error_message, since: status.collection_error_at });
  }
  if (status?.statistics_error_message) {
    problems.push({ source: row.source.key, message: status.statistics_error_message, since: status.statistics_error_at });
  }
  if (row.stale) {
    problems.push({ source: row.source.key, message: status?.collected_at ? "Status observation is stale" : "Status has not been collected", since: status?.collected_at ?? null });
  }
  return {
    key: row.source.key,
    name: row.source.name,
    host: row.source.homepage_url ?? "",
    mode: status?.mode ?? "unknown",
    phase: status?.phase ?? null,
    progress: current?.percent ?? null,
    eta_seconds: row.stale ? null : current?.eta_seconds ?? null,
    errors: problems.length,
    enabled: status?.enabled ?? false,
    completeness: [
      ...row.metrics.map((metric) => ({
        name: `${label(metric.key)}${metric.accuracy === "estimated" ? " (estimated)" : ""} · ${metric.unit}`,
        count: metric.value, total: null, percent: null, eta_seconds: null,
      })),
      ...row.progress.map((progress) => ({
        name: `${modeLabelForProgress(progress.mode)} · ${progress.state}`,
        count: progress.completed_units, total: progress.total_units,
        percent: progress.percent, eta_seconds: row.stale ? null : progress.eta_seconds,
      })),
    ],
    freshness: [
      {name: "Status observation", value: status?.collected_at ?? "Not collected", stale: row.stale},
      {name: "Last successful work", value: status?.last_success_at ?? "Unknown", stale: false},
      {name: "Source health", value: status?.health ?? "unknown", stale: status?.health === "failed" || status?.health === "degraded"},
    ],
    statistics: row.statistics
      .map(({ accuracy, ...statistic }) => ({ ...statistic, estimated: accuracy === "estimated" }))
      .sort((a, b) => statisticOrder(a.key) - statisticOrder(b.key)),
    problems,
  };
}

function statisticOrder(key: string): number {
  // The main records of the source come first, whatever their key is.
  return ["rows_total", "bytes_total"].indexOf(key);
}

/** Adds one statistic over all sources, or null while no source has a value. */
export function totalStatistic(sources: SourceStatus[], key: string): number | null {
  const values = sources
    .flatMap((source) => source.statistics)
    .filter((statistic) => statistic.key === key && statistic.value !== null)
    .map((statistic) => statistic.value ?? 0);
  return values.length === 0 ? null : values.reduce((sum, value) => sum + value, 0);
}

/** The oldest calculation time of the enabled sources, so the overview never looks newer than it is. */
export function statisticsCalculatedAt(sources: SourceStatus[]): string | null {
  const times = sources
    .filter((source) => source.enabled)
    .flatMap((source) => source.statistics)
    .map((statistic) => statistic.observed_at)
    .sort((a, b) => Date.parse(a) - Date.parse(b));
  return times[0] ?? null;
}

function modeLabelForProgress(mode: string): string {
  return mode.charAt(0).toUpperCase() + mode.slice(1);
}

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

export async function fetchDashboard(): Promise<Dashboard> {
  const [data, queues] = await Promise.all([
    readJson<{platform: {observed_at: string | null}; sources: Snapshot[]}>("/api/sources"),
    fetchQueues(),
  ]);
  const sources = data.sources.map(present);
  const problems = sources.flatMap((source) => source.problems);
  if (queues.failed > 0) problems.push({source: "queues", message: `${queues.failed} failed jobs`, since: null});
  return {updated_at: data.platform.observed_at ?? "Not collected", queues, sources, problems};
}

export async function fetchSource(key: string): Promise<SourceStatus> {
  const data = await readJson<{observations: Snapshot[]}>(`/api/sources/${encodeURIComponent(key)}`);
  const row = data.observations[0];
  if (!row) throw new Error("Source not found");
  return present(row);
}

export function fetchQueues(): Promise<QueueStatus> {
  return readJson<QueueStatus>("/api/queues");
}
