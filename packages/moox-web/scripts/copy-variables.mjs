import { copyFileSync, mkdirSync } from "node:fs";
import path from "node:path";

const dist = path.resolve(import.meta.dirname, "../dist");
mkdirSync(dist, { recursive: true });
copyFileSync(
  path.resolve(import.meta.dirname, "../../../crates/moox-components/assets/variables.css"),
  path.join(dist, "variables.css"),
);
