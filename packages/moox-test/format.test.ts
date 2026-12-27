import { expect, test } from "vite-plus/test";

import { formatTimestamp } from "./src/format";

test("published timestamps are formatted for the list", () => {
  expect(formatTimestamp(null)).toBe("");
  expect(formatTimestamp(undefined)).toBe("");
  expect(formatTimestamp("")).toBe("");
  expect(formatTimestamp("not-a-date")).toBe("not-a-date");
  const formatted = formatTimestamp("2026-12-26T15:47:00Z");
  expect(formatted).not.toBe("2026-12-26T15:47:00Z");
  expect(formatted.length).toBeGreaterThan(0);
});
