import { useQuery } from "@tanstack/react-query";
import { useMemo, useState } from "react";

import {
  fetchDashboard,
  statisticsCalculatedAt,
  totalStatistic,
  type SourceStatus,
  type Statistic,
} from "./api";
import { formatBytes, formatCompact, formatCount, formatEta, formatPercent, modeLabel } from "./format";

const filters = [
  "all",
  "backlog",
  "backfilling",
  "initializing",
  "normal",
  "paused",
  "disabled",
  "unavailable",
  "unknown",
] as const;

type Filter = (typeof filters)[number];

export function DashboardPage() {
  const dashboard = useQuery({
    queryKey: ["dashboard"],
    queryFn: fetchDashboard,
    refetchInterval: 30_000,
  });
  const [filter, setFilter] = useState<Filter>("all");
  const [open, setOpen] = useState<string | null>(null);

  const sources = useMemo(() => {
    const rows = dashboard.data?.sources ?? [];
    if (filter === "all") {
      return rows;
    }
    return rows.filter((source) => source.mode === filter);
  }, [dashboard.data, filter]);

  return (
    <section className="flex flex-col gap-6">
      <header className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 className="text-xl font-semibold">Sources</h1>
          <p className="text-sm text-muted-foreground">
            {dashboard.data
              ? `${dashboard.data.sources.length} sources · updated ${dashboard.data.updated_at}`
              : "Loading sources"}
          </p>
        </div>
      </header>

      {dashboard.data ? (
        <div className="grid gap-3 sm:grid-cols-4">
          <Stat label="Waiting" value={formatCount(dashboard.data.queues.waiting)} />
          <Stat label="Running" value={formatCount(dashboard.data.queues.running)} />
          <Stat label="Failed" value={formatCount(dashboard.data.queues.failed)} />
          <Stat
            label="Average time"
            value={
              dashboard.data.queues.avg_ms === null
                ? "—"
                : `${Math.round(dashboard.data.queues.avg_ms)} ms`
            }
          />
        </div>
      ) : null}

      {dashboard.data ? <Totals sources={dashboard.data.sources} /> : null}

      {dashboard.data && dashboard.data.problems.length > 0 ? (
        <div className="rounded-xl border border-red-200 bg-red-50 p-4 text-sm text-red-950">
          <p className="font-medium">
            {dashboard.data.problems.length} problems
          </p>
          <ul className="mt-2 flex flex-col gap-1">
            {dashboard.data.problems.map((problem) => (
              <li key={`${problem.source}-${problem.message}`}>
                <span className="font-medium">{problem.source}</span>
                {" · "}
                {problem.message}
                {problem.since ? ` · ${problem.since}` : ""}
              </li>
            ))}
          </ul>
        </div>
      ) : null}

      <div className="flex flex-wrap gap-2">
        {filters.map((item) => (
          <button
            key={item}
            type="button"
            className={`rounded-full px-3 py-1 text-sm ${
              filter === item
                ? "bg-primary text-primary-foreground"
                : "bg-muted text-muted-foreground"
            }`}
            onClick={() => setFilter(item)}
          >
            {item === "all" ? "All" : modeLabel(item)}
          </button>
        ))}
      </div>

      {dashboard.isPending ? <p>Loading /api/sources…</p> : null}
      {dashboard.isError ? <p>{dashboard.error.message}</p> : null}

      <div className="flex flex-col gap-3">
        {sources.map((source) => (
          <SourceRow
            key={source.key}
            source={source}
            open={open === source.key}
            onToggle={() =>
              setOpen((current) => (current === source.key ? null : source.key))
            }
          />
        ))}
      </div>
    </section>
  );
}

