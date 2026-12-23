import { useQuery } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import {
  fetchClasses,
  fetchFailure,
  fetchFailures,
  fetchRuns,
  type FailedJob,
  type Group,
} from "./api";
import { dateTime, duration, formatCount } from "./format";
import { Badge, Empty, Pagination, Panel, RequestError, Table, useDashboard } from "./ui";


function hashQuery() {
  return new URLSearchParams(location.hash.split("?")[1] ?? "");
}

function pageFromHash() {
  return Math.max(1, Number(hashQuery().get("page") ?? "1") || 1);
}

export function Runs({ slow = false }: { slow?: boolean }) {
  const { data: { profile } } = useDashboard();
  const [jobId, setJobId] = useState(() => hashQuery().get("job_id") ?? "");
  const page = pageFromHash();
  useEffect(() => {
    const sync = () => setJobId(hashQuery().get("job_id") ?? "");
    window.addEventListener("hashchange", sync);
    return () => window.removeEventListener("hashchange", sync);
  }, []);
  const runs = useQuery({
    queryKey: ["jobs", "runs", page, jobId, slow],
    queryFn: ({ signal }) => fetchRuns(page, jobId, slow, signal),
    enabled: profile.capabilities.individual_runs,
  });
  if (!profile.capabilities.individual_runs) {
    return <Empty>Individual runs are disabled at this verbosity.</Empty>;
  }
  return (
    <Panel title={slow ? "Slow jobs" : "Recent runs"} meta="Last 24 hours, capped per queue">
      <form className="toolbar" onSubmit={(event) => event.preventDefault()}>
        <input
          value={jobId}
          onChange={(event) => {
            const next = event.target.value.trim();
            setJobId(next);
            location.hash = next ? `jobs?job_id=${encodeURIComponent(next)}` : "jobs";
          }}
          placeholder="Find job by ID"
          aria-label="Find job by ID"
        />
      </form>
      {runs.isError ? <RequestError error={runs.error} retry={() => void runs.refetch()} /> : null}
      <Table
        rows={runs.data?.runs ?? []}
        rowKey={(run) => `${run.job_id}-${run.finished_at}-${run.attempt}`}
        empty={runs.isPending ? "Loading runs…" : "No recorded runs."}
        columns={[
          { label: "Job", cell: (run) => <span className="mono clip" title={run.job_id}>{run.name}</span> },
          { label: "Queue", cell: (run) => run.queue },
          { label: "Attempt", numeric: true, cell: (run) => formatCount(run.attempt) },
          { label: "Outcome", cell: (run) => <Badge tone={run.outcome === "failed" ? "bad" : "ok"}>{run.outcome}</Badge> },
          { label: "Runtime", numeric: true, cell: (run) => duration(run.duration_ms) },
          { label: "Finished", cell: (run) => dateTime(run.finished_at) },
        ]}
      />
      <Pagination page={page} more={runs.data?.more ?? false} href={(next) => `#jobs?page=${next}`} />
    </Panel>
  );
}

export function Failures({ grouped }: { grouped: boolean }) {
  const { data: { profile, groups, overview, failed_jobs }, act } = useDashboard();
  const page = pageFromHash();
  const [open, setOpen] = useState<FailedJob | null>(null);
  const list = useQuery({
    queryKey: ["jobs", "failed", page],
    queryFn: ({ signal }) => fetchFailures(page, undefined, signal),
    enabled: !grouped,
  });
  const detail = useQuery({
    queryKey: ["jobs", "failed", open?.job_id],
    queryFn: ({ signal }) => fetchFailure(open!.job_id, signal),
    enabled: Boolean(open) && profile.capabilities.diagnostics,
  });
  if (grouped && profile.capabilities.failure_groups) {
    return (
      <Panel title="Recent failures" meta="Grouped by exception" tools={
        overview.failed > 0 ? <button className="btn small" onClick={() => act({ kind: "retry-all", count: overview.failed })}>Retry all</button> : null
      }>
        <Table
          rows={groups}
          rowKey={(group) => group.id}
          empty="No open failures."
          columns={[
            { label: "Exception", cell: (group) => <div className="wrap-text"><strong>{group.name}</strong><div className="muted">{group.error}</div></div> },
            { label: "Queue", cell: (group) => group.queue },
            { label: "Events", numeric: true, cell: (group) => formatCount(group.count) },
            { label: "Retry", numeric: true, cell: (group: Group) => (
              <button className="btn small" onClick={() => act({ kind: "group", group })}>Retry all</button>
            ) },
          ]}
        />
      </Panel>
    );
  }
  const jobs = list.data ?? failed_jobs;
  return (
    <Panel title="Open failures" meta={`${formatCount(overview.failed)} awaiting resolution`} tools={
      overview.failed > 0 ? <button className="btn small" onClick={() => act({ kind: "retry-all", count: overview.failed })}>Retry all</button> : null
    }>
      {list.isError ? <RequestError error={list.error} retry={() => void list.refetch()} /> : null}
      <Table
        rows={jobs}
        rowKey={(job) => job.job_id}
        empty="No open failures."
        columns={[
          { label: "Job", cell: (job) => <button className="link" onClick={() => setOpen(job)}>{job.name}</button> },
          { label: "Queue", cell: (job) => job.queue },
          { label: "Error", cell: (job) => <div className="wrap-text">{job.error.split("\n")[0]}</div> },
          { label: "Failed", cell: (job) => dateTime(job.failed_at) },
          { label: "Actions", numeric: true, cell: (job) => (
            <span className="actions">
              <button className="btn small" onClick={() => act({ kind: "retry", job })}>Retry</button>
              <button className="btn small" onClick={() => act({ kind: "forget", job })}>Forget</button>
            </span>
          ) },
        ]}
      />
      {open && (
        <div className="detail">
          <p className="mono">{open.job_id}</p>
          <pre>{detail.data?.payload || open.error}</pre>
          <button className="btn small" onClick={() => setOpen(null)}>Close</button>
        </div>
      )}
      <Pagination page={page} more={(list.data?.length ?? 0) === 25} href={(next) => `#failures?page=${next}`} />
    </Panel>
  );
}

export function Classes() {
  const { data: { profile } } = useDashboard();
  const classes = useQuery({
    queryKey: ["jobs", "classes"],
    queryFn: ({ signal }) => fetchClasses(signal),
    enabled: profile.capabilities.classes,
    refetchInterval: 10_000,
  });
  if (!profile.capabilities.classes) return null;
  return (
    <Panel title="Job classes" meta="Last hour">
      {classes.isError ? <RequestError error={classes.error} retry={() => void classes.refetch()} /> : null}
      <Table
        rows={classes.data ?? []}
        rowKey={(row) => row.name}
        empty="No class statistics yet."
        columns={[
          { label: "Class", cell: (row) => <span className="mono">{row.name}</span> },
          { label: "Count", numeric: true, cell: (row) => formatCount(row.count) },
          { label: "Avg", numeric: true, cell: (row) => duration(row.avg_ms) },
          { label: "p95", numeric: true, show: profile.capabilities.percentiles, cell: (row) => duration(row.p95_ms) },
        ]}
      />
    </Panel>
  );
}
