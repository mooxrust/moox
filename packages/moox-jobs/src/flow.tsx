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

function path(points: History["points"], key: "incoming" | "processed" | "backlog", width: number, height: number, max: number) {
  if (points.length === 0 || max <= 0) return "";
  return points
    .map((point, index) => {
      const value = point[key] ?? 0;
      const x = points.length === 1 ? width / 2 : (index / (points.length - 1)) * width;
      const y = height - (value / max) * height;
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
  const max = Math.max(1, ...points.flatMap((point) => [point.incoming ?? 0, point.processed, point.backlog ?? 0]));
  const width = 640;
  const height = 180;
  return (
    <Panel
      title="Incoming vs processed"
      meta="Jobs per interval, all queues"
    >
      {history.isError ? <RequestError error={history.error} retry={() => void history.refetch()} /> : null}
      {history.isPending ? (
        <Empty>Loading history…</Empty>
      ) : points.length === 0 ? (
        <Empty>No minute history yet.</Empty>
      ) : (
        <div className="chart">
          <svg viewBox={`0 0 ${width} ${height}`} role="img" aria-label="Incoming versus processed">
            <path d={path(points, "backlog", width, height, max)} className="line backlog" />
            <path d={path(points, "incoming", width, height, max)} className="line incoming" />
            <path d={path(points, "processed", width, height, max)} className="line processed" />
          </svg>
          <div className="legend">
            <span><i className="sw incoming" />Incoming</span>
            <span><i className="sw processed" />Processed</span>
            <span><i className="sw backlog" />Backlog</span>
          </div>
          <div className="xax">
            <span>{dateTime(points[0].at)}</span>
            <span>{formatCount(max)}</span>
            <span>{dateTime(points[points.length - 1].at)}</span>
          </div>
        </div>
      )}
    </Panel>
  );
}
