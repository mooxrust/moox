import { defineConfig } from "orval";

export default defineConfig({
  mooxTest: {
    input: "../../crates/moox-test/openapi.json",
    output: {
      target: "./src/generated/client.ts",
      schemas: "./src/generated/models",
      client: "fetch",
      mode: "single",
    },
  },
});
