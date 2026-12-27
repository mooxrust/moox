import path from "node:path";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { esmExternalRequirePlugin } from "vite";
import { defineConfig, lazyPlugins } from "vite-plus";

export default defineConfig({
  base: "/vendor/moox-admin/",
  define: {
    "process.env.NODE_ENV": JSON.stringify("production"),
  },
  plugins: lazyPlugins(() => [
    esmExternalRequirePlugin({
      external: ["react", "react-dom", "react-dom/client", "react/jsx-runtime"],
    }),
    react(),
    tailwindcss(),
  ]),
  resolve: {
    alias: {
      "@": path.resolve(import.meta.dirname, "./src"),
    },
  },
  build: {
    outDir: "dist",
    emptyOutDir: true,
    cssCodeSplit: false,
    lib: {
      entry: path.resolve(import.meta.dirname, "src/index.ts"),
      formats: ["es"],
      fileName: "app",
    },
    rollupOptions: {
      output: {
        assetFileNames: "style.css",
      },
    },
  },
});
