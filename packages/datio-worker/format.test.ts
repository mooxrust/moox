import { expect, test } from "vite-plus/test";
import { statisticsCalculatedAt, totalStatistic, type SourceStatus } from "./src/api";
import { formatBytes, formatCompact, formatEta } from "./src/format";

test("missing and zero ETAs stay distinct", () => {
  expect(formatEta(null)).toBe("—");
  expect(formatEta(0)).toBe("0s");
});

test("statistics use short forms and keep missing values visible", () => {
  expect(formatCompact(null)).toBe("—");
  expect(formatCompact(4_779_050)).toBe("4.8M");
  expect(formatBytes(null)).toBe("—");
  expect(formatBytes(0)).toBe("0 B");
  expect(formatBytes(1536)).toBe("1.5 KB");
  expect(formatBytes(179 * 1024 ** 3)).toBe("179 GB");
});

function source(enabled: boolean, observed_at: string, value: number | null): SourceStatus {
  return {
    enabled,
    statistics: [
      { key: "packages_total", label: "Packages", value, unit: "records", estimated: false, observed_at },
    ],
  } as SourceStatus;
}

test("totals skip missing values and show the oldest calculation of enabled sources", () => {
  const sources = [
    source(true, "2026-12-29T12:00:00Z", 5),
    source(true, "2026-12-29T11:00:00Z", null),
    source(false, "2026-12-01T00:00:00Z", 2),
  ];
  expect(totalStatistic(sources, "packages_total")).toBe(7);
  expect(totalStatistic(sources, "bytes_total")).toBeNull();
  expect(statisticsCalculatedAt(sources)).toBe("2026-12-29T11:00:00Z");
  expect(statisticsCalculatedAt([])).toBeNull();
});
