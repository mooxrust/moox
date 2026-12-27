import { readFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vite-plus/test";

const root = path.resolve(import.meta.dirname);

describe("moox-admin first set", () => {
  it("exports the first admin components", () => {
    const source = readFileSync(path.join(root, "src/index.ts"), "utf8");
    for (const name of [
      "Button",
      "Input",
      "Select",
      "Checkbox",
      "Badge",
      "Card",
      "Table",
      "Dialog",
      "Menu",
      "Toast",
      "Loading",
      "Empty",
      "ErrorState",
    ]) {
      expect(source).toContain(name);
    }
  });
});
