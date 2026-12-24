import type { QueueRow } from "./api";
import { dateTime, duration, formatAge, formatCount, quantity, short, signed } from "./format";
import { Badge, Empty, Icon, Link, Panel, Table, useDashboard } from "./ui";

function net(rates: QueueRow["rates"]) {
  if (!rates || rates.incoming === null || rates.source === "unknown") return null;
  return rates.processed - rates.incoming;
}

function eta(pending: number | null, drain: number | null) {
  if (!pending || drain === null || drain <= 0) return "—";
  return `~${formatAge(Math.ceil(60 * pending / drain))}`;
}

function color(value: number | null) {
  return !value ? "" : value > 0 ? "positive" : "negative";
}

function Stat({ label, value, unit, note, tone = "", warn = false }: {
  label: string; value: string; unit?: string; note: string; tone?: string; warn?: boolean;
}) {
  return (
    <div className={`stat ${warn ? "warn" : ""}`}>
      <dt>{label}</dt>
      <dd className={tone}>{value}{value !== "—" && unit && <small>{unit}</small>}</dd>
      <dd title={note}>{note}</dd>
    </div>
  );
}

export function Summary() {
  const { data: { profile, overview: { totals, queues, failed, paused }, health } } = useDashboard();
  const flow = profile.capabilities.flow;
  const complete = queues.length > 0 && queues.every((queue) => queue.rates !== null);
  const processed = complete ? queues.reduce((sum, q) => sum + (q.rates?.processed ?? 0), 0) : null;
  const incoming = complete && queues.every((queue) => net(queue.rates) !== null)
    ? queues.reduce((sum, q) => sum + (q.rates?.incoming ?? 0), 0) : null;
  const source = incoming === null ? "Unknown" : queues.some((q) => q.rates?.source === "estimated") ? "Estimated" : "Measured";
  const drain = processed !== null && incoming !== null ? processed - incoming : null;
  const count = (key: "pending" | "reserved" | "delayed") =>
    queues.some((queue) => queue[key] === null) ? null : totals[key];
  const pending = count("pending");
  const oldest = queues.find((q) => q.oldest_seconds !== null && q.oldest_seconds === totals.oldest_seconds);
  const estimate = paused || health.stale || queues.some((q) => q.paused && q.pending) ? "—" : eta(pending, drain);
  return (
    <dl className={`summary panel ${flow ? "with-flow" : ""}`}>
      {flow && <>
        <Stat label="Incoming" value={short(incoming)} unit="/min" note={`${source} · 15 min`} />
        <Stat label="Processed" value={short(processed)} unit="/min" note={`${short(totals.processed)} last hour`} />
        <Stat label="Drain rate" value={signed(drain)} unit="/min" tone={color(drain)}
          note={drain === null ? "Unknown inflow" : drain < 0 ? "Backlog growing" : drain > 0 ? "Net outflow · 15 min" : "Steady · 15 min"} />
      </>}
      <Stat label="Pending" value={short(pending)}
        note={estimate !== "—" ? `${estimate} to drain` : `${short(count("reserved"))} reserved`} />
      {!flow && <>
        <Stat label="Reserved" value={short(count("reserved"))} note="Across queues" />
        <Stat label="Delayed" value={short(count("delayed"))} note="Scheduled jobs" />
      </>}
      <Stat label="Oldest pending" value={formatAge(totals.oldest_seconds)}
        tone={(totals.oldest_seconds ?? 0) > 600 ? "negative" : ""}
        warn={(totals.oldest_seconds ?? 0) > 600}
        note={oldest?.queue ?? (pending === 0 ? "No pending jobs" : "Age unavailable")} />
      {flow && <Stat label="Avg. runtime" value={duration(totals.avg_ms)} note="Last hour" />}
      <Stat label="Open failures" value={short(failed)} note={flow ? `${short(totals.failed)} failed last hour` : "Awaiting resolution"} />
    </dl>
  );
}

