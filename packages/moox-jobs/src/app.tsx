import { useEffect, useState } from "react";
import { Controls } from "./controls";
import { type Minutes } from "./api";
import { dateTime, formatCount, formatMode } from "./format";
import { Classes, Failures, Runs } from "./jobs";
import { useLiveSnapshot } from "./live";
import { Flow, windows } from "./flow";
import { Monitoring, Queues, Summary, Workers } from "./operations";
import { SettingsButton } from "./settings";
import { Icon, RequestError, useDashboard } from "./ui";

const tabs = [
  { id: "overview", label: "Overview", icon: "overview" as const },
  { id: "queues", label: "Queues", icon: "queues" as const },
  { id: "jobs", label: "Jobs", icon: "jobs" as const },
  { id: "failures", label: "Failures", icon: "failures" as const },
  { id: "workers", label: "Workers", icon: "workers" as const },
  { id: "classes", label: "Classes", icon: "classes" as const },
  { id: "health", label: "Health", icon: "health" as const },
];

function currentTab() {
  const id = location.hash.replace(/^#/, "").split("?")[0];
  return tabs.some((tab) => tab.id === id) ? id : "overview";
}

function jobQuery() {
  return new URLSearchParams(location.hash.split("?")[1] ?? "").get("job_id") ?? "";
}

export function App() {
  const { query, transport } = useLiveSnapshot();
  const [tab, setTab] = useState(currentTab);
  const [theme, setTheme] = useState<"light" | "dark">("light");
  const [minutes, setMinutes] = useState<Minutes>(60);
  const [search, setSearch] = useState(jobQuery);

  useEffect(() => {
    const sync = () => {
      setTab(currentTab());
      setSearch(jobQuery());
    };
    window.addEventListener("hashchange", sync);
    return () => window.removeEventListener("hashchange", sync);
  }, []);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  useEffect(() => {
    if (!query.data) return;
    const caps = query.data.profile.capabilities;
    const density = query.data.profile.density;
    const allowed = (id: string) => {
      if (id === "jobs") return caps.individual_runs;
      if (id === "classes") return caps.classes;
      if (id === "health") return density === 3 && caps.diagnostics;
      return true;
    };
    if (!allowed(tab)) location.hash = "overview";
  }, [query.data, tab]);

  if (query.isPending) {
    return <p className="boot">Loading jobs…</p>;
  }
  if (!query.data) {
    return <RequestError error={query.error} retry={() => void query.refetch()} />;
  }

  const data = query.data;
  const density = data.profile.density;
  const caps = data.profile.capabilities;
  const visible = tabs.filter((item) => {
    if (item.id === "jobs") return caps.individual_runs;
    if (item.id === "classes") return caps.classes;
    if (item.id === "health") return density === 3 && caps.diagnostics;
    return true;
  });

  return (
    <Controls data={data}>
      <div className="shell" data-density={density} data-verbosity={data.profile.verbosity}>
        <header className="appbar">
          <div className="bar1">
            <strong>Moox Jobs</strong>
            <span className="tag">{formatMode(data.overview.mode)}</span>
            <span className="live">{transport}</span>
            {data.health.stale ? <span className="badge bad">Stale</span> : null}
            <span className="sp" />
            {caps.individual_runs ? (
              <form
                className="gsearch"
                onSubmit={(event) => {
                  event.preventDefault();
                  const id = search.trim();
                  location.hash = id ? `jobs?job_id=${encodeURIComponent(id)}` : "jobs";
                }}
              >
                <button type="submit" className="icon-btn search-btn" aria-label="Search jobs">
                  <Icon name="search" />
                </button>
                <input
                  value={search}
                  onChange={(event) => setSearch(event.target.value)}
                  placeholder="Find job by ID"
                  aria-label="Find job by ID"
                />
              </form>
            ) : null}
            <button className="icon-btn" aria-label="Toggle theme" onClick={() => setTheme(theme === "light" ? "dark" : "light")}>
              <Icon name={theme === "light" ? "moon" : "sun"} />
            </button>
            <SettingsButton data={data} />
          </div>
          <nav className="bar2">
            {visible.map((item) => (
              <a key={item.id} className={`tab ${tab === item.id ? "active" : ""}`} href={`#${item.id}`}>
                <Icon name={item.icon} />
                {item.label}
                {item.id === "failures" && data.overview.failed > 0 ? <span className="tcount">{formatCount(data.overview.failed)}</span> : null}
              </a>
            ))}
          </nav>
        </header>
        <main className="content">
          <div className="wrap">
            {query.isError ? (
              <div className="panel stale-notice">
                <RequestError error={query.error} retry={() => void query.refetch()}>
                  Showing the last data from {dateTime(data.health.sampled_at)}.
                </RequestError>
              </div>
            ) : null}
            <div className="page-header">
              <div>
                <h1>{visible.find((item) => item.id === tab)?.label ?? "Overview"}</h1>
                <p className="sub">
                  {data.overview.queues.length} queues · {data.overview.workers.filter((worker) => worker.alive).length} workers alive · {formatCount(data.overview.failed)} failed
                </p>
              </div>
              <div className="actions">
                {caps.history && tab === "overview" ? (
                  <div className="seg" role="tablist" aria-label="Time window">
                    {windows.map((window) => (
                      <button
                        key={window.minutes}
                        type="button"
                        className={minutes === window.minutes ? "on" : ""}
                        onClick={() => setMinutes(window.minutes)}
                      >
                        {window.label}
                      </button>
                    ))}
                  </div>
                ) : null}
                <PauseAll />
              </div>
            </div>
            {tab === "overview" && <Overview density={density} minutes={minutes} />}
            {tab === "queues" && <Queues full />}
            {tab === "jobs" && <><Runs /><Runs slow /></>}
            {tab === "failures" && <Failures grouped={caps.failure_groups && density !== 1} />}
            {tab === "workers" && <Workers full />}
            {tab === "classes" && <Classes />}
            {tab === "health" && <Monitoring full />}
          </div>
        </main>
      </div>
    </Controls>
  );
}

function PauseAll() {
  const { data, act, busy } = useDashboard();
  return (
    <button
      className="btn"
      disabled={busy}
      onClick={() => act({ kind: data.overview.paused ? "continue" : "pause" })}
    >
      {data.overview.paused ? "Continue all" : "Pause all"}
    </button>
  );
}

function Overview({ density, minutes }: { density: 1 | 2 | 3; minutes: Minutes }) {
  const { data } = useDashboard();
  const caps = data.profile.capabilities;
  if (density === 1) {
    return (
      <div className="stack">
        <Summary />
        {caps.individual_runs ? <Runs /> : null}
        <Failures grouped={false} />
        <Queues />
        <Workers />
      </div>
    );
  }
  if (density === 2) {
    return (
      <div className="stack">
        <Summary />
        <div className="row2">
          {caps.history ? <Flow minutes={minutes} /> : <Queues />}
          <Workers />
        </div>
        {caps.history ? <Queues /> : null}
        {caps.individual_runs ? <Runs /> : null}
        <Failures grouped={caps.failure_groups} />
      </div>
    );
  }
  return (
    <div className="stack">
      <Summary />
      <div className="row2">
        {caps.history ? <Flow minutes={minutes} /> : <Queues />}
        <Workers />
      </div>
      {caps.history ? <Queues /> : null}
      {caps.classes ? <Classes /> : null}
      <Failures grouped={caps.failure_groups} />
      {caps.diagnostics ? <Monitoring /> : null}
    </div>
  );
}
