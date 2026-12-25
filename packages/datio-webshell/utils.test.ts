import { expect, test } from "vite-plus/test";
import { cn } from "./src/lib/utils";

test("conditional classes override conflicting defaults", () => {
  expect(cn("p-2", { hidden: false }, "p-4")).toBe("p-4");
});