function status(queue: QueueRow) {
  const drain = net(queue.rates);
  if (queue.paused) return <Badge tone="off">Paused</Badge>;
  if (queue.pending === null) return <Badge tone="off">Unknown</Badge>;
  if ((queue.oldest_seconds ?? 0) > 600) return <Badge tone="bad">Oldest &gt; 10 min</Badge>;
  if (drain !== null && drain < 0) return <Badge tone="warn">Backlog growing</Badge>;
  if (drain !== null && drain > 0 && queue.pending) return <Badge tone="ok">Draining</Badge>;
  return <Badge tone="ok">{queue.pending || queue.reserved ? "Active" : "Idle"}</Badge>;
}

export function Queues({ full = false }: { full?: boolean }) {
  const { data: { profile, overview, health }, act, busy } = useDashboard();
  const flow = profile.capabilities.flow;
  const queues = [...overview.queues].sort((a, b) => (b.oldest_seconds ?? -1) - (a.oldest_seconds ?? -1));
  const throughput = profile.density === 3 && flow;
  return (
    <Panel title={throughput ? "Queue drain" : "Queues"}
      meta={flow ? "oldest pending first · 15 min rates" : "oldest pending first"}
      tools={!full && <Link href="#queues">All {quantity(queues.length, "queue")}</Link>}>
      <Table rows={full ? queues : queues.slice(0, 10)} rowKey={(q) => `${q.connection}:${q.queue}`}
        empty="No queues configured." columns={[
          { label: "Queue", cell: (q) => <span className="mono clip" title={q.queue}>{q.queue}</span> },
          { label: "Connection", cell: (q) => <span className="tag">{q.connection}</span> },
          { label: "Pending", numeric: true, cell: (q) => formatCount(q.pending) },
          { label: "Reserved", numeric: true, cell: (q) => formatCount(q.reserved) },
          { label: "Delayed", numeric: true, cell: (q) => formatCount(q.delayed) },
          { label: "In /min", numeric: true, show: flow, cell: (q) => (
            <span title={q.rates?.source ?? "unknown"}>
              {q.rates?.source === "estimated" && q.rates.incoming !== null ? "≈ " : ""}
              {formatCount(q.rates?.source === "unknown" ? null : q.rates?.incoming ?? null)}
            </span>
          ) },
          { label: "Out /min", numeric: true, show: flow, cell: (q) => formatCount(q.rates?.processed ?? null) },
          { label: "Failed /min", numeric: true, show: flow && full, cell: (q) => formatCount(q.rates?.failed ?? null) },
          { label: "Drain /min", numeric: true, show: flow, cell: (q) => <span className={color(net(q.rates))}>{signed(net(q.rates))}</span> },
          { label: "Time to drain", numeric: true, show: flow, cell: (q) =>
            q.paused || health.stale || overview.paused ? "—" : eta(q.pending, net(q.rates)) },
          { label: "Oldest pending", numeric: true, cell: (q) =>
            <span className={(q.oldest_seconds ?? 0) > 600 ? "danger" : ""}>{formatAge(q.oldest_seconds)}</span> },
          { label: "Status", cell: status },
          { label: "Control", numeric: true, cell: (q) => (
            <button className="btn small" disabled={busy || overview.paused || q.connection !== overview.connection}
              onClick={() => act({ kind: q.paused ? "continue" : "pause", queue: q.queue })}>
              {q.paused ? "Continue" : "Pause"}
            </button>
          ) },
        ]} />
    </Panel>
  );
}

