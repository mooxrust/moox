export function formatCount(value: number): string {
  return new Intl.NumberFormat("en-US").format(value);
}

export function formatPercent(value: number): string {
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
    default:
      return mode;
  }
}
