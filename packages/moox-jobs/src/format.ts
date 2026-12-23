const counts = new Intl.NumberFormat("en-US", { maximumFractionDigits: 2 });
const compact = new Intl.NumberFormat("en-US", { notation: "compact", maximumFractionDigits: 1 });
const dates = new Intl.DateTimeFormat("en-US", {
  month: "short", day: "numeric", hour: "2-digit", minute: "2-digit", second: "2-digit", hourCycle: "h23",
});

export function dateTime(value: string | number) {
  return dates.format(new Date(typeof value === "string" ? value : value * 1000));
}

export function formatCount(value: number | null): string {
  if (value === null) return "—";
  if (value > 0 && value < 0.01) return "<0.01";
  if (value < 0 && value > -0.01) return ">−0.01";
  return counts.format(value);
}

export function short(value: number | null) {
  return value !== null && Math.abs(value) >= 100_000 ? compact.format(value) : formatCount(value);
}

export function duration(value: number | null) {
  return value === null ? "—" : value >= 1000 ? `${formatCount(value / 1000)} s` : `${formatCount(value)} ms`;
}

export function quantity(count: number, noun: string) {
  return `${formatCount(count)} ${noun}${count === 1 ? "" : "s"}`;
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

export function signed(value: number | null) {
  if (value === null || !value) return formatCount(value);
  return `${value > 0 ? "+" : "−"}${short(Math.abs(value))}`;
}
