import { copyFileSync, mkdirSync } from "node:fs";
import path from "node:path";
import { esmExternalRequirePlugin } from "vite";
import { build } from "vite-plus";

const dist = path.resolve(import.meta.dirname, "../dist");
const runtime = path.resolve(import.meta.dirname, "../src/runtime");
mkdirSync(dist, { recursive: true });

copyFileSync(
  path.resolve(import.meta.dirname, "../../../crates/moox-components/assets/variables.css"),
  path.join(dist, "variables.css"),
);

const entries = [
  ["react.js", "react.js", []],
  ["jsx-runtime.js", "jsx-runtime.js", ["react"]],
  ["react-dom.js", "react-dom.js", ["react"]],
  ["react-dom-client.js", "react-dom-client.js", ["react", "react-dom"]],
];

for (const [entry, fileName, external] of entries) {
  await build({
    configFile: false,
    define: {
      "process.env.NODE_ENV": JSON.stringify("production"),
    },
    plugins: [
      esmExternalRequirePlugin({
        external,
      }),
    ],
    build: {
      outDir: dist,
      emptyOutDir: false,
      lib: {
        entry: path.join(runtime, entry),
        formats: ["es"],
        fileName: () => fileName,
      },
      rollupOptions: {
        output: {
          entryFileNames: fileName,
        },
      },
    },
  });
}
