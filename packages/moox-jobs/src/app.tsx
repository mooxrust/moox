import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";

import {
  continueAll,
  continueQueue,
  fetchSnapshot,
  forgetFailed,
  pauseAll,
  pauseQueue,
  retryAllFailed,
  retryFailed,
  type FailedJob,
  type QueueRow,
  type Snapshot,
  type Worker,
} from "./api";
import { firstLine, formatAge, formatCount, formatMode, queueStatus } from "./format";

const snapshotKey = ["jobs-snapshot"] as const;

export function App() {
  const queryClient = useQueryClient();
  const [transport, setTransport] = useState<"sse" | "polling">("sse");
  const [actionError, setActionError] = useState<string | null>(null);
  const snapshot = useQuery({
    queryKey: snapshotKey,
    queryFn: fetchSnapshot,
    refetchInterval: transport === "polling" ? 5_000 : false,
  });

  useEffect(() => {
    const source = new EventSource("/api/jobs/stream");
    source.addEventListener("update", (event) => {
      if (event.data === "</stream>") {
        return;
      }
      const next = JSON.parse(event.data) as Snapshot;
      queryClient.setQueryData(snapshotKey, next);
      setTransport("sse");
    });
    source.onerror = () => {
      setTransport("polling");
    };
    return () => {
      source.close();
    };
  }, [queryClient]);

  async function run(action: () => Promise<void>) {
    setActionError(null);
    try {
      await action();
      await queryClient.invalidateQueries({ queryKey: snapshotKey });
    } catch (error) {
      setActionError(error instanceof Error ? error.message : "Action failed");
    }
  }

  if (snapshot.isPending) {
    return <p className="p-6 text-sm text-muted-foreground">Loading jobs…</p>;
  }
  if (snapshot.isError) {
    return <p className="p-6 text-sm text-destructive">{snapshot.error.message}</p>;
  }
  if (!snapshot.data) {
    return <p className="p-6 text-sm text-muted-foreground">No job data.</p>;
  }

  const { overview, failed_jobs: failedJobs } = snapshot.data;
  const aliveWorkers = overview.workers.filter((worker) => worker.alive).length;

  return (
    <div className="min-h-svh bg-background">
      <header className="border-b">
        <div className="mx-auto flex h-14 max-w-6xl items-center justify-between gap-4 px-6">
          <div className="flex items-center gap-3">
            <p className="text-sm font-semibold">Jobs</p>
            <span className="rounded-full border px-2 py-0.5 text-xs text-muted-foreground">
              {formatMode(overview.mode)}
            </span>
            <span className="text-xs text-muted-foreground">
              {transport === "sse" ? "Live" : "Polling"}
            </span>
          </div>
          <div className="flex items-center gap-2">
            {overview.paused ? (
              <button
                type="button"
                className="h-8 rounded-lg border px-3 text-sm font-medium"
                onClick={() => run(continueAll)}
              >
                Continue all
              </button>
            ) : (
              <button
                type="button"
                className="h-8 rounded-lg border px-3 text-sm font-medium"
                onClick={() => run(pauseAll)}
              >
                Pause all
              </button>
            )}
          </div>
        </div>
      </header>
      <main className="mx-auto flex max-w-6xl flex-col gap-6 p-6">
        <header className="flex flex-wrap items-end justify-between gap-3">
          <div>
            <h1 className="text-xl font-semibold">Overview</h1>
            <p className="text-sm text-muted-foreground">
              {overview.queues.length} queues · {aliveWorkers} workers alive · {formatCount(overview.failed)} failed
            </p>
          </div>
        </header>
        {actionError ? <p className="text-sm text-destructive">{actionError}</p> : null}
        <section className="grid gap-3 sm:grid-cols-2 lg:grid-cols-5">
          <Stat label="Pending" value={formatCount(overview.totals.pending)} />
          <Stat label="Running" value={formatCount(overview.totals.reserved)} />
          <Stat label="Delayed" value={formatCount(overview.totals.delayed)} />
          <Stat label="Oldest pending" value={formatAge(overview.totals.oldest_seconds)} />
          <Stat label="Failed" value={formatCount(overview.failed)} />
        </section>
        <WorkersCard workers={overview.workers} />
        <QueuesCard
          queues={overview.queues}
          onPause={(queue) => run(() => pauseQueue(queue))}
          onContinue={(queue) => run(() => continueQueue(queue))}
        />
        <FailuresCard
          failed={overview.failed}
          jobs={failedJobs}
          onRetry={(id) => run(() => retryFailed(id))}
          onForget={(id) => run(() => forgetFailed(id))}
          onRetryAll={() => run(retryAllFailed)}
        />
      </main>
    </div>
  );
}

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-xl bg-card p-4 ring-1 ring-foreground/10">
      <p className="text-xs text-muted-foreground">{label}</p>
      <p className="mt-1 text-lg font-medium">{value}</p>
    </div>
  );
}

