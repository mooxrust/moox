import path from "node:path";
import tailwindcss from "@tailwindcss/vite";
import { tanstackRouter } from "@tanstack/router-plugin/vite";
import react from "@vitejs/plugin-react";
import { esmExternalRequirePlugin } from "vite";
import { defineConfig, lazyPlugins } from "vite-plus";

export default defineConfig({
  base: "/vendor/moox-webshell/",
  define: {
    "process.env.NODE_ENV": JSON.stringify("production"),
  },
  plugins: lazyPlugins(() => [
    esmExternalRequirePlugin({
      external: ["react", "react-dom", "react-dom/client", "react/jsx-runtime"],
    }),
    tanstackRouter({
      target: "react",
      autoCodeSplitting: false,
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
    rollupOptions: {
      external: ["moox-admin"],
      output: {
        entryFileNames: "app.js",
        assetFileNames: "[name][extname]",
      },
    },
  },
});
