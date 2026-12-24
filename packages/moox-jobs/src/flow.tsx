import { useQuery } from "@tanstack/react-query";
import { fetchHistory, type History, type Minutes } from "./api";
import { dateTime, formatCount } from "./format";
import { Empty, Panel, RequestError, useDashboard } from "./ui";

export const windows: { minutes: Minutes; label: string }[] = [
  { minutes: 15, label: "15m" },
  { minutes: 60, label: "1h" },
  { minutes: 360, label: "6h" },
  { minutes: 1440, label: "24h" },
  { minutes: 10080, label: "7d" },
];

function scale(value: number, max: number, height: number) {
  return height - (value / max) * height;
}

function path(
  points: History["points"],
  key: "incoming" | "processed" | "backlog",
  left: number,
  top: number,
  width: number,
  height: number,
  max: number,
) {
  if (points.length === 0 || max <= 0) return "";
  return points
    .map((point, index) => {
      const value = point[key] ?? 0;
      const x = left + (points.length === 1 ? width / 2 : (index / (points.length - 1)) * width);
      const y = top + scale(value, max, height);
      return `${index === 0 ? "M" : "L"}${x.toFixed(1)} ${y.toFixed(1)}`;
    })
    .join(" ");
}

export function Flow({ minutes }: { minutes: Minutes }) {
  const { data: { profile } } = useDashboard();
  const history = useQuery({
    queryKey: ["jobs", "history", minutes],
    queryFn: ({ signal }) => fetchHistory(minutes, signal),
    enabled: profile.capabilities.history,
    refetchInterval: 10_000,
  });
  if (!profile.capabilities.history) return null;
  const points = history.data?.points ?? [];
  const flowMax = Math.max(1, Math.ceil(Math.max(0, ...points.flatMap((point) => [point.incoming ?? 0, point.processed]))));
  const backlogMax = Math.max(1, Math.ceil(Math.max(0, ...points.map((point) => point.backlog ?? 0))));
  const width = 640;
  const height = 240;
  const left = 48;
  const right = 48;
  const top = 10;
  const plotWidth = width - left - right;
  const plotHeight = height - top - 22;
  return (
    <Panel
      title="Incoming vs processed"
      meta="Jobs per interval, all queues"
      className="chart-panel"
    >
      {history.isError ? <RequestError error={history.error} retry={() => void history.refetch()} /> : null}
      {history.isPending ? (
        <Empty>Loading history…</Empty>
      ) : points.length === 0 ? (
        <Empty>No minute history yet.</Empty>
      ) : (
        <div className="chart">
          <svg viewBox={`0 0 ${width} ${height}`} role="img" aria-label="Incoming versus processed">
            {[0, 0.5, 1].map((tick) => {
              const y = top + plotHeight - tick * plotHeight;
              return (
                <g key={tick}>
                  <line x1={left} x2={left + plotWidth} y1={y} y2={y} className="grid" />
                  <text x={left - 6} y={y + 3} className="ylab" textAnchor="end">{formatCount(Math.round(flowMax * tick))}</text>
                  <text x={left + plotWidth + 6} y={y + 3} className="ylab backlog" textAnchor="start">{formatCount(Math.round(backlogMax * tick))}</text>
                </g>
              );
            })}
            <path d={path(points, "backlog", left, top, plotWidth, plotHeight, backlogMax)} className="line backlog" />
            <path d={path(points, "incoming", left, top, plotWidth, plotHeight, flowMax)} className="line incoming" />
            <path d={path(points, "processed", left, top, plotWidth, plotHeight, flowMax)} className="line processed" />
          </svg>
          <div className="legend">
            <span><i className="sw incoming" />Incoming</span>
            <span><i className="sw processed" />Processed</span>
            <span><i className="sw backlog" />Backlog</span>
            <span className="muted">Left: jobs / interval · right: backlog</span>
          </div>
          <div className="xax">
            <span>{dateTime(points[0].at)}</span>
            <span>{dateTime(points[points.length - 1].at)}</span>
          </div>
        </div>
      )}
    </Panel>
  );
}
