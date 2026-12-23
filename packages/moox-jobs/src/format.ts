export function formatCount(value: number): string {
  return new Intl.NumberFormat("en-US").format(value);
}

export function formatAge(seconds: number | null): string {
  if (seconds === null) {
    return "—";
  }
  if (seconds < 60) {
    return `${seconds}s`;
  }
  if (seconds < 3600) {
    const minutes = Math.floor(seconds / 60);
    const rest = seconds % 60;
    return rest === 0 ? `${minutes}m` : `${minutes}m ${rest}s`;
  }
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  return minutes === 0 ? `${hours}h` : `${hours}h ${minutes}m`;
}

export function formatMode(mode: string): string {
  switch (mode) {
    case "database":
      return "Database";
    case "redis":
      return "Redis";
    case "sqs":
      return "SQS";
    case "cloud":
      return "Cloud";
    default:
      return mode;
  }
}

export function queueStatus(queue: {
  paused: boolean;
  pending: number | null;
  reserved: number | null;
  oldest_seconds: number | null;
}): string {
  if (queue.paused) {
    return "Paused";
  }
  if ((queue.oldest_seconds ?? 0) > 600) {
    return "Oldest > 10 min";
  }
  if ((queue.pending ?? 0) > 0 && (queue.reserved ?? 0) === 0) {
    return "Waiting";
  }
  if ((queue.pending ?? 0) > 0 || (queue.reserved ?? 0) > 0) {
    return "Active";
  }
  return "Idle";
}

export function firstLine(value: string): string {
  const line = value.split("\n")[0] ?? value;
  return line.length > 140 ? `${line.slice(0, 137)}...` : line;
}
