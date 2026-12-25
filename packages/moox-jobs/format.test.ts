import { expect, test } from "vite-plus/test";
import { duration } from "./src/format";

test("duration switches from milliseconds to seconds at one second", () => {
  expect(duration(999)).toBe("999 ms");
  expect(duration(1000)).toBe("1 s");
});
