import { defineConfig } from "vite-plus";

export default defineConfig({
  fmt: { ignorePatterns: ["**/routeTree.gen.ts"] },
  lint: { ignorePatterns: ["**/routeTree.gen.ts"] },
});