export function Workers({ full = false }: { full?: boolean }) {
  const { data: { overview: { workers } }, act, busy } = useDashboard();
  const aliveWorkers = workers.filter((worker) => worker.alive);
  const visible = full ? workers : aliveWorkers;
  const sorted = [...visible].sort((a, b) => Date.parse(b.last_seen_at) - Date.parse(a.last_seen_at));
  const empty = "No worker heartbeat yet.";
  const stale = workers.length - aliveWorkers.length;
  return (
    <Panel title="Workers" className={full ? "" : "workers-panel"} meta={stale > 0 ? `${aliveWorkers.length} alive · ${stale} recently stopped` : `${aliveWorkers.length} alive · heartbeat`}
      tools={full
        ? <button className="btn small" disabled={busy} onClick={() => act({ kind: "restart" })}><Icon name="retry" />Restart</button>
        : <Link href="#workers">All workers</Link>}>
      {full ? (
        <Table rows={sorted} rowKey={(w) => w.id} empty={empty} columns={[
          { label: "Worker", cell: (w) => <span className="mono">{w.host}:{w.pid}</span> },
          { label: "Connection", cell: (w) => w.connection },
          { label: "Queues", cell: (w) => <div className="wrap-text">{w.queues}</div> },
          { label: "Started", cell: (w) => dateTime(w.started_at) },
          { label: "Last heartbeat", cell: (w) => dateTime(w.last_seen_at) },
          { label: "Status", cell: (w) => <Badge tone={w.alive ? "ok" : "bad"}>{w.alive ? "Alive" : "Stale"}</Badge> },
        ]} />
      ) : !sorted.length ? <Empty>{empty}</Empty> : (
        <div className="workers">
          {sorted.map((w) => (
            <div key={w.id} className="worker">
              <div className="spread">
                <span className="mono clip" title={w.id}>{w.host}:{w.pid}</span>
                <Badge tone={w.alive ? "ok" : "bad"}>{w.alive ? "Alive" : "Stale"}</Badge>
              </div>
              <dl className="facts">
                <dt>Connection</dt><dd>{w.connection}</dd>
                <dt>Queues</dt><dd>{w.queues}</dd>
                <dt>Started</dt><dd>{dateTime(w.started_at)}</dd>
                <dt>Heartbeat</dt><dd>{dateTime(w.last_seen_at)}</dd>
              </dl>
            </div>
          ))}
        </div>
      )}
    </Panel>
  );
}

export function Monitoring({ full = false }: { full?: boolean }) {
  const { data: { health } } = useDashboard();
  const incidents = [...health.incidents].sort((a, b) => b.at - a.at);
  const since = health.sampled_at - 7 * 86400;
  return (
    <div className="pair monitoring">
      <Panel title="Monitoring health" tools={health.stale ? <Badge tone="bad">Stale</Badge>
        : health.dropped ? <Badge tone="warn">Loss detected</Badge> : <Badge tone="ok">Current</Badge>}>
        <dl className="health-metrics">
          <div><dt>Dropped events</dt><dd className={health.dropped ? "danger" : ""}>{formatCount(health.dropped)}</dd></div>
          <div><dt>Buffered events</dt><dd>{formatCount(health.buffered)}</dd></div>
          <div><dt>Flush latency</dt><dd>{duration(health.flush_ms)}</dd></div>
          <div><dt>Sampled</dt><dd>{dateTime(health.sampled_at)}</dd></div>
        </dl>
      </Panel>
      <Panel title="Incident history" meta={quantity(incidents.length, "incident")}
        tools={!full && <Link href="#health">Monitoring</Link>}>
        {incidents.length > 0 && (
          <div className="timeline">
            <div>
              {incidents.filter((i) => i.at >= since && i.at <= health.sampled_at).map((i, index) => (
                <span key={index} style={{ left: `${(i.at - since) / 6048}%` }} title={`${dateTime(i.at)} · ${i.message}`} />
              ))}
            </div>
            <div className="spread"><span>7 days ago</span><span>Last sample</span></div>
          </div>
        )}
        <Table rows={full ? incidents : incidents.slice(0, 5)} rowKey={(i, n) => `${i.at}-${n}`}
          empty="No recorded incidents." columns={[
            { label: "Incident", cell: (i) => <div className="wrap-text">{i.message}</div> },
            { label: "Recorded", numeric: true, cell: (i) => dateTime(i.at) },
          ]} />
      </Panel>
    </div>
  );
}
