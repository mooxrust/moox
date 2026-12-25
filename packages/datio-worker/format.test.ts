import { expect, test } from "vite-plus/test";
import { formatEta } from "./src/format";

test("missing and zero ETAs stay distinct", () => {
  expect(formatEta(null)).toBe("—");
  expect(formatEta(0)).toBe("0s");
});
