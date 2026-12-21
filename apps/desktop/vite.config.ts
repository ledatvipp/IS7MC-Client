import { defineConfig, type Plugin } from "vitest/config";
import react from "@vitejs/plugin-react";

/**
 * WebView2 (Chromium) supports `.woff2` natively; stripping legacy `.woff` fallback
 * assets and CSS references trims ~250 KB from the bundled desktop executable.
 */
function stripLegacyWoffPlugin(): Plugin {
  return {
    name: "is7mc-strip-legacy-woff",
    generateBundle(_options, bundle) {
      for (const [fileName, chunk] of Object.entries(bundle)) {
        if (fileName.endsWith(".woff")) {
          delete bundle[fileName];
        } else if (chunk.type === "asset" && fileName.endsWith(".css") && typeof chunk.source === "string") {
          chunk.source = chunk.source.replace(
            /,\s*url\([^)]*\.woff(?:\?[^)]*)?\)\s*format\(['"]woff['"]\)/g,
            "",
          );
        }
      }
    },
  };
}

export default defineConfig({
  plugins: [react(), stripLegacyWoffPlugin()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
  },
  build: {
    outDir: "dist",
    emptyOutDir: true,
    target: "es2022",
    sourcemap: false,
    assetsInlineLimit: 0,
    cssMinify: true,
  },
  test: {
    environment: "jsdom",
    globals: true,
    setupFiles: "./src/test-setup.ts",
  },
});