function WorkersCard({ workers }: { workers: Worker[] }) {
  return (
    <section className="overflow-hidden rounded-xl bg-card ring-1 ring-foreground/10">
      <div className="flex items-center justify-between px-4 py-3">
        <h2 className="text-sm font-semibold">Workers</h2>
        <p className="text-xs text-muted-foreground">Heartbeat</p>
      </div>
      {workers.length === 0 ? (
        <p className="border-t px-4 py-3 text-sm text-muted-foreground">No worker heartbeat yet.</p>
      ) : (
        <div className="overflow-x-auto">
          <table className="w-full min-w-[36rem] text-sm">
            <thead className="border-y bg-muted/40 text-left text-xs text-muted-foreground">
              <tr>
                <th className="px-4 py-2 font-medium">Worker</th>
                <th className="px-4 py-2 font-medium">Queues</th>
                <th className="px-4 py-2 font-medium">Last seen</th>
                <th className="px-4 py-2 font-medium">Status</th>
              </tr>
            </thead>
            <tbody>
              {workers.map((worker) => (
                <tr key={worker.id} className="border-b last:border-b-0">
                  <td className="px-4 py-2 font-medium">
                    {worker.host}:{worker.pid}
                  </td>
                  <td className="px-4 py-2 text-muted-foreground">{worker.queues}</td>
                  <td className="px-4 py-2 text-muted-foreground">{worker.last_seen_at}</td>
                  <td className="px-4 py-2">{worker.alive ? "Alive" : "Stale"}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </section>
  );
}

function QueuesCard({
  queues,
  onPause,
  onContinue,
}: {
  queues: QueueRow[];
  onPause: (queue: string) => void;
  onContinue: (queue: string) => void;
}) {
  return (
    <section className="overflow-hidden rounded-xl bg-card ring-1 ring-foreground/10">
      <div className="px-4 py-3">
        <h2 className="text-sm font-semibold">Queues</h2>
      </div>
      <div className="overflow-x-auto">
        <table className="w-full min-w-[40rem] text-sm">
          <thead className="border-y bg-muted/40 text-left text-xs text-muted-foreground">
            <tr>
              <th className="px-4 py-2 font-medium">Queue</th>
              <th className="px-4 py-2 font-medium">Pending</th>
              <th className="px-4 py-2 font-medium">Running</th>
              <th className="px-4 py-2 font-medium">Delayed</th>
              <th className="px-4 py-2 font-medium">Oldest</th>
              <th className="px-4 py-2 font-medium">Status</th>
              <th className="px-4 py-2 font-medium"></th>
            </tr>
          </thead>
          <tbody>
            {queues.map((queue) => (
              <tr key={`${queue.connection}:${queue.queue}`} className="border-b last:border-b-0">
                <td className="px-4 py-2 font-medium">{queue.queue}</td>
                <td className="px-4 py-2">{formatCount(queue.pending ?? 0)}</td>
                <td className="px-4 py-2">{formatCount(queue.reserved ?? 0)}</td>
                <td className="px-4 py-2">{formatCount(queue.delayed ?? 0)}</td>
                <td className="px-4 py-2">{formatAge(queue.oldest_seconds)}</td>
                <td className="px-4 py-2">{queueStatus(queue)}</td>
                <td className="px-4 py-2 text-right">
                  {queue.paused ? (
                    <button
                      type="button"
                      className="h-7 rounded-md border px-2 text-xs font-medium"
                      onClick={() => onContinue(queue.queue)}
                    >
                      Continue
                    </button>
                  ) : (
                    <button
                      type="button"
                      className="h-7 rounded-md border px-2 text-xs font-medium"
                      onClick={() => onPause(queue.queue)}
                    >
                      Pause
                    </button>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}

function FailuresCard({
  failed,
  jobs,
  onRetry,
  onForget,
  onRetryAll,
}: {
  failed: number;
  jobs: FailedJob[];
  onRetry: (id: string) => void;
  onForget: (id: string) => void;
  onRetryAll: () => void;
}) {
  return (
    <section className="overflow-hidden rounded-xl bg-card ring-1 ring-foreground/10">
      <div className="flex items-center justify-between px-4 py-3">
        <h2 className="text-sm font-semibold">Recent failures</h2>
        {failed > 0 ? (
          <button
            type="button"
            className="h-7 rounded-md border px-2 text-xs font-medium"
            onClick={onRetryAll}
          >
            Retry all
          </button>
        ) : null}
      </div>
      {jobs.length === 0 ? (
        <p className="border-t px-4 py-3 text-sm text-muted-foreground">No failed jobs.</p>
      ) : (
        <div className="overflow-x-auto">
          <table className="w-full min-w-[44rem] text-sm">
            <thead className="border-y bg-muted/40 text-left text-xs text-muted-foreground">
              <tr>
                <th className="px-4 py-2 font-medium">Job</th>
                <th className="px-4 py-2 font-medium">Queue</th>
                <th className="px-4 py-2 font-medium">Error</th>
                <th className="px-4 py-2 font-medium">Failed</th>
                <th className="px-4 py-2 font-medium"></th>
              </tr>
            </thead>
            <tbody>
              {jobs.map((job) => (
                <tr key={job.job_id} className="border-b last:border-b-0">
                  <td className="px-4 py-2 font-medium">{job.name}</td>
                  <td className="px-4 py-2 text-muted-foreground">{job.queue}</td>
                  <td className="max-w-md truncate px-4 py-2 text-muted-foreground">{firstLine(job.error)}</td>
                  <td className="px-4 py-2 text-muted-foreground">{job.failed_at}</td>
                  <td className="px-4 py-2 text-right">
                    <div className="flex justify-end gap-2">
                      <button
                        type="button"
                        className="h-7 rounded-md border px-2 text-xs font-medium"
                        onClick={() => onRetry(job.job_id)}
                      >
                        Retry
                      </button>
                      <button
                        type="button"
                        className="h-7 rounded-md border px-2 text-xs font-medium"
                        onClick={() => onForget(job.job_id)}
                      >
                        Forget
                      </button>
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </section>
  );
}
