import { readFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vite-plus/test";

describe("moox-web first set", () => {
  it("uses the shared variables and Basecoat classes", () => {
    const css = readFileSync(path.resolve(import.meta.dirname, "src/index.css"), "utf8");
    expect(css).toContain("basecoat-css/nova.css");
    expect(css).toContain("variables.css");
    expect(css).not.toContain("react");
  });
});
