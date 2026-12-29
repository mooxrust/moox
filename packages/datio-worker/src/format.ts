export function formatCount(value: number | null): string {
  if (value === null) return "—";
  return new Intl.NumberFormat("en-US").format(value);
}

/** Short form for overviews, such as 4.8M. */
export function formatCompact(value: number | null): string {
  if (value === null) return "—";
  return new Intl.NumberFormat("en-US", {
    notation: "compact",
    maximumFractionDigits: 1,
  }).format(value);
}

/** Binary units, like Postgres and the disk usage in the documentation. */
export function formatBytes(value: number | null): string {
  if (value === null) return "—";
  const units = ["B", "KB", "MB", "GB", "TB", "PB"];
  let size = value;
  let unit = 0;
  while (size >= 1024 && unit < units.length - 1) {
    size /= 1024;
    unit += 1;
  }
  return `${size >= 100 || unit === 0 ? Math.round(size) : size.toFixed(1)} ${units[unit]}`;
}

export function formatPercent(value: number | null): string {
  if (value === null) return "—";
  return `${value.toFixed(1)}%`;
}

export function formatEta(seconds: number | null): string {
  if (seconds === null) {
    return "—";
  }
  if (seconds < 60) {
    return `${seconds}s`;
  }
  if (seconds < 3600) {
    return `${Math.round(seconds / 60)} min`;
  }
  if (seconds < 86400) {
    return `${Math.round(seconds / 3600)} h`;
  }
  return `${Math.round(seconds / 86400)} days`;
}

export function modeLabel(mode: string): string {
  switch (mode) {
    case "initializing":
      return "Initializing";
    case "backfilling":
      return "Backfilling";
    case "normal":
      return "Normal operation";
    case "backlog":
      return "Backlog";
    case "datadump":
      return "Datadump";
    case "paused":
      return "Paused";
    case "disabled":
      return "Disabled";
    case "unavailable":
      return "Status unavailable";
    case "unknown":
      return "Not yet observed";
    default:
      return mode;
  }
}