function Totals({ sources }: { sources: SourceStatus[] }) {
  const calculatedAt = statisticsCalculatedAt(sources);
  return (
    <div className="flex flex-col gap-2">
      <div className="grid gap-3 sm:grid-cols-3">
        <Stat
          label="Packages in all registries"
          value={formatCount(totalStatistic(sources, "packages_total"))}
        />
        <Stat
          label="Records (estimated)"
          value={formatCount(totalStatistic(sources, "rows_total"))}
        />
        <Stat label="Size" value={formatBytes(totalStatistic(sources, "bytes_total"))} />
      </div>
      <p className="text-xs text-muted-foreground">
        {calculatedAt
          ? `Calculated hourly, last on ${new Date(calculatedAt).toLocaleString()}. Size covers the database, not downloaded files.`
          : "Statistics are calculated hourly and are not available yet."}
      </p>
    </div>
  );
}

function short(statistic: Statistic): string {
  if (statistic.unit === "bytes") return formatBytes(statistic.value);
  const value = formatCompact(statistic.value);
  return statistic.estimated && statistic.value !== null ? `~${value}` : value;
}

function exact(statistic: Statistic): string {
  return `${formatCount(statistic.value)} ${statistic.unit}${statistic.estimated ? " (estimated)" : ""}`;
}

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-xl bg-card p-4 ring-1 ring-foreground/10">
      <p className="text-xs text-muted-foreground">{label}</p>
      <p className="mt-1 text-lg font-medium">{value}</p>
    </div>
  );
}

function SourceRow({
  source,
  open,
  onToggle,
}: {
  source: SourceStatus;
  open: boolean;
  onToggle: () => void;
}) {
  return (
    <article className="rounded-xl bg-card ring-1 ring-foreground/10">
      <button
        type="button"
        className="flex w-full flex-wrap items-center gap-3 px-4 py-3 text-left"
        onClick={onToggle}
      >
        <div className="min-w-40 flex-1">
          <p className="font-medium">{source.name}</p>
          <p className="text-xs text-muted-foreground">{source.host}</p>
        </div>
        {source.statistics.map((statistic) => (
          <span key={statistic.key} className="w-24 text-sm">
            <span className="block text-xs text-muted-foreground">{statistic.label}</span>
            <span title={exact(statistic)}>{short(statistic)}</span>
          </span>
        ))}
        <span className="rounded-full bg-muted px-2 py-0.5 text-xs">
          {modeLabel(source.mode)}
        </span>
        <span className="text-sm text-muted-foreground">
          {source.phase ?? "—"}
        </span>
        <span className="w-16 text-sm font-medium">
          {source.mode === "unavailable" ? "—" : formatPercent(source.progress)}
        </span>
        <span className="w-20 text-sm text-muted-foreground">
          {formatEta(source.eta_seconds)}
        </span>
        <span className="w-16 text-sm">{source.errors} errors</span>
      </button>
      {open ? (
        <div className="grid gap-4 border-t px-4 py-4 md:grid-cols-2">
          <div>
            <h2 className="text-sm font-medium">Completeness</h2>
            <ul className="mt-2 flex flex-col gap-2">
              {source.completeness.map((item) => (
                <li key={item.name}>
                  <div className="flex justify-between text-sm">
                    <span>{item.name}</span>
                    <span>
                      {formatCount(item.count)} · {formatPercent(item.percent)}
                      {item.eta_seconds !== null ? ` · ETA ${formatEta(item.eta_seconds)}` : ""}
                    </span>
                  </div>
                  {item.percent !== null ? <div className="mt-1 h-1.5 rounded-full bg-muted">
                    <div
                      className="h-1.5 rounded-full bg-primary"
                      style={{ width: `${item.percent}%` }}
                    />
                  </div> : null}
                </li>
              ))}
            </ul>
          </div>
          <div>
            <h2 className="text-sm font-medium">Freshness</h2>
            <dl className="mt-2 grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
              {source.freshness.map((item) => (
                <div key={item.name} className="contents">
                  <dt className="text-muted-foreground">{item.name}</dt>
                  <dd className={item.stale ? "text-red-700" : undefined}>
                    {item.value}
                  </dd>
                </div>
              ))}
            </dl>
            <a className="mt-4 inline-block text-sm underline" href="/jobs">
              Queue dashboard
            </a>
          </div>
        </div>
      ) : null}
    </article>
  );
}
